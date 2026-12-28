# ADR-0011: Adaptive Fidelity Unification, `SealedSafety`, and Wave 3 `.sn` Parity

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** `2026-12-26`
* **Scope:** `pn-core::morph`, `SrxDisplayList::begin_sealed_safety()`, `pn-render::pacer`, `pn-widgets::FidelityControlWidget`, `pn-web::WebSurfaceHost`, `pn-ffi::os_fidelity`, `srx-gui-shadow morph-probe`, `pn-wave3-soak`, `G17`/`G18`, `wave3/pn_core/src/fidelity.sn`, `wave3/pn_render/src/pacer.sn`, `wave3/pn_shell/src/gates.sn`, and `pn-site` proofs.
* **Extends:** [ADR-0009](./0009-morph.md)

## Context

[ADR-0009](./0009-morph.md) landed `pn-core::morph` with `18` YAML golden vectors, `PacingMode::InteractiveNative`, `UiIntent::SetMorphLevel`, and `SrxMorph*Pod`. That implementation still retained `VecDeque` buffers inside `MorphPolicyEngine`, lacked `SealedSafety` draw-list enforcement, lacked a `22`-theme APCA scrim lookup table, lacked `FidelityControlWidget` and `pn-web` failover clamps, and lacked Wave 3 `.sn` parity.

## Decision

1. **Unify into one canonical allocation-free module (`pn-core::morph`):**
   * Remove `VecDeque` and per-frame sorting from `MorphPolicyEngine` using a `64 B` `32`-bin `TumblingHistogram` (`bin 15` exact on-budget), fixed `[u64; 4]` backoff timestamps, and an inline `10`-entry transition ring.
   * Expand the pure-visual ladder to six tiers (`F0 Plain`, `F1 Solid`, `F2 Flat`, `F3 Balanced`, `F4 Layered`, `F5 Optical`) with `DisplayColorSpace`, `SurfaceFidelityBounds`, `TierCapabilities`, `ClampReason::PeerCapabilityLackOptical`, and `OffscreenTargetBudget::on_dormant_0hz()`.
   * Keep legacy `v0.0.1` slug aliases (`terminal -> plain`, `embedded -> solid`, `full -> layered`) in `FidelityProfile::parse`. Reject invalid names.
   * Emit `20` canonical YAML golden vectors (`morph_conformance.rs`), `UiIntent::SetMorphLevel`, `PacingMode::InteractiveNative`, and `SrxMorph*Pod`.
   * Add `FidelityPolicyKernel` and `THEME_SCRIM_MIN_BPS: [u16; 24]` verified by `30` curated vectors (`.srx/morph-vectors-v1.txt`) and the `48`-state APCA-W3 oracle test.
   * Enforce live `FidelityClampMask::VRAM_PRESSURE` (`5843a65`, `99bbdbf`): elevated pressure (`< 1 GiB` free or `>= 80%` used) caps `<= F3`. Critical pressure (`< 512 MiB` free or `>= 90%` used) caps `<= F2` opaque immediately.

2. **Enforce `SealedSafety` and unified surface clamps:**
   * Add `SrxDisplayList::begin_sealed_safety()` rejecting `blur_px > 0` and foreground `alpha < 255`.
   * Remove blurred `ShadowRect` from `SafetyCapsuleCard` and seal `OverlayLayer::SafetyModal` in `PrangriWorkbench`.
   * Add `A11yRole::Slider`, `FidelityControlWidget`, nanosecond `FramePacer` helpers, `software_fallback_clamp_mask()` (`<= F1` opaque), and `WebSurfaceHost` `F2..=F3` / `F0..=F1` clamps.

3. **Add `G17`/`G18`, Wave 3 `.sn` parity, and `pn-site` proofs:**
   * Add `G17-adaptive-fidelity` and `G18-optical-safety` (`20` -> `22` live gates), `srx-gui morph-probe --json`, and `cargo xtask morph check`.
   * Add `wave3/pn_core/src/fidelity.sn`, `pacer_deadline_core` and additive `16 B` native VRR pacer structs in `wave3/pn_render/src/pacer.sn`, and `TOTAL_PRANGRI_GATES = 22` in `wave3/pn_shell/src/gates.sn` under `SRX_ABI_VERSION = 1u`.
   * Default `prangri.dev` and all surfaces to `Auto`. Use a unified `#morph-popover` (`FX` `F0`–`F5` and `Spacing` density, `6ea6461f8`) with `>= 44 px` mobile header controls and zero standalone `.density-trigger`. Use a tiny SRI-pinned `assets/prefs.js` helper (`<= 1,024 B` gzip) for `localStorage` persistence across pages. Keep finite `280 ms` settle passes and deterministic `F2`–`F4` PNG proofs (`8` -> `11` specimens).

4. **Add Wave 4 zero-dependency live OS probes, shadow CLI, and soak parity:**
   * Add `crates/pn-ffi/src/os_fidelity.rs` (`f2a292a`), re-exported from `pn_ffi::os_leaf`, with zero runtime dependencies and zero `unsafe` code. Unprobed sensors fail closed to `OsProbeHealth::Unsupported`.
   * Read Linux sysfs/procfs with symlink refusal and a `16 KiB` cap, including DRM `mem_info_vram_total` and `mem_info_vram_used`. Run macOS `pmset`, `defaults`, `sysctl`, and `ioreg` (`IOAccelerator`) probes with a `150 ms` timeout and concurrent bounded stdout draining (`99bbdbf`). Emit `SrxFidelitySnapshotPod`, `SrxVramHeadroomPod`, and escaped JSON.
   * Add additive `VramHeadroomPod` (`24 B`), `CLAMP_VRAM_PRESSURE = 16384`, `fidelity_classify_vram_pressure`, and `fidelity_apply_vram_to_state` in `wave3/pn_core/src/fidelity.sn` under `SRX_ABI_VERSION = 1u` (`99bbdbf`). Wire both Rust and Wave 3 overlays into `srx-gui-shadow morph-probe` and `pn-wave3-soak`.
   * Add `srx-gui-shadow morph-probe [--theme N] [--backdrop N] [--json]` (`d125ef3`) across `rust`, `shulni`, and `dual` backends. Verify parity in `gui_shadow_cutover.rs` and `.github/workflows/ci.yml`.
   * Sync the `24`-theme `Manikya`/`loha`/`Mandrh` scrim LUT across `wave3/pn_core/src/fidelity.sn` and `pn_core_harness.c` (`856ffe9`, `a5039e8`).
   * Add OS fidelity dual-run soak iterations to `pn-wave3-soak` (`3cb8fc8`). Capture `probe_live_os_fidelity(0, 0)` once before the timed loop. Test `24`-theme scrims, synthetic profiles, and live snapshots every iteration.

## Consequences

* `pn-core::morph` stays zero-dependency, `#![forbid(unsafe_code)]`, and free of heap-backed ring buffers.
* All `20` YAML vectors, `30` kernel vectors, `G17`/`G18` gates, `20` C11 headers (`SRX_ABI_VERSION = 1u`), and `356/356` Wave 3 `@no_trap` functions (`575` obligations) verify in CI.
* Wave 4 soak check meets `Target: <= 8,333 us` (`120 Hz`): `Measured (macOS aarch64, SRX_SN_BIN=/opt/homebrew/bin/srx-sn cargo run --manifest-path crates/pn-ffi/Cargo.toml --features link-wave3 --bin pn-wave3-soak -- --iters 500)`: `p99_us = 38`, `mismatches = 0`.
* Track A `../sharbh` keeps zero Cargo dependency on `./prangri/` until Track B retirement.
