// SPDX-License-Identifier: GPL-2.0-or-later
//! Private FFI. See src/bridge.h for context ownership, lifetimes and return codes.
//! No callback can unwind into Rust. Fallible exports catch Rust panics and return
//! owned UTF-8 errors; infallible predicates use conservative defaults.
use crate::{client, policy, wire, worker, Result};
use std::ffi::{c_char, c_void, CString};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::{ptr, slice, str};

type Context = *mut c_void;

#[derive(Copy, Clone)]
#[repr(C)]
pub struct Bytes {
    data: *const u8,
    len: usize,
}

impl Bytes {
    fn of(value: &[u8]) -> Self { Self { data: value.as_ptr(), len: value.len() } }

    // SAFETY: Native callers supply a valid allocation and keep it alive for
    // the documented borrow. Never extend a view beyond its context's next call.
    unsafe fn read<'a, T>(self, _owner: &'a T) -> Result<&'a [u8]> {
        if self.len == 0 { return Ok(&[]); }
        if self.len > wire::LIMIT || self.data.is_null() { return Err("Invalid native view".into()); }
        Ok(unsafe { slice::from_raw_parts(self.data, self.len) })
    }

    unsafe fn text(&self) -> Result<&str> {
        if self.len > wire::STR_LIMIT { return Err("Invalid native string".into()); }
        str::from_utf8(unsafe { self.read(self)? }).map_err(|_| "Invalid UTF-8".into())
    }
}

#[repr(C)]
pub struct AdapterView {
    index: u32, vendor: u32, device: u32, subsystem: u32, revision: u32, ordinal: u32,
    luid: u64, dedicated: u64, name: Bytes, identity: Bytes,
}

impl AdapterView {
    unsafe fn owned(&self) -> Result<wire::Adapter> {
        Ok(wire::Adapter {
            index: self.index, vendor: self.vendor, device: self.device,
            subsystem: self.subsystem, revision: self.revision, ordinal: self.ordinal,
            luid: self.luid, dedicated: self.dedicated,
            name: unsafe { self.name.text()? }.to_owned(),
            identity: unsafe { self.identity.text()? }.to_owned(),
        })
    }

    fn of(a: &wire::Adapter) -> Self {
        Self {
            index: a.index, vendor: a.vendor, device: a.device, subsystem: a.subsystem,
            revision: a.revision, ordinal: a.ordinal, luid: a.luid, dedicated: a.dedicated,
            name: Bytes::of(a.name.as_bytes()), identity: Bytes::of(a.identity.as_bytes()),
        }
    }
}

#[repr(C)]
pub struct SettingsView {
    width: i32, height: i32, fps_num: i32, fps_den: i32, bitrate: i32, keyint: i32,
    rc: Bytes, quality: Bytes, full: u32, colorspace: i32, primaries: i32, transfer: i32,
}

impl SettingsView {
    unsafe fn owned(&self) -> Result<wire::Settings> {
        Ok(wire::Settings {
            width: self.width, height: self.height, fps_num: self.fps_num, fps_den: self.fps_den,
            bitrate: self.bitrate, keyint: self.keyint,
            rc: unsafe { self.rc.text()? }.to_owned(), quality: unsafe { self.quality.text()? }.to_owned(),
            full: self.full != 0, colorspace: self.colorspace, primaries: self.primaries, transfer: self.transfer,
        })
    }

    fn of(s: &wire::Settings) -> Self {
        Self {
            width: s.width, height: s.height, fps_num: s.fps_num, fps_den: s.fps_den,
            bitrate: s.bitrate, keyint: s.keyint,
            rc: Bytes::of(s.rc.as_bytes()), quality: Bytes::of(s.quality.as_bytes()),
            full: s.full as u32, colorspace: s.colorspace, primaries: s.primaries, transfer: s.transfer,
        }
    }
}

#[repr(C)]
pub struct PacketView {
    data: Bytes, pts: i64, dts: i64, key: u32,
}

#[repr(C)]
pub struct CapabilityView {
    adapter: AdapterView, mask: u32, reasons: [Bytes; 3],
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Native {
    ctx: Context,
    enumerate: extern "C" fn(Context) -> i32,
    adapter: extern "C" fn(Context, usize, *mut AdapterView) -> i32,
    probe: extern "C" fn(Context, usize, usize) -> i32,
    open: extern "C" fn(Context, usize, usize, *const SettingsView, *mut Bytes) -> i32,
    frame: extern "C" fn(Context, i64, *const u8, *const u8) -> i32,
    flush: extern "C" fn(Context) -> i32,
    next: extern "C" fn(Context, *mut PacketView) -> i32,
    error: extern "C" fn(Context) -> Bytes,
}

impl Native {
    fn error(&self) -> String {
        let message = (self.error)(self.ctx);
        match unsafe { message.text() } {
            Ok(s) if !s.is_empty() => s.to_owned(),
            _ => "Native backend failure".to_owned(),
        }
    }

    fn check(&self, code: i32) -> Result<()> {
        if code == 1 { Ok(()) } else { Err(self.error()) }
    }
}

impl worker::Backend for Native {
    fn adapters(&mut self) -> Result<Vec<wire::Adapter>> {
        let n = (self.enumerate)(self.ctx);
        if n < 0 { return Err(self.error()); }
        if n as usize > wire::ADAPTERS { return Err("Too many adapters".into()); }
        let mut list = Vec::new();
        for index in 0..n as usize {
            let mut a = AdapterView::of(&wire::Adapter::default());
            self.check((self.adapter)(self.ctx, index, &mut a))?;
            list.push(unsafe { a.owned()? });
        }
        Ok(list)
    }

    fn probe(&mut self, slot: usize, codec: usize) -> Result<()> {
        self.check((self.probe)(self.ctx, slot, codec))
    }

    fn open(&mut self, slot: usize, codec: usize, settings: &wire::Settings) -> Result<&[u8]> {
        let mut header = Bytes::of(&[]);
        self.check((self.open)(self.ctx, slot, codec, &SettingsView::of(settings), &mut header))?;
        unsafe { header.read(self) }
    }

    fn frame(&mut self, pts: i64, y: &[u8], uv: &[u8]) -> Result<()> {
        self.check((self.frame)(self.ctx, pts, y.as_ptr(), uv.as_ptr()))
    }

    fn flush(&mut self) -> Result<()> { self.check((self.flush)(self.ctx)) }

    fn next(&mut self) -> Result<Option<worker::PacketRef<'_>>> {
        let mut p = PacketView { data: Bytes::of(&[]), pts: 0, dts: 0, key: 0 };
        match (self.next)(self.ctx, &mut p) {
            0 => Ok(None),
            1 => Ok(Some(worker::PacketRef {
                data: unsafe { p.data.read(self)? }, pts: p.pts, dts: p.dts, key: p.key != 0,
            })),
            _ => Err(self.error()),
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn gb_worker_run(backend: *const Native) -> i32 {
    catch_unwind(AssertUnwindSafe(|| {
        let Some(mut native) = (unsafe { backend.as_ref() }).copied() else { return 2; };
        // Inherited handles are byte-mode pipes. Never print diagnostics on stdout.
        let mut input = std::io::stdin().lock();
        let mut output = std::io::stdout().lock();
        worker::serve(&mut native, &mut input, &mut output)
    })).unwrap_or(2)
}

#[repr(C)]
pub struct Channel {
    ctx: Context,
    exchange: extern "C" fn(Context, u32, Bytes, u32, *mut Bytes) -> u32,
}

impl client::Transport for Channel {
    fn exchange(&mut self, kind: u32, data: &[u8], timeout: u32) -> Result<&[u8]> {
        let mut reply = Bytes::of(&[]);
        let code = (self.exchange)(self.ctx, kind, Bytes::of(data), timeout, &mut reply);
        let payload = unsafe { reply.read(self)? };
        match code {
            wire::RESULT => Ok(payload),
            wire::FAILURE => {
                let mut r = wire::Reader(payload);
                let text = r.text()?;
                r.finish()?;
                Err(text)
            }
            0 if !payload.is_empty() => Err(String::from_utf8_lossy(payload).into_owned()),
            _ => Err("Unexpected worker response".into()),
        }
    }
}

fn protect(f: impl FnOnce() -> Result<()>) -> *mut c_char {
    let issue = match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(())) => return ptr::null_mut(),
        Ok(Err(message)) => message,
        Err(_) => String::from("Internal Rust bridge error"),
    };
    let message: &str = if issue.is_empty() { "Unknown encoder error" } else { &issue };
    CString::new(message.replace('\0', "?")).unwrap_or_default().into_raw()
}

#[no_mangle]
pub unsafe extern "C" fn gb_error_free(error: *mut c_char) {
    if !error.is_null() { drop(unsafe { CString::from_raw(error) }); }
}

#[no_mangle]
pub extern "C" fn gb_discover(mut channel: Channel, ctx: Context,
    emit: extern "C" fn(Context, *const CapabilityView) -> i32) -> *mut c_char {
    protect(|| {
        for item in client::discover(&mut channel)? {
            let cap = CapabilityView {
                adapter: AdapterView::of(&item.adapter), mask: item.mask,
                reasons: std::array::from_fn(|i| Bytes::of(item.reasons[i].as_bytes())),
            };
            if emit(ctx, &cap) != 1 { return Err("Could not store worker capabilities".into()); }
        }
        Ok(())
    })
}

type Client = client::Client<Channel>;

#[no_mangle]
pub unsafe extern "C" fn gb_client_open(
    channel: Channel, adapter: *const AdapterView, codec: Bytes, settings: *const SettingsView,
    result: *mut Context, header: *mut Bytes,
) -> *mut c_char {
    protect(|| {
        if result.is_null() || header.is_null() { return Err("Missing client output".into()); }
        unsafe {
            result.write(ptr::null_mut());
            header.write(Bytes::of(&[]));
        }
        let device = unsafe { adapter.as_ref().ok_or("Missing adapter")?.owned()? };
        let s = unsafe { settings.as_ref().ok_or("Missing settings")?.owned()? };
        let client = Box::new(Client::open(channel, &device, unsafe { codec.text()? }, &s)?);
        unsafe {
            header.write(Bytes::of(&client.header));
            result.write(Box::into_raw(client).cast());
        }
        Ok(())
    })
}

#[no_mangle]
pub unsafe extern "C" fn gb_client_close(handle: Context) {
    if !handle.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| drop(unsafe { Box::from_raw(handle.cast::<Client>()) })));
    }
}

#[no_mangle]
pub unsafe extern "C" fn gb_client_send(
    handle: Context, y: *const u8, py: i32, uv: *const u8, puv: i32, pts: i64,
) -> *mut c_char {
    protect(|| {
        let c = unsafe { handle.cast::<Client>().as_mut() }.ok_or("Worker not open")?;
        if y.is_null() || uv.is_null() || py <= 0 || puv <= 0 { return Err("Invalid worker frame".into()); }
        let (width, height) = c.dimensions();
        // OBS guarantees initialized pixels, not initialized pitch padding.
        // Check offsets before taking a view of just the visible part of each row.
        client::plane_len(py as usize, height, width)?;
        client::plane_len(puv as usize, height / 2, width)?;
        let luma = (0..height).map(|row| unsafe {
            slice::from_raw_parts(y.add(row * py as usize), width)
        });
        let chroma = (0..height / 2).map(|row| unsafe {
            slice::from_raw_parts(uv.add(row * puv as usize), width)
        });
        c.send(luma, chroma, pts)
    })
}

#[no_mangle]
pub unsafe extern "C" fn gb_client_flush(handle: Context) -> *mut c_char {
    protect(|| unsafe { handle.cast::<Client>().as_mut() }.ok_or("Worker not open")?.flush())
}

#[no_mangle]
pub unsafe extern "C" fn gb_client_receive(handle: Context, out: *mut PacketView) -> i32 {
    catch_unwind(AssertUnwindSafe(|| {
        let Some(c) = (unsafe { handle.cast::<Client>().as_mut() }) else { return 0; };
        if out.is_null() { return 0; }
        let Some(p) = c.receive() else { return 0; };
        unsafe { out.write(PacketView {
            data: Bytes::of(&p.data), pts: p.pts, dts: p.dts, key: p.key as u32,
        }) };
        1
    })).unwrap_or(0)
}

#[no_mangle]
pub unsafe extern "C" fn gb_client_count(handle: *const c_void) -> u32 {
    unsafe { handle.cast::<Client>().as_ref() }.map_or(0, |c| c.count)
}

#[no_mangle]
pub unsafe extern "C" fn gb_delay(
    delay: *mut policy::Delay, frame: i64, ticks: u32, has_packet: i32, pts: i64,
) -> i32 {
    let Some(d) = (unsafe { delay.as_mut() }) else { return 1; };
    d.exceeded(frame, ticks, (has_packet != 0).then_some(pts)) as i32
}

#[no_mangle]
pub extern "C" fn gb_candidate(software: i32, known: i32, flags: u32) -> i32 {
    policy::encoding_candidate(software != 0, (known != 0).then_some(flags)) as i32
}

#[no_mangle]
pub unsafe extern "C" fn gb_enhanced_output(name: Bytes) -> i32 {
    policy::enhanced_output(unsafe { name.text() }.unwrap_or("")) as i32
}

#[repr(C)]
pub struct BindingView { identity: Bytes, codec: Bytes }
#[repr(C)]
pub struct TrackView {
    selected: Bytes, codec: Bytes, rc: Bytes, quality: Bytes,
    bitrate: i64, keyint: i64, hdr: i32,
}
#[repr(C)]
pub struct PlanView { binding: usize, keyint: i64, rc: Bytes, quality: Bytes }

#[no_mangle]
pub unsafe extern "C" fn gb_plan_track(
    bindings: *const BindingView, count: usize, track: *const TrackView, plan: *mut PlanView,
) -> *mut c_char {
    protect(|| {
        let t = unsafe { track.as_ref() }.ok_or("Missing enhanced track")?;
        if plan.is_null() || count > wire::ADAPTERS * wire::CODECS.len() {
            return Err("Invalid enhanced plan".into());
        }
        let mut pairs = Vec::with_capacity(count);
        if count != 0 {
            if bindings.is_null() { return Err("Missing bindings".into()); }
            for b in unsafe { slice::from_raw_parts(bindings, count) } {
                pairs.push(unsafe { (b.identity.text()?, b.codec.text()?) });
            }
        }
        let p = unsafe { policy::plan_track(&pairs, t.selected.text()?, t.codec.text()?,
            t.hdr != 0, t.bitrate, t.keyint, t.rc.text()?, t.quality.text()?)? };
        unsafe { plan.write(PlanView {
            binding: p.binding, keyint: p.keyint,
            rc: Bytes::of(p.rc.as_bytes()), quality: Bytes::of(p.quality.as_bytes()),
        }) };
        Ok(())
    })
}
