// SPDX-License-Identifier: GPL-2.0-or-later
use crate::{client, ffi, policy, wire::*, worker, Result};
use std::mem::size_of;

fn gpu() -> Adapter {
    Adapter {
        index: 3, vendor: 0x1002, device: 0x13c0, subsystem: 1, revision: 2, ordinal: 0,
        luid: 0x1020_3040_5060_7080, dedicated: 1 << 33,
        name: "GPU 核显".into(), identity: "1002_13c0_1_2_0".into(),
    }
}

fn settings() -> Settings {
    Settings {
        width: 64, height: 64, fps_num: 60_000, fps_den: 1001, bitrate: 160, keyint: 2,
        rc: "cbr".into(), quality: "balanced".into(), full: true,
        colorspace: 6, primaries: 6, transfer: 13,
    }
}

#[test]
fn ffi_sizes_match_bridge_h() {
    assert_eq!(size_of::<ffi::Bytes>(), 16);
    assert_eq!(size_of::<ffi::AdapterView>(), 72);
    assert_eq!(size_of::<ffi::SettingsView>(), 72);
    assert_eq!(size_of::<ffi::PacketView>(), 40);
    assert_eq!(size_of::<ffi::CapabilityView>(), 128);
    assert_eq!(size_of::<ffi::Native>(), 72);
    assert_eq!(size_of::<ffi::Channel>(), 16);
    assert_eq!(size_of::<policy::Delay>(), 16);
    assert_eq!(size_of::<ffi::BindingView>(), 32);
    assert_eq!(size_of::<ffi::TrackView>(), 88);
    assert_eq!(size_of::<ffi::PlanView>(), 48);
}

#[test]
fn exact_gbe1_header_and_signed_pts() {
    let mut bytes = Vec::new();
    reply(&mut bytes, FRAME, &(-1001_i64).to_le_bytes()).unwrap();
    assert_eq!(&bytes[..16], b"GBE1\x03\0\0\0\x08\0\0\0\0\0\0\0");
    let mut payload = Vec::new();
    assert_eq!(read_request(&mut bytes.as_slice(), &mut payload).unwrap(), Some(FRAME));
    assert_eq!(Reader(&payload).i64().unwrap(), -1001);
}

#[test]
fn roundtrip_and_reject_every_truncation() {
    let mut w = Writer::default();
    w.adapter(&gpu()).unwrap();
    w.settings(&settings()).unwrap();
    let parse = |data: &[u8]| -> Result<()> {
        let mut r = Reader(data);
        assert_eq!(r.adapter()?, gpu());
        assert_eq!(r.settings()?, settings());
        r.finish()
    };
    parse(&w.0).unwrap();
    for i in 0..w.0.len() { assert!(parse(&w.0[..i]).is_err()); }
    w.0.push(0);
    assert!(parse(&w.0).is_err());
}

#[test]
fn reject_unbounded_or_incomplete_payloads() {
    let mut w = Writer::default();
    assert!(w.text(&"a".repeat(STR_LIMIT + 1)).is_err());
    assert!(Reader(&[1, 0, 0, 0, 255]).text().is_err());
    assert!(Reader(&[241, 0, 0, 0]).packets().is_err());
    assert!(Reader(&[0, 0, 0, 0, 0]).packets().is_err());
    let mut header = *b"GBE1\x01\0\0\0\xff\xff\xff\xff\0\0\0\0";
    let mut buf = Vec::new();
    assert!(read_request(&mut &header[..], &mut buf).is_err());
    assert_eq!(buf.capacity(), 0);
    header[0] = 0;
    assert!(read_request(&mut &header[..], &mut buf).is_err());
}

#[test]
fn only_real_devices_and_exact_identity() {
    assert!(policy::encoding_candidate(false, None));
    assert!(!policy::encoding_candidate(true, None));
    assert!(policy::encoding_candidate(false, Some(0x2303)));
    assert!(!policy::encoding_candidate(false, Some(0x342)));
    assert!(!policy::encoding_candidate(false, Some(4)));
    let first = gpu();
    let mut second = gpu();
    second.ordinal += 1;
    second.identity = "1002_13c0_1_2_1".into();
    second.index += 1;
    second.luid += 1;
    let list = [first, second.clone()];
    assert_eq!(policy::select(&list, &second), Ok(1));
    second.index -= 1;
    assert!(policy::select(&list, &second).is_err());
    second.index += 1;
    second.luid -= 1;
    assert!(policy::select(&list, &second).is_err());
}

#[test]
fn valid_frame_and_gop_bounds() {
    let mut s = settings();
    assert_eq!(policy::validate(&s), Ok(4096));
    s.width = 65;
    assert!(policy::validate(&s).is_err());
    s.width = 8192;
    s.height = 8192;
    assert_eq!(policy::validate(&s), Ok(8192 * 8192));
    s.fps_num = 1;
    assert!(policy::validate(&s).is_err());
    s.fps_num = i32::MAX;
    s.fps_den = 1;
    assert!(policy::validate(&s).is_err());
}

#[test]
fn enhanced_binding_is_exact_and_never_chooses_a_fallback() {
    for name in ["adv_stream", "simple_stream"] { assert!(!policy::enhanced_output(name)); }
    assert!(policy::enhanced_output("rtmp multitrack video"));
    let bindings = [("dgpu", "av1"), ("igpu", "h264")];
    let plan = |codec: &str, hdr: bool, rate: i64, rc: &str| {
        policy::plan_track(&bindings, "igpu", codec, hdr, rate, 0, rc, "other")
    };
    let p = plan("h264", false, 160, "VBR").unwrap();
    assert_eq!((p.binding, p.rc, p.quality, p.keyint), (1, "vbr_peak", "balanced", 2));
    assert!(plan("av1", false, 6000, "CBR").is_err());
    assert!(plan("h264", true, 6000, "CBR").is_err());
    assert!(plan("h264", false, 0, "CBR").is_err());
    assert!(plan("h264", false, 160, "CQP").is_err());
}

#[test]
fn delay_is_media_time_even_without_output() {
    let mut d = policy::Delay::default();
    assert!(!d.exceeded(1001, 60_000, Some(0)));
    assert!(!d.exceeded(299 * 1001, 60_000, None));
    assert!(d.exceeded(300 * 1001, 60_000, None));
    assert!(d.exceeded(i64::MAX, 60, Some(i64::MIN)));
    let mut d = policy::Delay::default();
    assert!(!d.exceeded(900, 60, None));
    assert!(!d.exceeded(1200, 60, None));
    assert!(d.exceeded(1203, 60, None));
}

#[derive(Default)]
struct Fake {
    sent: usize,
    flushed: usize,
    ready: bool,
}

impl worker::Backend for Fake {
    fn adapters(&mut self) -> Result<Vec<Adapter>> { Ok(vec![gpu()]) }
    fn probe(&mut self, _: usize, codec: usize) -> Result<()> {
        if codec == 2 { Err("AV1 unavailable".into()) } else { Ok(()) }
    }
    fn open(&mut self, slot: usize, codec: usize, s: &Settings) -> Result<&[u8]> {
        assert_eq!((slot, codec, s), (0, 0, &settings()));
        Ok(&[1, 2])
    }
    fn frame(&mut self, pts: i64, y: &[u8], uv: &[u8]) -> Result<()> {
        assert_eq!((pts, y.len(), uv.len()), (-1, 4096, 2048));
        self.sent += 1;
        self.ready = true;
        Ok(())
    }
    fn flush(&mut self) -> Result<()> { self.flushed += 1; Ok(()) }
    fn next(&mut self) -> Result<Option<worker::PacketRef<'_>>> {
        if !std::mem::take(&mut self.ready) { return Ok(None); }
        Ok(Some(worker::PacketRef { pts: -1, dts: -2, key: true, data: &[3, 4] }))
    }
}

fn init(a: &Adapter) -> Vec<u8> {
    let mut b = Writer::default();
    b.adapter(a).unwrap();
    b.text("h264").unwrap();
    b.settings(&settings()).unwrap();
    let mut input = Vec::new();
    reply(&mut input, INIT, &b.0).unwrap();
    input
}

#[test]
fn worker_frame_flush_stop_and_packet_order() {
    let mut input = init(&gpu());
    let mut frame = (-1_i64).to_le_bytes().to_vec();
    frame.resize(8 + 6144, 0);
    reply(&mut input, FRAME, &frame).unwrap();
    for kind in [FLUSH, FLUSH, STOP] { reply(&mut input, kind, &[]).unwrap(); }
    let mut backend = Fake::default();
    let mut out = Vec::new();
    assert_eq!(worker::serve(&mut backend, &mut input.as_slice(), &mut out), 0);
    assert_eq!((backend.sent, backend.flushed), (1, 1));
    let mut stream = out.as_slice();
    let mut data = Vec::new();
    assert_eq!(read_request(&mut stream, &mut data).unwrap(), Some(RESULT));
    assert_eq!(Reader(&data).blob().unwrap(), &[1, 2]);
    assert_eq!(read_request(&mut stream, &mut data).unwrap(), Some(RESULT));
    assert_eq!(Reader(&data).packets().unwrap(), vec![Packet {
        pts: -1, dts: -2, key: true, data: vec![3, 4],
    }]);
    for _ in 0..2 {
        assert_eq!(read_request(&mut stream, &mut data).unwrap(), Some(RESULT));
        assert!(Reader(&data).packets().unwrap().is_empty());
    }
    assert_eq!(read_request(&mut stream, &mut data).unwrap(), Some(RESULT));
    assert!(data.is_empty() && stream.is_empty());
}

#[test]
fn changed_luid_fails_before_open() {
    let mut a = gpu();
    a.luid += 1;
    let mut out = Vec::new();
    assert_eq!(worker::serve(&mut Fake::default(), &mut init(&a).as_slice(), &mut out), 1);
    let mut data = Vec::new();
    assert_eq!(read_request(&mut out.as_slice(), &mut data).unwrap(), Some(FAILURE));
    assert_eq!(Reader(&data).text().unwrap(), "GPU changed; restart OBS");
}

#[test]
fn plane_size_excludes_last_row_padding() {
    assert_eq!(client::plane_len(68, 64, 64), Ok(63 * 68 + 64));
    assert!(client::plane_len(63, 64, 64).is_err());
    assert!(client::plane_len(usize::MAX, 2, 64).is_err());
}

#[test]
fn queue_limit_stops_use_of_failed_channel() {
    struct Mock(Vec<u8>);
    impl client::Transport for Mock {
        fn exchange(&mut self, kind: u32, _: &[u8], timeout: u32) -> Result<&[u8]> {
            match kind {
                INIT => { assert_eq!(timeout, 15_000); Ok(&[1, 0, 0, 0, 7]) }
                FRAME => { assert_eq!(timeout, 8000); Ok(&self.0) }
                _ => panic!("no additional exchange after a poisoned channel"),
            }
        }
    }
    let mut batch = Writer::default();
    batch.u32(PACKETS as u32);
    for n in 0..PACKETS {
        batch.i64(n as i64);
        batch.i64(n as i64);
        batch.u32(0);
        batch.blob(&[0]).unwrap();
    }
    let mut c = client::Client::open(Mock(batch.0), &gpu(), "h264", &settings()).unwrap();
    let data = [0; 4096];
    assert!(c.send(data.chunks(64), data.chunks(64), 0).is_err());
    c.send(data.chunks(64), data[..2048].chunks(64), 0).unwrap();
    assert!(c.send(data.chunks(64), data[..2048].chunks(64), 1).is_err());
    assert!(c.flush().is_err());
    assert_eq!(c.count, 240);
}
