# OZFAOS — VODKA 0.7.0 performance development and release gate

Base: upstream skuza-oss/vodka, commit ad61e45734ef790fe2de3f16e425eb566e48fc2d. Development branch ozfaos-v070-performance. Main stays upstream-clean until an explicitly approved, validated integration. Existing installs, saves and caches are not modified.

## Scope and status

Implemented means source changes are committed; it does not mean compiled, validated on hardware, or complete. No performance gains claimed before measurement.

| Workstream | Implemented so far | Remaining acceptance requirements |
|---|---|---|
| Shader/pipeline | Runtime-only manifest identity exclusions (#1097); preserve existing valid caches | Audit cache keys and driver/GPU/build compatibility; measure warm/cold PSO hits and misses; eliminate avoidable synchronous PSO compilation; evaluate bounded priority prewarm and async workers; test shader replacement correctness and compatibility |
| CPU | Readback submission ordering fix (#1048), frame cap fix (#1073) | Profile scheduler, translation workers, submit waits and worker contention; compare topology-aware allocation on Zen 5/5c and Zen 2; optimize only measured bottlenecks, preserve Windows scheduler fallback |
| GPU/VRAM/RAM | Earlier VRAM compaction threshold (#1008) | Measure dynamic DXGI budget, eviction, residency, texture streaming and aliasing; evaluate resource lifetime and async compute; verify no visual corruption or OOM |
| DLSS/FG/Reflex | Propagate effective DLSS reset to FG; avoid unnecessary MFG Unlocker on RTX 50 series by default | Validate supported native FG modes, Reflex and frame pacing; investigate motion vectors, ghosting and history resets; test RTX 30 fallback; no invented generated FPS |
| Gameplay | XMA quantization fix (#1020); missed mouse release reconciliation | Test audio dialogue, music and effects; controllers and keyboard/mouse; visual correctness and extended sessions; inspect crashes and fix reproduced defects |
| Benchmark | Opt-in title-frame capture, launcher Console report, exact slow-tail metrics and JSON copy | Verify runtime capture, generated vs base FPS and latency reporting, p95/p99, cache and memory/IO telemetry; repeatable test route and comparison reports |
| Storage | Opt-in single mechanical-drive archive read serialization and bounded sequential read-ahead with per-open generation identity; default SSD path unchanged | Physical-drive detection including unknown/hybrid/USB/RAID cases; compare HDD, SATA SSD, NVMe and split cache paths; evaluate read batching, pressure-aware RAM budget, DirectStorage and decompression concurrency, background I/O, cache integrity; validate actual I/O and frame-time gains |

Excluded by scope: new overlay, smart graphics configuration, updater redesign, save manager, general game manager and launcher quality-of-life features. Existing functionality must not regress.

## Implementation provenance

- bfae33e7587e205169c4735d974ea4c5beb4ee90: exact applicable patches #1020, #1073, #1008, #1097, #1048.
- 7b5542ceae5205b32376a22f6cb2c1f8792b0b8f: restored DLSS and manifest source deltas.
- ec641ae38dc16036c96496fec278ea8cb82289b0: reconstructed selected-adapter MFG handling, title-frame samples, optional HDD serialization and mouse release fix.
- d7e3c6bc41595ed41ad13363d4ee1ce50645792a: benchmark and HDD toggles, Console report, locales and tests.
- eff56c3f79867da99d1bad2c3ec7a0e8800ed3dc: bounded HDD read-ahead and regression tests.

Previous incremental Git bundle is preserved. Its base prerequisite was unavailable locally; reconstructed changes are not an exact restoration of all previous commits.

## Release requirements (all mandatory)

- [ ] Each remaining workstream requirement implemented or explicitly accepted as out of scope by project owner, with rationale.
- [ ] Windows runtime and launcher build, full repository tests, packaging checks and all new Rust/TS regressions pass at release commit.
- [ ] No new warnings/errors that indicate regression; inspect CI and runtime logs.
- [ ] Original 0.7.0 vs candidate A/B on HP OMEN 16 Ryzen AI 7 350, RTX 5060 Laptop 8 GB, 32 GB; AC power, same driver, same scene/settings, 1920x1080, 180 Hz.
- [ ] Second hardware check on Zen 2 / RTX 3060 12 GB when available; unsupported feature handling and fallback.
- [ ] At least three comparable runs per configuration, using dedicated test data/cache copies; cold and warm runs without deleting production cache. FG off first, then FG on if supported. Record baseline and candidate versions and configuration.
- [ ] Base FPS, generated FPS where actually measured, 1% and 0.1% lows, p95/p99 frame time, PSO stalls, CPU waits, GPU budget/residency and storage read/decompression metrics compared; no misleading aggregate of generated and base frames.
- [ ] Real HDD, SATA SSD, NVMe and mixed-drive test matrix; cache reuse/integrity and fallback on errors.
- [ ] No new crashes, graphical defects, input/audio failures or progress loss during extended gameplay, including restart and warm-cache runs.
- [ ] Final evidence report and explicit release approval. No release from partial implementation or unverified build.

Historical 0.6.3 data (24–35 FPS demanding scenes; 126 ms PSO stall; 155.2 ms frame; ~6.8 GB VRAM vs ~7.1 GB budget) motivates the work but is not the baseline for 0.7.0.

## Evidence as of this commit

Two isolated benchmark module tests passed locally and the module typecheck passed. Full Rust/Windows runtime, launcher build, HDD hardware results and gameplay benchmarks have not been verified. GitHub Actions queries returned no runs; the Windows checks workflow exists in source but the workflow endpoint was unavailable. Do not mark the gate passed.
