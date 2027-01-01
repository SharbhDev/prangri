# ADR-0018: Graphics Policy, `SrxShaderPack` Validation, and `Gfx-M2` Render Graph

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2027-01-01
* **Scope:** `pn-core::graphics`, `pn-core::telemetry`, `pn-core::shader_pack`, `pn-render::optical::graph`, `crates/pn-backdrop-sys`, and `PN-F-041`.
* **References:** [ADR Index](./README.md) | [Graphics Design](../design/graphics.md) | [Morph Design](../design/morph.md) | [Renderer Spec](../specs/renderer.md) | [Feature Freeze](../features/freeze.md) | [Shulni Shader Compiler RFC](https://github.com/Tantrh/shulni/blob/main/design/rfc-shaders.md) | [Sharbh Host Policy](https://github.com/Tantrh/sharbh/blob/main/design/graphics.md)

## Context

Prangri separates layout morphs, chrome density, hardware ceilings, and visual appearance across four orthogonal layers. `Gfx-M1` adds cross-OS backdrop capability probes, opacity guardrails, and telemetry fault pinning without external dependencies inside core crates.

`Gfx-M2` adds pure-data foundations before a live GPU backend lands. These foundations validate `SrxShaderPack` (`EnvelopeV1`) metadata and define a bounded two-plane render graph and offscreen target pool.

## Decision

Accept two cohesive milestones under `ADR-0018`:

### 1. `Gfx-M1`: `BackdropLeaf`, Opacity Guardrails, and `pinned_fault`

* Keep `pn-core` zero-dependency and `#![forbid(unsafe_code)]`. Define `PresentationRegime`, `SurfaceBackdropCap`, `ClampReason`, `GraphicsConfig`, `EffectiveGraphicsState`, `BackdropLeaf`, and `resolve_effective_graphics` in `crates/pn-core/src/graphics.rs`.
* Isolate OS backdrop FFI inside excluded leaf crate `crates/pn-backdrop-sys`. Fail closed to `SurfaceBackdropCap::OpaqueOnly` on X11 and unprobed Wayland compositors.
* Enforce the Two-Regime Presentation Policy: windowed translucent mode uses one OS backdrop; opaque defaults (`10_000 bps`), fullscreen, and refresh rates above `Target 144 Hz` select `DirectScanout`.
* Snap unopted `content_opacity` below `9_200 bps` to `10_000 bps` to keep APCA-W3 `|Lc| >= 75`. Allow explicit opt-in down to a hard `5_000 bps` floor. Override opt-in on `hc-*`, `TrueBlackOled`, and `HostPolicyCeiling` locks.
* Record the first graphics fault in `RingTelemetrySink::pinned_fault`. Later fault rotation preserves this record.

### 2. `Gfx-M2` Foundations: `shader_pack`, `RenderGraphPlan`, and `OffscreenPool`

* Add `crates/pn-core/src/shader_pack/` for `EnvelopeV1` parsing and checks. Keep BLAKE3 and Ed25519 verification in host or leaf crates.
* Bound JSON input to `<= 80 KiB` and depth `<= 16`. Reject duplicate keys, unsafe Unicode, bad escapes, and trailing bytes.
* Enforce `Shulni-FX` static caps: `schema_ver == 1`, `no_fast_math == true`, lowercase 64-hex digests, `source_bytes <= 16_384`, `weighted_ir_ops <= 256`, `texture_samples == 0` (`Layer0BgV1`) or `<= 8` (`BuiltinPostFxV1`), `uniform_bytes <= 256`, `local_bytes <= 1_024`, `payload_bytes <= 65_536`, and `max_loop_trip <= 16`.
* Add `crates/pn-render/src/optical/graph.rs` with `RenderGraphPlan`, `VramAccounting`, and `OffscreenPool`.
* Keep `BackgroundPass` paused and cleared to theme `bg_canvas` when `SealedSafety` activates. Force `SealedSafetyPass` opaque and SDR clamped, and keep `GlyphGridPass` SDR clamped.
* Disable Dual Kawase blur in `ChromePass` when display refresh rate exceeds `Target 144 Hz`.
* Cap `OffscreenPool` at `Target 48 MiB` with checked arithmetic. Retain targets across short idle windows (`120` frames default) to avoid pop-in.
* Move in-flight handles to `deferred_reclaim` on fence timeout so the pool never frees memory while `fence_pending == true`. Free exact bytes only for completed fence IDs.

## Consequences

* `pn-core` and `pn-render` stay zero-dependency with `#![forbid(unsafe_code)]`.
* `pn-core` carries zero crypto code, zero shader compiler code, and zero Sharbh-specific identifiers.
* `pn-render::optical::OpticalBlurPipeline` remains unchanged for existing callers.
* Live GPU execution, HDR/EDR negotiation, and `BackgroundPass` shader dispatch wait for `Gfx-M2`/`Gfx-M3` hardware leaves and `Measured` Phase-0 benchmarks.

## Cross-References

* [ADR Index](./README.md) | [Graphics Design](../design/graphics.md) | [Renderer Spec](../specs/renderer.md) | [Feature Freeze](../features/freeze.md)
