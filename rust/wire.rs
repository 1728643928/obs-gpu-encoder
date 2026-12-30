// SPDX-License-Identifier: GPL-2.0-or-later
//! GBE1 is a little-endian byte stream. No native struct overlays or implicit padding.
use crate::Result;
use std::io::{Read, Write};

pub const MAGIC: u32 = 0x3145_4247;
pub const LIMIT: usize = 128 << 20;
pub const STR_LIMIT: usize = 65_536;
pub const ADAPTERS: usize = 16;
pub const PACKETS: usize = 240;
pub const CODECS: [&str; 3] = ["h264", "hevc", "av1"];

pub const PROBE: u32 = 1;
pub const INIT: u32 = 2;
pub const FRAME: u32 = 3;
pub const FLUSH: u32 = 4;
pub const STOP: u32 = 5;
pub const RESULT: u32 = 10;
pub const FAILURE: u32 = 11;

#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub struct Adapter {
    pub index: u32,
    pub vendor: u32,
    pub device: u32,
    pub subsystem: u32,
    pub revision: u32,
    pub ordinal: u32,
    pub luid: u64,
    pub dedicated: u64,
    pub name: String,
    pub identity: String,
}

#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub width: i32,
    pub height: i32,
    pub fps_num: i32,
    pub fps_den: i32,
    pub bitrate: i32,
    pub keyint: i32,
    pub rc: String,
    pub quality: String,
    pub full: bool,
    pub colorspace: i32,
    pub primaries: i32,
    pub transfer: i32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Packet {
    pub pts: i64,
    pub dts: i64,
    pub key: bool,
    pub data: Vec<u8>,
}

pub struct Reader<'a>(pub &'a [u8]);

impl<'a> Reader<'a> {
    pub fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        if n > LIMIT || n > self.0.len() {
            return Err("Truncated worker message".into());
        }
        let (part, rest) = self.0.split_at(n);
        self.0 = rest;
        Ok(part)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N]> {
        self.take(N)?.try_into().map_err(|_| "Invalid field size".into())
    }

    pub fn u32(&mut self) -> Result<u32> { Ok(u32::from_le_bytes(self.array()?)) }
    fn i32(&mut self) -> Result<i32> { Ok(i32::from_le_bytes(self.array()?)) }
    fn u64(&mut self) -> Result<u64> { Ok(u64::from_le_bytes(self.array()?)) }
    pub fn i64(&mut self) -> Result<i64> { Ok(i64::from_le_bytes(self.array()?)) }

    pub fn text(&mut self) -> Result<String> {
        let n = self.u32()? as usize;
        if n > STR_LIMIT { return Err("Invalid worker string".into()); }
        String::from_utf8(self.take(n)?.to_vec()).map_err(|_| "Invalid UTF-8".into())
    }

    pub fn blob(&mut self) -> Result<&'a [u8]> {
        let n = self.u32()? as usize;
        self.take(n)
    }

    pub fn finish(self) -> Result<()> {
        if self.0.is_empty() { Ok(()) } else { Err("Trailing worker message data".into()) }
    }

    pub fn adapter(&mut self) -> Result<Adapter> {
        Ok(Adapter {
            index: self.u32()?, vendor: self.u32()?, device: self.u32()?,
            subsystem: self.u32()?, revision: self.u32()?, ordinal: self.u32()?,
            luid: self.u64()?, dedicated: self.u64()?,
            name: self.text()?, identity: self.text()?,
        })
    }

    pub fn settings(&mut self) -> Result<Settings> {
        Ok(Settings {
            width: self.i32()?, height: self.i32()?,
            fps_num: self.i32()?, fps_den: self.i32()?,
            bitrate: self.i32()?, keyint: self.i32()?,
            rc: self.text()?, quality: self.text()?, full: self.u32()? != 0,
            colorspace: self.i32()?, primaries: self.i32()?, transfer: self.i32()?,
        })
    }

    pub fn packets(mut self) -> Result<Vec<Packet>> {
        let count = self.u32()? as usize;
        if count > PACKETS { return Err("Worker packet count exceeded".into()); }
        let mut out = Vec::with_capacity(count);
        for _ in 0..count {
            out.push(Packet {
                pts: self.i64()?, dts: self.i64()?, key: self.u32()? != 0,
                data: self.blob()?.to_vec(),
            });
        }
        self.finish()?;
        Ok(out)
    }
}

#[derive(Default)]
pub struct Writer(pub Vec<u8>);

impl Writer {
    pub fn u32(&mut self, n: u32) { self.0.extend_from_slice(&n.to_le_bytes()); }
    pub fn i64(&mut self, n: i64) { self.0.extend_from_slice(&n.to_le_bytes()); }

    pub fn blob(&mut self, data: &[u8]) -> Result<()> {
        if self.0.len() > LIMIT - 4 || data.len() > LIMIT - 4 - self.0.len() {
            return Err("Worker message limit exceeded".into());
        }
        self.u32(data.len() as u32);
        self.0.extend_from_slice(data);
        Ok(())
    }

    pub fn text(&mut self, value: &str) -> Result<()> {
        if value.len() > STR_LIMIT { return Err("Invalid worker string".into()); }
        self.blob(value.as_bytes())
    }

    pub fn adapter(&mut self, a: &Adapter) -> Result<()> {
        for n in [a.index, a.vendor, a.device, a.subsystem, a.revision, a.ordinal] {
            self.u32(n);
        }
        self.0.extend_from_slice(&a.luid.to_le_bytes());
        self.0.extend_from_slice(&a.dedicated.to_le_bytes());
        self.text(&a.name)?;
        self.text(&a.identity)
    }

    pub fn settings(&mut self, s: &Settings) -> Result<()> {
        for n in [s.width, s.height, s.fps_num, s.fps_den, s.bitrate, s.keyint] {
            self.u32(n as u32);
        }
        self.text(&s.rc)?;
        self.text(&s.quality)?;
        self.u32(s.full as u32);
        for n in [s.colorspace, s.primaries, s.transfer] { self.u32(n as u32); }
        Ok(())
    }
}

pub fn read_request(input: &mut impl Read, body: &mut Vec<u8>) -> Result<Option<u32>> {
    let mut header = [0; 16];
    // EOF between requests is normal when OBS closes the pipe.
    match input.read_exact(&mut header[..1]) {
        Err(e) if matches!(e.kind(), std::io::ErrorKind::UnexpectedEof | std::io::ErrorKind::BrokenPipe) =>
            return Ok(None),
        Err(e) => return Err(e.to_string()),
        Ok(()) => {}
    }
    input.read_exact(&mut header[1..]).map_err(|_| "Truncated worker header")?;
    let mut r = Reader(&header);
    if r.u32()? != MAGIC { return Err("Invalid request".into()); }
    let kind = r.u32()?;
    let len = r.u32()? as usize;
    let _reserved = r.u32()?;
    if len > LIMIT { return Err("Invalid request".into()); }
    // Reuse initialized storage between frames of the same size.
    if len > body.len() {
        body.try_reserve(len - body.len()).map_err(|_| "Cannot reserve worker input")?;
    }
    body.resize(len, 0);
    for chunk in body.chunks_mut(1 << 20) {
        input.read_exact(chunk).map_err(|_| "Truncated worker payload")?;
    }
    Ok(Some(kind))
}

pub fn reply(output: &mut impl Write, kind: u32, data: &[u8]) -> Result<()> {
    if data.len() > LIMIT { return Err("Worker message limit exceeded".into()); }
    let mut header = [0u8; 16];
    for (field, n) in header.chunks_exact_mut(4).zip([MAGIC, kind, data.len() as u32, 0]) {
        field.copy_from_slice(&n.to_le_bytes());
    }
    output.write_all(&header).map_err(|_| "OBS disconnected")?;
    for block in data.chunks(1 << 20) {
        output.write_all(block).map_err(|_| "OBS disconnected")?;
    }
    output.flush().map_err(|_| "OBS disconnected".into())
}
