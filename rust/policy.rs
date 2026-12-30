// SPDX-License-Identifier: GPL-2.0-or-later
use crate::wire::{Adapter, Settings, LIMIT};
use crate::Result;

pub fn encoding_candidate(software: bool, kind: Option<u32>) -> bool {
    // D3DKMT_ADAPTERTYPE software and display-only indirect aliases.
    !software && match kind {
        None => true,
        Some(bits) => bits & 4 == 0 && (bits & 64 == 0 || bits & 1 != 0),
    }
}

pub fn select(available: &[Adapter], requested: &Adapter) -> Result<usize> {
    // Bind against a fresh enumeration. Never use the requested PCI metadata
    // to open a device, or substitute an adapter sharing its display name.
    let index = available.iter().position(|a| {
        a.index == requested.index && a.luid == requested.luid && a.identity == requested.identity
    }).ok_or("GPU changed; restart OBS")?;
    if available[index].vendor != 0x1002 { return Err("This preview implements AMD AMF only".into()); }
    Ok(index)
}

pub fn validate(s: &Settings) -> Result<usize> {
    if !(64..=8192).contains(&s.width) || s.width % 2 != 0
        || !(64..=8192).contains(&s.height) || s.height % 2 != 0
        || s.fps_num <= 0 || s.fps_den <= 0 || !(1..=200_000).contains(&s.bitrate)
        || !(1..=20).contains(&s.keyint)
    {
        return Err("Invalid dimensions, frame rate, bitrate or keyframe interval".into());
    }
    // The FFmpeg shim uses gop_size as a divisor when requesting keyframes.
    let gop = i64::from(s.keyint) * i64::from(s.fps_num) / i64::from(s.fps_den);
    if !(1..=i64::from(i32::MAX)).contains(&gop) { return Err("Invalid GOP size".into()); }
    if !matches!(s.rc.as_str(), "cbr" | "vbr_peak")
        || !matches!(s.quality.as_str(), "speed" | "balanced" | "quality")
    {
        return Err("Unsupported AMF rate control or quality".into());
    }
    let pixels = s.width as usize * s.height as usize;
    if pixels + pixels / 2 + 8 > LIMIT { return Err("Frame exceeds worker message limit".into()); }
    Ok(pixels)
}

pub fn enhanced_output(name: &str) -> bool {
    // The profile flag can stay enabled when OBS 33 continues with a normal output.
    !matches!(name, "simple_stream" | "adv_stream")
}

pub struct Track {
    pub binding: usize,
    pub rc: &'static str,
    pub quality: &'static str,
    pub keyint: i64,
}

pub fn plan_track(
    adapters: &[(&str, &str)], selected: &str, codec: &str, hdr: bool,
    bitrate: i64, keyint: i64, rc: &str, quality: &str,
) -> Result<Track> {
    if selected.is_empty() { return Err("No enhanced-broadcast encoding GPU selected".into()); }
    let binding = adapters.iter().position(|&pair| pair == (selected, codec))
        .ok_or("Selected GPU is unavailable or does not support every codec in the enhanced plan")?;
    if hdr { return Err("Enhanced plan requires unsupported HDR or 10-bit video".into()); }
    if !(1..=200_000).contains(&bitrate) { return Err("Invalid enhanced-broadcast bitrate".into()); }
    if !(0..=20).contains(&keyint) { return Err("Invalid enhanced-broadcast keyframe interval".into()); }
    let rc = match rc {
        "" | "CBR" | "cbr" => "cbr",
        "VBR" | "vbr_peak" => "vbr_peak",
        _ => return Err("Unsupported enhanced-broadcast rate control".into()),
    };
    let quality = match quality {
        "speed" => "speed",
        "quality" => "quality",
        _ => "balanced",
    };
    Ok(Track { binding, rc, quality, keyint: if keyint == 0 { 2 } else { keyint } })
}

#[derive(Default)]
#[repr(C)]
pub struct Delay {
    pub progress: i64,
    pub initialized: u32,
    pub reserved: u32,
}

impl Delay {
    pub fn exceeded(&mut self, frame: i64, ticks: u32, packet: Option<i64>) -> bool {
        if let Some(pts) = packet {
            self.progress = pts;
        } else if self.initialized == 0 {
            self.progress = frame;
        }
        self.initialized = 1;
        // OBS increments PTS by fps_den * divisor, but there are still
        // timebase_den ticks per second. No input => no media clock advance.
        i128::from(frame) - i128::from(self.progress) > i128::from(ticks) * 5
    }
}
