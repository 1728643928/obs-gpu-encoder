// SPDX-License-Identifier: GPL-2.0-or-later
use crate::{policy, wire::*, Result};
use std::collections::VecDeque;

/// The native channel retains its reply until the next exchange.
/// Each timeout covers a complete request, including all four I/O phases.
pub trait Transport {
    fn exchange(&mut self, kind: u32, data: &[u8], timeout_ms: u32) -> Result<&[u8]>;
}

pub struct Capability {
    pub adapter: Adapter,
    pub mask: u32,
    pub reasons: [String; 3],
}

pub fn discover(channel: &mut impl Transport) -> Result<Vec<Capability>> {
    let mut r = Reader(channel.exchange(PROBE, &[], 20_000)?);
    let n = r.u32()? as usize;
    if n > ADAPTERS { return Err("Too many worker adapters".into()); }
    let mut list = Vec::with_capacity(n);
    for _ in 0..n {
        list.push(Capability {
            adapter: r.adapter()?, mask: r.u32()?,
            reasons: [r.text()?, r.text()?, r.text()?],
        });
    }
    r.finish()?;
    Ok(list)
}

pub struct Client<T: Transport> {
    transport: T,
    width: usize,
    height: usize,
    frame: Vec<u8>,
    pub header: Vec<u8>,
    pending: VecDeque<Packet>,
    current: Option<Packet>,
    pub count: u32,
    flushed: bool,
    failed: bool,
}

impl<T: Transport> Client<T> {
    pub fn open(mut channel: T, device: &Adapter, codec: &str, s: &Settings) -> Result<Self> {
        let pixels = policy::validate(s)?;
        if !CODECS.contains(&codec) { return Err("Unknown codec".into()); }
        let mut init = Writer::default();
        init.adapter(device)?;
        init.text(codec)?;
        init.settings(s)?;
        let mut r = Reader(channel.exchange(INIT, &init.0, 15_000)?);
        let header = r.blob()?.to_vec();
        r.finish()?;
        if header.is_empty() { return Err("Worker returned an empty codec header".into()); }
        let mut frame = Vec::new();
        frame.try_reserve_exact(8 + pixels + pixels / 2).map_err(|_| "Cannot reserve NV12 frame")?;
        Ok(Self {
            transport: channel, width: s.width as usize, height: s.height as usize, frame, header,
            pending: VecDeque::new(), current: None, count: 0, flushed: false, failed: false,
        })
    }

    fn request(&mut self, kind: u32) -> Result<()> {
        if self.failed { return Err("Worker channel unavailable".into()); }
        // A failed or malformed exchange may leave the byte stream out of sync.
        self.failed = true;
        let data: &[u8] = if kind == FRAME { &self.frame } else { &[] };
        let packets = Reader(self.transport.exchange(kind, data, 8_000)?).packets()?;
        if packets.len() + self.pending.len() > PACKETS {
            return Err("Worker packet queue exceeded".into());
        }
        self.count = self.count.saturating_add(packets.len() as u32);
        self.pending.extend(packets);
        self.failed = false;
        Ok(())
    }

    pub fn dimensions(&self) -> (usize, usize) { (self.width, self.height) }

    pub fn send<'a>(
        &mut self,
        y: impl ExactSizeIterator<Item = &'a [u8]>,
        uv: impl ExactSizeIterator<Item = &'a [u8]>,
        pts: i64,
    ) -> Result<()> {
        if self.flushed { return Err("Frame after flush".into()); }
        if self.failed { return Err("Worker channel unavailable".into()); }
        if y.len() != self.height || uv.len() != self.height / 2 {
            return Err("Invalid NV12 plane height".into());
        }
        self.frame.clear();
        self.frame.extend_from_slice(&pts.to_le_bytes());
        for row in y.chain(uv) {
            if row.len() != self.width { return Err("Invalid NV12 row width".into()); }
            self.frame.extend_from_slice(row);
        }
        self.request(FRAME)
    }

    pub fn flush(&mut self) -> Result<()> {
        if self.flushed { return Ok(()); }
        self.request(FLUSH)?;
        self.flushed = true;
        Ok(())
    }

    pub fn receive(&mut self) -> Option<&Packet> {
        self.current = Some(self.pending.pop_front()?);
        self.current.as_ref()
    }
}

pub fn plane_len(pitch: usize, rows: usize, width: usize) -> Result<usize> {
    if pitch < width || width == 0 || rows == 0 { return Err("Invalid worker frame".into()); }
    (rows - 1).checked_mul(pitch).and_then(|n| n.checked_add(width))
        .filter(|&n| n <= isize::MAX as usize).ok_or_else(|| "Invalid plane size".into())
}

impl<T: Transport> Drop for Client<T> {
    fn drop(&mut self) {
        // Skip Stop on a poisoned transport. Closing its pipe still terminates the worker.
        if !self.failed { let _ = self.transport.exchange(STOP, &[], 1_000); }
    }
}
