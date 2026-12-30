<p align="right">
  <strong>English</strong> · <a href="docs/README.zh-CN.md">简体中文</a> · <a href="docs/README.zh-TW.md">繁體中文</a> · <a href="docs/README.ja-JP.md">日本語</a> · <a href="docs/README.ko-KR.md">한국어</a>
</p>

<p align="center">
  <img src="assets/readme/diagrams/bridge-en.svg" width="100%" alt="GPU Encoder Bridge for OBS: keep the game and OBS rendering on your gaming GPU, and choose an AMD GPU for encoding.">
</p>

**[Download the Windows installer →](https://github.com/1728643928/obs-gpu-encoder/releases/download/v0.3.2/GPU-Encoder-Bridge-0.3.2-windows-x64-setup.exe)** · [All downloads](https://github.com/1728643928/obs-gpu-encoder/releases) · [Documentation](docs/README.md) · [Report a bug](https://github.com/1728643928/obs-gpu-encoder/issues)

**0.3.2** · Windows x64 · OBS Studio 33.x · AMD AMF · GPL-2.0-or-later

**Choose an AMD GPU by name. Keep your game and OBS rendering on the original GPU.**

GPU Encoder Bridge adds a separate encoder entry for each GPU and format that passes its probe. You can encode on integrated graphics or a second AMD card without moving display cables or changing Windows GPU preferences. OBS still handles audio, streaming and the network connection.

## <img src="assets/readme/diagrams/channel-01.svg" width="38" alt="01"> Inside OBS

Open **Settings → Output → Advanced → Streaming → Video Encoder** and choose an entry ending in **AMF Bridge**.

<p align="center">
  <img src="assets/readme/screenshots/en/obs-gpu-selection.jpg" width="100%" alt="Real OBS encoder list: RX 9060 XT with AV1, H.264 and HEVC; Radeon integrated graphics with H.264 and HEVC; the iGPU H.264 entry is selected.">
</p>

This real 0.3.0-preview capture shows two GPUs and their available formats. **AMD HW** entries are OBS's built-in encoders; this plugin adds the GPU-named **AMF Bridge** entries. A streaming service may hide formats it does not accept.

<details>
<summary>See the selected iGPU and its encoder controls</summary>

<p align="center">
  <img src="assets/readme/screenshots/en/obs-encoder-settings.jpg" width="100%" alt="OBS Advanced Output settings with Radeon integrated graphics selected for H.264, CBR at 6000 Kbps, 2-second keyframes and the Balanced preset.">
</p>

The Ryzen 7 9700X iGPU is selected. The settings shown are examples. Use the language links above for screenshots in other languages.

</details>

## <img src="assets/readme/diagrams/channel-02.svg" width="38" alt="02"> Install and stream

<p align="center">
  <img src="assets/readme/diagrams/install-en.svg" width="100%" alt="Close OBS, choose its folder, select the GPU and start streaming.">
</p>

1. **Close OBS** and download the installer above.
2. Choose a language and your **OBS root folder**. The wizard detects common installations, offers an optional cancellable scan of all local fixed drives, and checks OBS 33.x x64 and its required DLLs.
3. Start OBS → **Settings → Output → Advanced → Streaming**. Choose the **AMF Bridge** encoder carrying your intended GPU name.
4. Set up your platform and audio in OBS, then use **Start Streaming** as usual.

A typical entry is **AMD Radeon(TM) Graphics — H.264 [GPU 1 / AMF Bridge]**. GPU numbers reflect the current DXGI order; recheck the selection after hardware changes.

For an initial configuration, the plugin provides H.264, CBR, 2-second keyframes and Balanced. Set bitrate to your platform's requirements. For Twitch Enhanced Broadcasting, also configure the plugin's [enhanced-broadcast GPU setting](docs/enhanced-broadcasting.md).

<details>
<summary>See the installer find OBS</summary>

<p align="center">
  <img src="assets/readme/screenshots/en/installer-obs-discovery.jpg" width="598" alt="GPU Encoder Bridge installer detects an OBS folder and offers an optional Scan all local fixed drives button.">
</p>

The wizard finds an existing OBS installation, offers an optional full scan and lets you continue to validate the OBS root. This screenshot shows the discovery step, before installation.

</details>

<details>
<summary>Where the installer puts files, and what the disk scan does</summary>

Select the OBS root folder in the installer. It places these files under that folder.

| Under your OBS root | File |
| --- | --- |
| `obs-plugins/64bit/` | `obs-gpu-encoder.dll` and `obs-gpu-encoder-worker.exe` |
| `data/obs-plugins/obs-gpu-encoder/` | Five-language resources, notices and the uninstaller. |

The scan enumerates directories on local fixed drives. It does not read personal document contents or upload files. Inaccessible folders and reparse points are skipped. Network/removable drives and volumes reachable only through links require manual browsing. Large drives can take time; the scan can be stopped.

The default installer requests administrator access for protected installations. A writable portable installation can use **/CURRENTUSER**. The EXE is currently unsigned. [Installer details](docs/installer.md)

</details>

<details>
<summary>Manual ZIP installation and uninstall</summary>

Merge the ZIP's **obs-plugins** and **data** directories into the OBS root. Keep the plugin DLL and worker EXE together; do not replace OBS's own DLLs.

To uninstall, close OBS and use GPU Encoder Bridge in Windows Installed Apps, or run **data/obs-plugins/obs-gpu-encoder/uninstall/unins000.exe** under that OBS root. The installer removes its recorded plugin files and retains OBS, profiles and other plugins. For a manual install, select another encoder before removing this plugin's DLL, worker and data directory.

</details>

## <img src="assets/readme/diagrams/channel-03.svg" width="38" alt="03"> What you can choose

<p align="center">
  <img src="assets/readme/diagrams/controls-en.svg" width="100%" alt="Example settings · H.264 / CBR / 6000 Kbps / 2 s">
</p>

- **GPU + codec, together.** Entries identify the actual adapter and H.264, HEVC or AV1. Only combinations that pass a real probe are offered; your streaming service may further limit codecs.
- **Encoder controls.** Set CBR or VBR, bitrate, keyframe interval and a Speed, Balanced or Quality preset in OBS.
- **Explicit device selection.** The list filters display-only virtual aliases and keeps identical physical cards separate. An error never silently switches to another GPU or software encoding.
- **Five language options.** English, 简体中文, 繁體中文, 日本語 and 한국어 in the plugin, EXE installer and getting-started guides.

## <img src="assets/readme/diagrams/channel-04.svg" width="38" alt="04"> Enhanced Broadcasting

<p align="center">
  <a href="docs/validation.md#030-enhanced-broadcasting-gpu-binding"><img src="assets/readme/diagrams/tracks-en.svg" width="100%" alt="Local H.264 test on the 9700X iGPU · 1080p60 / 720p30 / 360p20 · 6000 / 2500 / 160 Kbps"></a>
</p>

Twitch calls OBS’s **Multitrack Video** mode **Enhanced Broadcasting**. OBS 33 also configures this mode for Amazon IVS, Whowatch, PandaTV and Dolby OptiView Real-time. Availability depends on your account and service. **YouTube does not use this mode.** For YouTube, choose a GPU-named AMF Bridge encoder in the usual Output settings. Codec support varies by device and service. End-to-end reception by these platforms remains unverified. [Platform details](docs/enhanced-broadcasting.md#platform-scope)

**Experimental GPU binding.** Keep Enhanced Broadcasting enabled and choose its encoding GPU separately. In **Tools → GPU Encoder Bridge: Enhanced Broadcasting**, enable GPU binding, select your iGPU and save. This profile-specific setting replaces every live video track after OBS negotiates the plan, even when its usual encoder dropdown is locked.

Independent recording choices stay unchanged. OBS's own enhanced-stream dump follows the live encoders. Missing GPUs and incompatible plans block startup instead of falling back to another GPU. [Setup, behavior and limits →](docs/enhanced-broadcasting.md)

<p align="center">
  <img src="assets/readme/screenshots/en/enhanced-gpu-settings.jpg" width="632" alt="Actual 0.3.0 Tools dialog with forced Enhanced Broadcasting encoding enabled and AMD Radeon integrated graphics GPU 1 selected. English interface shown.">
</p>

## <img src="assets/readme/diagrams/channel-05.svg" width="38" alt="05"> Verified on a real two-GPU setup

<p align="center">
  <img src="assets/readme/diagrams/test-en.svg" width="100%" alt="300 input frames, 300 packets, 3 keyframes.">
</p>

**Rendering: Radeon RX 9060 XT · Encoding: Ryzen 7 9700X integrated graphics, H.264**

| Check | Observed result |
| --- | --- |
| 0.2.0 worker encoding test | 300 input frames → 300 packets, with 3 keyframes at 1080p60. |
| Earlier OBS local RTMP test | About 47 seconds of video and audio received and decoded; OBS kept rendering on the RX 9060 XT. |
| 0.2.0 four-language installer checks | Install/uninstall passed in all four language modes; invalid and occupied destinations were rejected. |

The tests did not measure game performance. HEVC and AV1 have only been probed for availability. Public-platform reception remains unverified. [Read the full validation record →](docs/validation.md)

## <img src="assets/readme/diagrams/channel-06.svg" width="38" alt="06"> Why this plugin exists

<p align="center">
  <img src="assets/readme/diagrams/choice.svg" width="100%" alt="One AMD HW H.264 option becomes a choice of two named AMD GPUs.">
</p>

**Why did OBS show one AMD H.264 option for two GPUs?** This project began with a PC containing a **Ryzen 7 9700X iGPU and a Radeon RX 9060 XT**. In that setup, OBS offered entries such as **AMD HW H.264 (AVC)** and **AMD HW H.265 (HEVC)**, rather than a separate entry for each physical AMD GPU. OBS 33's [built-in texture AMF path](https://github.com/obsproject/obs-studio/blob/33.0.0/plugins/obs-ffmpeg/texture-amf.cpp#L356-L373) uses the OBS rendering adapter.

The goal was to encode on the 9700X iGPU without connecting a display to it. The RX 9060 XT would keep handling the game, display and OBS rendering.

| Encoder selection in the original setup | Example labels (shortened) |
| --- | --- |
| Stock OBS | **AMD HW H.264 (AVC)** — one codec entry without separate GPU model names. |
| GPU Encoder Bridge | Separate **RX 9060 XT — H.264** and **Radeon(TM) Graphics — H.264** entries, each bound to the named device. |

## <img src="assets/readme/diagrams/channel-07.svg" width="38" alt="07"> Compatibility and tradeoffs

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="assets/readme/diagrams/frames.svg">
    <img src="assets/readme/diagrams/frames.gif" width="100%" alt="NV12 frames move through system memory to the worker. Encoded packets return to OBS.">
  </picture>
  <br><a href="assets/readme/diagrams/frames.svg">Static diagram</a>
</p>

| Area | Current preview |
| --- | --- |
| Platform | Windows x64; OBS 33 / avcodec 62 / avutil 60 ABI. |
| Encoding | AMD AMF; H.264, HEVC and AV1 where a device probe succeeds. |
| Video | SDR / NV12 / 8-bit. HDR and 10-bit are rejected. |
| Other vendors | Intel QSV and NVIDIA NVENC are not implemented. |
| Frame transfer | System memory → local worker → chosen AMD GPU. Cross-GPU zero-copy is not implemented. |

The worker isolates AMF initialization and binds the chosen GPU. Transferring frames through system memory costs resources, so game performance can vary. Other GPUs, other OBS ABI versions and public streaming services need further validation. [Architecture](docs/architecture.md) · [Testing](docs/testing.md)

<a name="acknowledgements-and-sources"></a>

## <img src="assets/readme/diagrams/channel-08.svg" width="38" alt="08"> Acknowledgements and sources

<p align="center">
  <img src="assets/readme/diagrams/stack.svg" width="100%" alt="OBS Studio · FFmpeg · AMD AMF">
</p>

<details>
<summary>Libraries, tools and translation credits</summary>

| Project | What it contributes here |
| --- | --- |
| [OBS Studio](https://github.com/obsproject/obs-studio/tree/33.0.0) | Encoder API and headers; its AMF implementation was an implementation reference. OBS supplies rendering, audio and stream publishing. |
| [FFmpeg](https://github.com/FFmpeg/FFmpeg/tree/n8.0) | The actual AMF codec implementations and D3D11 hardware-context APIs, used through OBS-provided libavcodec/libavutil DLLs. |
| [AMD AMF](https://github.com/GPUOpen-LibrariesAndSDKs/AMF) | Driver-provided hardware encoding runtime; AMD's FFmpeg/AMF guide informed device selection and validation. |
| [Inno Setup](https://github.com/jrsoftware/issrc/tree/is-6_7_3) | EXE installer engine and standard UI translations. The Simplified Chinese file is reused unchanged from upstream and credits [Zhenghan Yang / Kira](https://github.com/kira-96/Inno-Setup-Chinese-Simplified-Translation). Traditional Chinese is based on upstream messages by **Enfeng Tsao**, retaining the earlier **Samuel Lee** credit; only its language selector name is adjusted. |
| [Zig](https://github.com/ziglang/zig/tree/0.14.1) and its bundled LLVM/MinGW toolchain | Compiler, linker, Windows headers and linked C/C++ runtime components. |
| [oil-oil/beautify-github-readme](https://github.com/oil-oil/beautify-github-readme) | README structure and visual-design guidance. The GPU-role SVGs and their generator were created for this repository. |

[Detailed references, reused files and license notices →](THIRD-PARTY.md)


</details>

## <img src="assets/readme/diagrams/channel-09.svg" width="38" alt="09"> Open source, ready to continue

<p align="center">
  <img src="assets/readme/diagrams/source.svg" width="100%" alt="GPU Encoder Bridge · GPL-2.0-or-later">
</p>

Project-authored plugin, worker, installer logic, translations, tests and release workflow are available under **GPL-2.0-or-later**. Reused components and files retain their upstream licenses and notices. There is no closed paid component, CLA, telemetry or online activation.

Fork, create branches, modify and redistribute under the license. Forks can publish their own Releases using their own GitHub Actions token, without the original maintainer's secrets or machine. Upstream release access is granted by the repository owner.

[Contribute](CONTRIBUTING.md) · [Maintainer handover](GOVERNANCE.md) · [Release your fork](docs/releasing.md) · [License](LICENSE) · [Third-party notices](THIRD-PARTY.md)

<details>
<summary>Build from source</summary>

This branch requires Windows x64, Node.js 22+, Git, a host linker, Rust 1.74+ with Cargo and the `x86_64-pc-windows-gnu` standard library. See the [Rust core and offline build instructions](rust/README.md).

~~~powershell
node scripts/check-locales.mjs
node scripts/build.mjs --download-obs --tests
node scripts/build-installer.mjs
node scripts/package.mjs
~~~

For an existing OBS installation, replace **--download-obs** with **--obs-root "C:\Program Files\obs-studio"**. Public toolchain/source downloads are pinned and SHA-256 verified. Outputs go to **dist/** and **release/**. Building does not install the plugin or change OBS profiles.

</details>

### Repository map

| Directory | Start here |
| --- | --- |
| [src/](src/README.md) | Native OBS integration, AMD backend, GPU filtering and worker communication. |
| [installer/](installer/README.md) | EXE wizard, OBS discovery, target validation and five-language messages. |
| [scripts/](scripts/README.md) | Build, locale checks, installer tests, packaging and Releases. |
| [tests/](tests/README.md) | CPU regressions, GPU harnesses and file-lock fixtures. |
| [data/](data/README.md) | Five OBS locale resources and translation rules. |
| [docs/](docs/README.md) | Setup, architecture, testing, validation and release handover. |
| [.github/](.github/AUTOMATION.md) | CI jobs, release permissions and bug-report intake. |
| [assets/readme/](assets/readme/README.md) | Localized diagrams, screenshots and the original cover generator. |
| [third-party/](third-party/README.md) | Upstream runtime, toolchain and installer license texts. |

[CHANGELOG.md](CHANGELOG.md) records changes; [version.json](version.json) drives build/release versions. [.gitattributes](.gitattributes) defines line endings and [.gitignore](.gitignore) excludes generated files. Contribution, governance, license and dependency details are linked above.
