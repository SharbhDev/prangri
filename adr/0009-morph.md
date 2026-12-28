# ADR-0009: Adaptive Fidelity and Morph Policy Integration

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** `2026-12-26`
* **Scope:** `pn-core::morph`, `pn-render::FramePacer` display-native VRR pacing (clamped per the PR #265 amendment), `pn-seam` `UiIntent::SetMorphLevel`, `pn-shell::PrangriWorkbench`, and `pn-ffi` `#[repr(C)]` ABI pods.

## Context

Sharbh Track A defines the canonical `F0`-`F4` adaptive fidelity contract in `srx-kit::morph` (`Tantrh/sharbh` ADR-0021). Stage 2 requires `Tantrh/prangri` to host the same domain-free policy engine with zero external crate dependencies and bit-exact integer parity across all 18 canonical YAML golden vectors.

Existing `pn-render::FramePacer` capped interactive pacing at `120 Hz` (`8,333 us`). High-refresh displays operate from `144 Hz` through `540+ Hz`.

## Decision

1. **Port `pn-core::morph` with zero dependencies:**
   * Keep `#![forbid(unsafe_code)]`, integer basis-point math (`u16`), and zero ADE-domain imports inside `crates/pn-core/src/morph.rs`.
   * Match all 18 canonical YAML vectors in `crates/pn-core/tests/fixtures/morph_golden_vectors.yaml` through `morph_conformance.rs`.
   * Include Phase-B `DualKawaseModalBlurQuarterRes` (`APCA Lc >= 75` guard), one-strike `ShaderFaultBreaker`, `OffscreenTargetBudget`, and `VrrTearingMode`.

2. **Add uncapped native VRR pacing to `pn-render::FramePacer`:**
   * Add `PacingMode::InteractiveNative { refresh_mhz: u32 }` backed by `pn_core::morph::uncapped_interval_us`.
   * Amendment ([PR #265](https://github.com/Tantrh/prangri/pull/265), `6b77db5`): `FramePacer::interval_us` now derives `InteractiveNative` from `RefreshRate::from_millihertz(refresh_mhz).interval_us()`, which clamps to `1..=1_000 Hz` like `interval_ns`. This amendment deprecates `pn_core::morph::uncapped_interval_us`, which has zero callers in the workspace.
   * Map `0 mHz` to `60_000 mHz` (`16,666 us`) and preserve `Dormant0Hz` with zero periodic timers.
   * Retain `PacingMode::Interactive120Hz` for backward compatibility.

3. **Wire `UiIntent::SetMorphLevel` across `pn-seam` and `pn-shell`:**
   * Add `UiIntent::SetMorphLevel { auto: bool, level_pct: u8 }` to `pn-seam`.
   * Embed `MorphPolicyEngine`, `MorphSliderState`, `HostCapabilitySnapshot`, and `EffectIntent` inside `PrangriWorkbench`.
   * Synchronize `FramePacer` to `InteractiveNative` on morph updates while keeping `OverlayLayer::SafetyModal` opaque.

4. **Expose pure `#[repr(C)]` pods in `pn-ffi`:**
   * Add `SrxMorphSnapshotPod`, `SrxMorphSliderPod`, and `SrxMorphEffectIntentPod` with compile-time `size_of` and `offset_of!` assertions.
   * Provide `SrxMorphEffectIntentPod::from_effect_intent` without modifying Wave 2/3 C11 headers (`SRX_ABI_VERSION = 1u`).

## Consequences

* **Positive:** `Prangri` matches Sharbh Track A bit-for-bit across all 18 scenarios without introducing any cross-repo Cargo dependency.
* **Trade-off:** Wave 2/3 C11 header integration for `SrxMorph*Pod` waits for a future ABI version bump.

## Cross-References

* [ADR Index](./README.md)
* [ADR-0001: Toolkit Architecture](./0001-toolkit.md)
* [ADR-0008: Wave 3 Parity Scope](./0008-abi-parity-and-snapshot-replay.md)
