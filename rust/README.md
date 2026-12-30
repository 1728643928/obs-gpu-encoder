# GPU Encoder Bridge core

The 0.3.3 Rust worktree starts at `b968dac` (v0.3.3-preview.1). Its local version is
`0.3.3-rust.1`. The [Cargo package](../Cargo.toml) uses the Rust standard library
without registry dependencies. Both Windows x64 programs link the resulting static
library. They retain their OBS paths, filenames, profile keys, encoder IDs and GBE1
messages. Always deploy a matched DLL and worker.

## Ownership

| Layer | Responsibilities |
| --- | --- |
| [client.rs](client.rs) | Probe, initialize, pack NV12 rows, submit PTS, drain, copy headers, queue packets and stop. A failed exchange poisons the session so shutdown skips another request. |
| [wire.rs](wire.rs) | Little-endian fields, signed timestamps, UTF-8 and length checks. Limits are 128 MiB per message, 64 KiB per string, 16 devices and 240 packets. |
| [worker.rs](worker.rs) | Read binary requests from inherited stdin, perform a single probe or run one encoding session, return binary replies through stdout. Never log on stdout. |
| [policy.rs](policy.rs) | Filter adapters, check identity/index/LUID against a fresh enumeration, validate settings, map an enhanced track and check delay using the OBS media clock. |
| [ffi.rs](ffi.rs) and [bridge.h](../src/bridge.h) | Private synchronous C ABI for both binaries. Rust owns clients and error strings. Native contexts own handles, OBS references, devices and FFmpeg objects. |

The [OBS adapter](../src/plugin.cpp) keeps module exports, ABI-sized callback
tables and translation lookups compiled against OBS 33 headers. Native frontend
code owns the Win32 dialog, events, synchronized encoder groups, error guard and
independent recording isolation. Rust resolves each enhanced track to a verified
binding before the native code attaches replacements. OBS 33 may initialize audio
too. Copy its original error before installing the guard.

The [native transport](../src/worker-client.cpp) owns overlapped Win32 I/O, handle
inheritance, cancellation, the child and the job. Connect has a 5 s wait. Each
probe, init, frame/flush or stop request shares one deadline across all transfers
(20, 15, 8 or 1 s respectively). These are per request and per worker. Multiple
tracks, cancellation and process cleanup can add time. The five-second packet
delay check advances only with incoming frames.

The [backend](../src/backend.cpp) uses the existing C++ DXGI/D3DKMT, COM/D3D11 and
FFmpeg n8.0 interfaces. It binds an explicit AMD device for AMF H.264, HEVC or AV1
where probing succeeds. Input remains CPU NV12, 8-bit SDR. This avoids duplicating
version-sensitive native layouts and COM release rules in Rust.

### ABI rules

- Only `ffi.rs` can use unsafe Rust. Keep the C and Rust declarations and x64 size tests together.
- Native callbacks handle exceptions locally. Rust uses unwinding with panic containment at fallible exports. Invalid foreign pointers, out-of-memory aborts and driver faults are outside this mechanism.
- Calls on a client are serialized. Borrowed input rows include exactly the visible pixels. Callback views are consumed before the next call on the same context.
- The native transport must outlive `gb_client_close`. Release each returned error with `gb_error_free`. A plan returns static text. The header lives until close. Packet bytes live until the next receive or close and are copied into the OBS instance.
- Both binaries must agree on codec order, magic and field order. The [old C++ codec](../tests/protocol.hpp) is only a test reference.

## Offline builds and checks

Use an existing Rust 1.74+ compiler, Cargo and host linker for the Rust tests.
The Windows build uses `rustc` directly for the GNU target static library and reads
its native link flags. The Linux driver uses the host target. No toolchain setup
or target installation is part of these scripts.

```sh
cargo test --lib --offline --locked
node scripts/check-locales.mjs
# Linux x64, Node 22+, g++ with UBSan
node scripts/test-core.mjs
# Smaller C++ fixture subset when Rust is unavailable
node scripts/test-core.mjs --native-only
```

Windows x64 additionally needs preexisting Rust target libraries for
`x86_64-pc-windows-gnu`, Zig 0.14.1, the pinned OBS 33.0.0 and FFmpeg n8.0 source
inputs in the dependency cache and the matching OBS runtime. The build accepts
`GBE_RUST_NATIVE_DIR` for an existing directory of GNU runtime archives outside
the Rust target library paths. Use the following in the repository root, with
local paths adjusted to the existing cache and runtime.

```powershell
node scripts/build.mjs --offline --tests --deps-dir C:\cache\gbe --obs-root C:\obs-studio
```

`--offline` rejects missing or mismatched download archives when extraction is
needed. The original build can fetch missing inputs if that flag is omitted.
The workflow assumes the target is already available. Verify GNU linker inputs,
the resulting PE imports and both processes on Windows before any distribution.
Record the Rust toolchain version and applicable runtime notices.

## Acceptance before release

1. Run the Rust tests, the C++ client interoperability test, byte fixtures and original native tests. The native-only subset cannot check Rust.
2. Use [the hardware harnesses](../docs/testing.md) with the same OBS version, profile, driver and GPU as the baseline. Check old saved selections, probe failures, 300-frame output, decoding, audio sync, flush, restart and process cleanup.
3. Check three-track 60/30/20 fps, 160 kbps, fractional rates, GPU rejection, audio and video errors, stream dump sharing and independent recording. Test normal output after enhanced negotiation falls back.
4. For an authorized Twitch test, compare the baseline and this branch with the **same** GPU first. Separately vary forced selection and GPU. Record elapsed time, OBS log entries for init, first frame and packet, received tracks and GPU engine activity. Compare CPU, memory, dropped frames and shutdown time. Keep credentials and private logs local.
5. Roll back by restoring the previous matched pair in the isolated test environment. Keep the published builds intact.
