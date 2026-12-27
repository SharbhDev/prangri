# ADR-0011: Adaptive Fidelity Unification, `SealedSafety`, and Wave 3 `.sn` Parity

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** `2026-12-26`
* **Scope:** `pn-core::morph`, `SrxDisplayList::begin_sealed_safety()`, `pn-render::pacer`, `pn-widgets::FidelityControlWidget`, `pn-web::WebSurfaceHost`, `G17`/`G18`, `wave3/pn_core/src/fidelity.sn`, `wave3/pn_render/src/pacer.sn`, `wave3/pn_shell/src/gates.sn`, and `pn-site` proofs.
* **Extends:** [ADR-0009](./0009-morph.md)

## Context

[ADR-0009](./0009-morph.md) landed `pn-core::morph` with `18` YAML golden vectors, `PacingMode::InteractiveNative`, `UiIntent::SetMorphLevel`, and `SrxMorph*Pod`. That implementation still retained `VecDeque` buffers inside `MorphPolicyEngine`, lacked `SealedSafety` draw-list enforcement, lacked a `22`-theme APCA scrim lookup table, lacked `FidelityControlWidget` and `pn-web` failover clamps, and lacked Wave 3 `.sn` parity.

## Decision

1. **Unify into one canonical allocation-free module (`pn-core::morph`):**
   * Remove `VecDeque` and per-frame sorting from `MorphPolicyEngine` using a `64 B` `32`-bin `TumblingHistogram` (`bin 15` exact on-budget), fixed `[u64; 4]` backoff timestamps, and an inline `10`-entry transition ring.
   * Expand the pure-visual ladder to six tiers (`F0 Plain`, `F1 Solid`, `F2 Flat`, `F3 Balanced`, `F4 Layered`, `F5 Optical`) with `DisplayColorSpace`, `SurfaceFidelityBounds`, `TierCapabilities`, `ClampReason::PeerCapabilityLackOptical`, and `OffscreenTargetBudget::on_dormant_0hz()`.
   * Keep legacy `v0.0.1` slug aliases (`terminal -> plain`, `embedded -> solid`, `full -> layered`) in `FidelityProfile::parse`. Reject invalid names.
   * Emit `20` canonical YAML golden vectors (`morph_conformance.rs`), `UiIntent::SetMorphLevel`, `PacingMode::InteractiveNative`, and `SrxMorph*Pod`.
   * Add `FidelityPolicyKernel` and `THEME_SCRIM_MIN_BPS: [u16; 22]` verified by `30` curated vectors (`.srx/morph-vectors-v1.txt`) and the `44`-state APCA-W3 oracle test.
   * Enforce live `FidelityClampMask::VRAM_PRESSURE` (`5843a65`): elevated pressure (`<= 1 GiB` free or `>= 80%` used) caps `<= F3`, and critical pressure (`<= 512 MiB` free or `>= 90%` used) caps `<= F1` immediately.

2. **Enforce `SealedSafety` and unified surface clamps:**
   * Add `SrxDisplayList::begin_sealed_safety()` rejecting `blur_px > 0` and foreground `alpha < 255`.
   * Remove blurred `ShadowRect` from `SafetyCapsuleCard` and seal `OverlayLayer::SafetyModal` in `PrangriWorkbench`.
   * Add `A11yRole::Slider`, `FidelityControlWidget`, nanosecond `FramePacer` helpers, `software_fallback_clamp_mask()` (`<= F1` opaque), and `WebSurfaceHost` `F2..=F3` / `F0..=F1` clamps.

3. **Add `G17`/`G18`, Wave 3 `.sn` parity, and `pn-site` proofs:**
   * Add `G17-adaptive-fidelity` and `G18-optical-safety` (`20` -> `22` live gates), `srx-gui morph-probe --json`, and `cargo xtask morph check`.
   * Add `wave3/pn_core/src/fidelity.sn`, `pacer_deadline_core` and additive `16 B` native VRR pacer structs in `wave3/pn_render/src/pacer.sn`, and `TOTAL_PRANGRI_GATES = 22` in `wave3/pn_shell/src/gates.sn` under `SRX_ABI_VERSION = 1u`.
   * Default `prangri.dev` and all surfaces to `Auto`. Use a unified `#morph-popover` (`FX` `F0`–`F5` and `Spacing` density, `6ea6461f8`) with `>= 44 px` mobile header controls and zero standalone `.density-trigger`. Use a tiny SRI-pinned `assets/prefs.js` helper (`<= 1,024 B` gzip) for `localStorage` persistence across pages. Keep finite `280 ms` settle passes and deterministic `F2`–`F4` PNG proofs (`8` -> `11` specimens).

## Consequences

* `pn-core::morph` stays zero-dependency, `#![forbid(unsafe_code)]`, and free of heap-backed ring buffers.
* All `20` YAML vectors, `30` kernel vectors, `22/22` live gates, `20` C11 headers (`SRX_ABI_VERSION = 1u`), and `356/356` Wave 3 `@no_trap` functions (`575` obligations) verify in CI.
* Track A `../sharbh` keeps zero Cargo dependency on `./prangri/` until Track B retirement.
