// SPDX-License-Identifier: GPL-2.0-or-later
use crate::{policy, wire::*, Result};
use std::io::{Read, Write};

/// Slots index the native enumeration snapshot, not the unfiltered DXGI list.
/// A consumed backend is dropped on EOF, failure or Stop.
pub trait Backend {
    fn adapters(&mut self) -> Result<Vec<Adapter>>;
    fn probe(&mut self, slot: usize, codec: usize) -> Result<()>;
    fn open(&mut self, slot: usize, codec: usize, settings: &Settings) -> Result<&[u8]>;
    fn frame(&mut self, pts: i64, y: &[u8], uv: &[u8]) -> Result<()>;
    fn flush(&mut self) -> Result<()>;
    fn next(&mut self) -> Result<Option<PacketRef<'_>>>;
}

pub struct PacketRef<'a> {
    pub data: &'a [u8],
    pub pts: i64,
    pub dts: i64,
    pub key: bool,
}

struct Session {
    pixels: usize,
    flushed: bool,
}

fn packets(backend: &mut impl Backend) -> Result<Vec<u8>> {
    let mut out = Writer::default();
    out.u32(0);
    let mut count = 0_u32;
    while let Some(packet) = backend.next()? {
        if count as usize >= PACKETS { return Err("Worker packet count exceeded".into()); }
        out.i64(packet.pts);
        out.i64(packet.dts);
        out.u32(packet.key as u32);
        out.blob(packet.data)?;
        count += 1;
    }
    out.0[..4].copy_from_slice(&count.to_le_bytes());
    Ok(out.0)
}

fn probe(backend: &mut impl Backend, list: &[Adapter]) -> Result<Vec<u8>> {
    let mut out = Writer::default();
    out.u32(list.len() as u32);
    for (slot, adapter) in list.iter().enumerate() {
        out.adapter(adapter)?;
        let mut mask = 0;
        let mut reasons = [String::new(), String::new(), String::new()];
        for (index, reason) in reasons.iter_mut().enumerate() {
            if adapter.vendor != 0x1002 {
                *reason = "Backend not implemented".into();
            } else {
                match backend.probe(slot, index) {
                    Ok(()) => mask |= 1 << index,
                    Err(message) => *reason = message,
                }
            }
        }
        out.u32(mask);
        for reason in reasons { out.text(&reason)?; }
    }
    Ok(out.0)
}

fn run(backend: &mut impl Backend, input: &mut impl Read, output: &mut impl Write) -> Result<()> {
    let mut buffer = Vec::new();
    let mut active: Option<Session> = None;
    while let Some(kind) = read_request(input, &mut buffer)? {
        let mut r = Reader(&buffer);
        let response = match (&mut active, kind) {
            (None, PROBE) => {
                r.finish()?;
                let devices = backend.adapters()?;
                if devices.len() > ADAPTERS { return Err("Too many adapters".into()); }
                return reply(output, RESULT, &probe(backend, &devices)?);
            }
            (None, INIT) => {
                let requested = r.adapter()?;
                let id = r.text()?;
                let settings = r.settings()?;
                r.finish()?;
                let devices = backend.adapters()?;
                if devices.len() > ADAPTERS { return Err("Too many adapters".into()); }
                let slot = policy::select(&devices, &requested)?;
                let codec = CODECS.iter().position(|&c| c == id.as_str()).ok_or("Unknown codec")?;
                let pixels = policy::validate(&settings)?;
                let header = backend.open(slot, codec, &settings)?;
                if header.is_empty() { return Err("Worker returned an empty codec header".into()); }
                let mut out = Writer::default();
                out.blob(header)?;
                active = Some(Session { pixels, flushed: false });
                out.0
            }
            (None, _) => return Err("Initialization required".into()),
            (Some(session), FRAME) if !session.flushed => {
                let pts = r.i64()?;
                if r.0.len() != session.pixels + session.pixels / 2 {
                    return Err("Invalid NV12 frame size".into());
                }
                let (y, uv) = r.0.split_at(session.pixels);
                backend.frame(pts, y, uv)?;
                packets(backend)?
            }
            (Some(session), FLUSH) => {
                r.finish()?;
                if !session.flushed {
                    backend.flush()?;
                    session.flushed = true;
                }
                packets(backend)?
            }
            (Some(_), STOP) => {
                r.finish()?;
                return reply(output, RESULT, &[]);
            }
            (Some(_), _) => return Err("Unsupported request".into()),
        };
        reply(output, RESULT, &response)?;
    }
    Ok(())
}

pub fn serve(backend: &mut impl Backend, input: &mut impl Read, output: &mut impl Write) -> i32 {
    match run(backend, input, output) {
        Ok(()) => 0,
        Err(message) => {
            let mut out = Writer::default();
            if out.text(&message).is_err() {
                let _ = out.text("Worker error exceeds message limit");
            }
            let _ = reply(output, FAILURE, &out.0);
            1
        }
    }
}
