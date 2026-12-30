# Changelog

## Unreleased

## 0.3.3-preview.1

- Investigate Enhanced Broadcasting startup with per-track initialization, first frame and first packet logs. The reported Twitch wait is still unconfirmed.
- Leave OBS 33's ordinary Simple and Advanced outputs untouched when multitrack preparation falls back to normal streaming.
- Preserve OBS initialization errors, including audio failures, and identify video tracks that fail to initialize.
- Check pending worker pipe connections and share one I/O deadline across each request.
- Measure the five-second encoding delay in OBS timestamp ticks, including fractional frame rates, divided tracks and missing packets.

## 0.3.2

- Add Taiwan Mandarin (zh-TW) as a separately authored fifth locale, full README, localized artwork and UI captures.
- Add the Traditional Chinese installer resource with upstream authorship, an explicitly named Taiwan language option and five-language installation checks.
- Include the new locale in builds, validate installer placeholders and document terminology/review rules for future maintainers.

- Explain the original dual-AMD encoder-selection problem, the 9700X/RX 9060 XT use case and before/after GPU choices near the top of all four homepages, with a reference to OBS 33's native AMF adapter selection.

- Clarify platform-specific Enhanced Broadcasting / Multitrack Video integration on all four homepages and in the guide; distinguish YouTube's ordinary ingest/server transcoding and upstream integration from plugin end-to-end validation.

## 0.3.1

- Replace shared screenshots with 16 native captures matching all four README languages.
- Document screenshot provenance and preserve the actual installation's daily-use configuration.
- Publish a regular release and explicitly mark regular versions as Latest only after every asset uploads; keep prereleases separate.
- Keep the encoder implementation and Enhanced Broadcasting experimental validation scope unchanged from 0.3.0-preview.

## 0.3.0-preview

- Add per-profile Enhanced Broadcasting GPU selection through the Tools menu.
- Bind every prepared video track before initialization; preserve rendition settings, synchronization and the shared enhanced-stream dump while keeping independent recording unchanged.
- Block missing/unsupported GPUs and initialization failures without alternate-GPU fallback.
- Add real-OBS routing regressions and a simultaneous three-track iGPU hardware harness.
- Validate the frontend API dependency during installation and fix Windows source-header extraction.

- Credit implementation references, dependencies, reused installer translation and README design guidance on all four homepages; document exact sources and future attribution rules.

- Add real OBS GPU/codec selection, iGPU settings and installer-discovery screenshots with four-language captions.

- Redesign the four-language README with original GPU-role artwork, direct installer links and clearly scoped validation results.

- Add file-by-file guides for native source, installer, scripts, tests, locale resources, CI and third-party notices.
- Add repository maps to the English, Chinese, Japanese and Korean getting-started guides.
- Add module navigation and contribution/handover entry points.
- Earlier documentation-only commits left the 0.2.0 release assets unchanged.

## 0.2.0-preview

- Four plugin and installer languages, English-first homepage and translated getting-started docs.
- EXE installer: common-path discovery, cancellable fixed-disk scan, manual target, version/occupancy checks and scoped uninstall.
- Public complete-source packaging and fork-capable build/release workflow.
- Four-language install/uninstall, invalid target and occupied file regression checks.

## 0.1.1-preview

- Filter display-only indirect adapters using D3DKMT device flags, fixing duplicate RX 9060 XT entries caused by a virtual display alias.
- Preserve separate physical cards even when their model names match.
- Add regression tests for adapter filtering and unavailable kernel queries.

## 0.1.0-preview

- Native OBS encoder types named by GPU and codec.
- AMD AMF H.264, HEVC and AV1 capability probing.
- Explicit independent encoding GPU selection.
- Local worker isolation, bounded IPC and owned worker cleanup.
- CBR / VBR, bitrate, keyframe interval and quality controls.
- English / Simplified Chinese properties.
- Fixed-version portable build, protocol tests and hardware smoke harnesses.
