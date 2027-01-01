# Prangri Graphics, Transparency, and Shader Roadmap

* **Author:** Sarvex ☠ Jatasra
* **Date:** 2027-01-01
* **Version:** `0.0.1`
* **Status:** Draft
* **Standard:** ASD-STE100 Issue 9
* **References:** [Design Index](./README.md) | [Morph Design](./morph.md) | [Renderer Design](./renderer.md) | [Architecture](./architecture.md) | [Feature Freeze](../features/freeze.md) | [ADR-0018](../adr/0018-graphics.md) | [Sharbh Host Policy](https://github.com/Tantrh/sharbh/blob/main/design/graphics.md) | [Shulni Shader Compiler RFC](https://github.com/Tantrh/shulni/blob/main/design/rfc-shaders.md) | [Review Report](./graphics-review.md)

## Overview

This document defines Prangri `Gfx-M1` cross-OS transparency, Two-Regime presentation, and opacity guardrails. It also provides a non-normative roadmap for `Gfx-M2` and `Gfx-M3` GPU passes, HDR/EDR, and shaders.

Prangri owns backdrop negotiation, `RenderBand` rules, and future GPU data types. This single-authority table splits ownership across the three Trika repositories:

| Scope | Authoritative Document | Relation |
| :--- | :--- | :--- |
| `F0`–`F4`, `Bps`, `begin_sealed_safety()`, `InteractiveNative`, `THEME_SCRIM_MIN_BPS`, `ShaderCircuitBreaker` | [Morph Design](./morph.md) | Prerequisite owned here |
| `StranglerSeam`, `W1`–`W5`, `pn-web` static `GLYPH_GRID_WGSL` (`Target <= 2.0 MiB` gzip) | [Renderer Design](./renderer.md) | Delegated here |
| `Gfx-M1` `BackdropLeaf`, opacity guardrails, future `Gfx-M2` GPU DTOs | This document | Authoritative |
| Shader syntax, cost verifier, `SrxShaderPack` codegen | [Shulni Shader Compiler RFC](https://github.com/Tantrh/shulni/blob/main/design/rfc-shaders.md) | Delegated via HTTPS pointer |
| Host config policy, host boot-sentinel policy, external IPC | [Sharbh Host Policy](https://github.com/Tantrh/sharbh/blob/main/design/graphics.md) | Delegated via HTTPS pointer |

## Glossary and Cross-Trika Mapping

Prangri orders `RenderBand` bottom-to-top by paint order. Always write the `RenderBand` prefix before any band number.

| `RenderBand` | Content Role | Config Key | Mutability Rule |
| :--- | :--- | :--- | :--- |
| `RenderBand 0` (`Chrome`) | Window bars and chrome strips | `chrome_opacity_bps` | Windowed backdrop or linear-light scrim |
| `RenderBand 1` (`GlyphGrid`) | Text, diff, and workspace content | `content_opacity_bps` | Opaque default; warned Low-Contrast Opt-In (`>= 5_000 bps`) |
| `RenderBand 2` (`Overlay / SealedSafety pass`) | Popovers; final `begin_sealed_safety()` pass | None (locked) | `SealedSafety`: opaque (`alpha == 255`), `blur_px == 0` |
| `BackgroundPass` (`Gfx-M3` roadmap) | Optional generative background shader | None in `Gfx-M1` | Zero `iChannel0` readback; paused on `SealedSafety` |

Four orthogonal layers separate layout from appearance:

1. **Layout (`WorkspaceMode`):** Switches workspace panes. Use the term "Morph" only for this switch.
2. **Chrome density (`ChromeMode`):** Selects `Minimal` or `Labeled` chrome.
3. **Hardware ceiling (`FidelityProfile`):** Keeps five steps (`F0` `Terminal`, `F1` `Low`, `F2` `Flat`, `F3` `Reduced`, `F4` `Full`).
4. **Appearance (`GraphicsConfig`):** Adds opacity, HDR policy, and future shader opt-in above `F4`.

### Terms and Acronyms

* `Bps(u16)`: Basis points (`0..=10_000`), defined in `pn-core::fidelity` (`10_000` equals `1.0` opaque).
* `ClampReason`: Enum explaining why effective opacity differs from requested opacity.
* `Dormant0Hz`: Idle state with `Target 0 Hz` frame submits and zero active timers.
* `SealedSafety`: One-way `SrxDisplayList` cursor that rejects `blur_px > 0` and foreground `alpha < 255`.
* `HostPolicyCeiling`: Portable trait for enterprise or host maximum-transparency locks.
* `TrueBlackOled`: High-contrast pure-black theme mode that forces opaque surfaces.
* `ExternalYieldRequest` / `ExternalYieldAck`: Portable host pressure-yield message pair for deferred `Gfx-M2` reclamation.
* `RingTelemetrySink`: Bounded in-memory sink in `crates/pn-core/src/telemetry.rs`.
* `SrxShaderPack`: Versioned `N-1` additive shader artifact produced by Shulni (`0 B` runtime compiler in Prangri).
* `Gfx-M1`, `Gfx-M2`, `Gfx-M3`: Graphics milestones distinct from Shulni ABI Waves 2/3.
* `W1`–`W5`: GPU renderer migration waves defined in [Renderer Design](./renderer.md).
* `G17` / `G18`: Gate IDs reserved for adaptive fidelity and graphics checks (`EXPECTED_LIVE_GATES = 20` today; `22` after [Morph Design](./morph.md)).
* `PN-AF-002`: Anti-feature rule that forbids `wgpu` and `naga` inside `pn-core`..`pn-widgets` and `pn-web` `wasm32`.
* `SRX_ABI_VERSION`: Wave 3 C11 ABI schema version integer.
* `N-1`: Additive compatibility rule where older loaders ignore unknown trailing fields.
* `VRR`: Variable Refresh Rate display pacing.
* `MPO`: Multi-Plane Overlay hardware scanout plane.
* `LFC`: Low Framerate Compensation on OLED displays (`1–55 Hz` band).
* `DWM`: Windows Desktop Window Manager compositor.
* `EDR`: Extended Dynamic Range headroom above `1.0` SDR white.
* `PSS`: Proportional Set Size process memory metric.
* `APCA-W3`: Accessible Perceptual Contrast Algorithm (W3C draft) lightness contrast metric (`|Lc|`).
* `UMA`: Unified Memory Architecture shared between CPU and GPU.
* `dGPU`: Discrete GPU with dedicated VRAM.
* `Dual Kawase`: Multi-pass downsample and upsample blur kernel.
* `iChannel0`: Screen-readback texture binding forbidden for user shaders.
* `two-halves` tests: Test pairs where clean cases pass and planted defects fail.
* Wave 3 `.sn` parity: C11 ABI and Shulni mirror parity check (`cargo xtask abi check`).
* `Target` / `Measured`: Metric tags. `Target` marks unmeasured design budgets; `Measured (env)` marks recorded benchmark data.

## The Problem

Four verified codebase facts constrain `Gfx-M1` today:

1. **Unbuilt prerequisite:** `crates/pn-core/src/fidelity.rs` does not exist yet. [Morph Design](./morph.md) remains `Proposed`, and `adr/README.md` ends at `ADR-0007`.
2. **CPU-only renderer:** `crates/pn-render/src/compositor.rs` holds only `SoftwareCompositor`. No live GPU backend exists yet.
3. **Zero-dependency `#![forbid(unsafe_code)]` wall:** Ten runtime `pn-*` crates forbid `unsafe` and external dependencies. OS backdrop FFI cannot live inside those crates.
4. **Excluded `pn-ffi` crate:** `crates/pn-ffi` is excluded from `prangri/Cargo.toml` with empty `[dependencies]` and holds Wave 2/3 C11 parity harnesses. Putting `pn-render --> pn-ffi` creates a circular dependency.

Two hardware physics constraints also shape the roadmap:

* Foreign-window blur forces OS compositing and blocks direct scanout at `Target > 144 Hz`.
* Triple-buffered 4K `RGBA16Float` swapchains consume `Target ~199 MiB`, above `Target <= 180 MiB` idle PSS.

## Goals

### Normative `Gfx-M1`: Cross-OS Transparency and Opacity Guardrails

* Depend on [Morph Design](./morph.md) for `pn-core::fidelity`, `Bps`, `begin_sealed_safety()`, `THEME_SCRIM_MIN_BPS`, and `InteractiveNative`. Do not duplicate those items here.
* Add one narrow excluded leaf crate `crates/pn-backdrop-sys` (`#![deny(unsafe_code)]`) that depends on `pn-core`. Implement macOS `NSVisualEffectView`, Windows 11 `DWMWA_SYSTEMBACKDROP_TYPE` Mica/Acrylic, and verified Wayland blur probes. Fail closed to `OpaqueOnly` on X11 and unprobed Wayland compositors.
* Enforce the Two-Regime Presentation Policy: windowed translucent mode uses one window-level OS backdrop; opaque defaults (`10_000 bps`), fullscreen, and `Target > 144 Hz` sessions advertise opaque regions for direct scanout, MPO, or `ALLOW_TEARING`. Ban mid-scroll and per-frame `CAMetalLayer.setOpaque()` flips.
* Validate `GraphicsConfig` with `Bps` values (`chrome_opacity_bps`, `content_opacity_bps`) and report `Requested`, `Effective`, and `ClampReason`.
* Keep `RenderBand 1` (`GlyphGrid`) opaque (`10_000 bps`) by default. Clamp unopted values below `9_200 bps` (`0.92`) back to `10_000 bps` because worst-case linear-light `#FFFFFF` bleed drops APCA-W3 below `|Lc| >= 75`. Allow explicit warned Low-Contrast Opt-In down to a hard `>= 5_000 bps` floor. Forbid opt-in on `SealedSafety`, `hc-*`, `TrueBlackOled`, and `HostPolicyCeiling` locks.
* Preserve `Target 0 Hz` (`Dormant0Hz`) idle cadence with `Target 0 submits in the 1–55 Hz OLED LFC band`.
* Add additive `Option<...>` fields to flat `UiTelemetryEvent` and `pinned_fault` to `RingTelemetrySink`.
* Register all new checks as sub-checks inside `G17`/`G18` (`0` new top-level `GateSuiteState` bits; `22` live gates after [Morph Design](./morph.md)).

### Non-Normative Roadmap (`Gfx-M2` and `Gfx-M3`)

These items wait until live GPU leaves pass `W1`–`W4` and Phase-0 hardware measurements land:

* **`Gfx-M2` bounded GPU leaf and `SrxShaderPack`:** Pure-data `pn-core::shader_pack`, `VramAccounting`, `RenderGraphPlan`, and `OffscreenPool` foundations are accepted under [ADR-0018](../adr/0018-graphics.md) (`PN-F-041`). Introduce `GpuRenderLeaf` when live GPU leaves land. Split `SrxShaderPack` structural parsing (`pn-core`) from cryptographic verification (host or leaf crate) per [Shulni Shader Compiler RFC](https://github.com/Tantrh/shulni/blob/main/design/rfc-shaders.md). Keep `pn-web/src/wgsl.rs` on static `GLYPH_GRID_WGSL` (`Target <= 2.0 MiB` gzip).
* **`Gfx-M2` offscreen pool and fault recovery:** Cap SDR ephemeral targets at `Target <= 48 MiB`. Retain the pool briefly across short typing pauses to avoid 1-frame pop-in. Use a deferred-reclaim queue when GPU fence waits exceed `Target <= 250 ms` so in-flight textures never cause use-after-free. Disable or rate-cap Dual Kawase (`Target <= 1.0 ms` at `1440p`; `Target ~2.25 ms` at 4K exceeds `Target 480 Hz`/`540 Hz` budgets) above `Target 144 Hz`. Name the breaker `ShaderCircuitBreaker` per [Morph Design](./morph.md). Clear `BackgroundPass` to theme `bg_canvas` during `SealedSafety` suspension so no foreign pixels leak. Defer minimal boot-sentinel quarantine to `Gfx-M2` using Frame-0 fence or clean-exit disarm (safe for `Dormant0Hz` single-frame quits).
* **`Gfx-M3` HDR/EDR and `BackgroundPass` user shaders:** Gate `HdrPolicyMode::Auto` on `Target >= 32 GiB` UMA or `Target >= 6–8 GiB` dGPU. Keep `RenderBand 1` and `SealedSafety` clamped to `[0.0, 1.0]` SDR white; isolate optional HDR media previews in a scissor-clipped subpass. Run verified `BackgroundPass` user shaders with zero `iChannel0` readback and pause them during `SealedSafety` approvals.

## Non-Goals

* Zero `wgpu` or `naga` inside `pn-core`..`pn-widgets` or `pn-web` `wasm32` (`PN-AF-002`).
* Zero GPU or OS FFI inside the ten `#![forbid(unsafe_code)]` runtime crates.
* Zero unverified raw alpha transparency on X11 or unprobed Wayland compositors.
* Zero `iChannel0` screen-readback access for user-authored shaders.
* Zero bloom or specular lighting that drops APCA-W3 below `|Lc| >= 75`.
* Zero `F5` extension to `FidelityProfile`.
* Zero mid-scroll or per-frame `CAMetalLayer.setOpaque()` or `MTLPixelFormat` flips.
* Zero 3D or compute engine inside Prangri before `W1`–`W4` pass (games remain in `pn-arcade`).
* Zero shader compiler code inside Prangri.
* Zero duplicate `morph.md` deliverables or premature Wave 3 C11 ABI edits inside `Gfx-M1`.

## Resolved Design Decisions

* **Decision 1 (`Q1` — Phase-0 hardware budgets):** Defer `Target <= 48 MiB` SDR target caps, Dual Kawase budgets, and `Target >= 32 GiB` UMA / `Target >= 6–8 GiB` dGPU HDR gates to the non-normative `Gfx-M2`/`Gfx-M3` roadmap until Phase-0 measurements land across macOS Metal, Linux Vulkan, and Windows DX11.
* **Decision 2 (`Q2` — Linear-light glyph stem darkening):** Defer linear-light stem darkening calibration to `Gfx-M3` before HDR enables text blending.
* **Decision 3 (`Q3` — Compute and 3D scope):** Remove compute and 3D from `Goals` and `Open Questions`. Keep them in `Non-Goals`.

## Critical User Journeys (CUJs)

### CUJ 1 (`Gfx-M1`): Two-Regime Presentation Across Windowed Blur and `Target > 144 Hz` Scanout

* **Given:** A user runs Prangri on a `Target 240 Hz` display with `chrome_opacity_bps = 8_500`.
* **When:** The user opens a windowed session, then switches to fullscreen (`Target > 144 Hz`).
* **Then:** Windowed mode latches `WindowedBackdrop` with one window-level OS backdrop and zero nested blur subviews. Fullscreen latches `DirectScanout` with opaque regions for MPO or `ALLOW_TEARING`. Zero mid-scroll or per-frame `setOpaque()` flips occur, and idle frames stop at `Target 0 Hz` (`Dormant0Hz`).

### CUJ 2 (`Gfx-M1`): Adjustable Opacity with `9_200 bps` Snap and `5_000 bps` Opt-In Floor

* **Given:** A user selects a dark theme under `F4` with no `HostPolicyCeiling` lock.
* **When:** The user sets `content_opacity_bps` to `8_000`, then enables Low-Contrast Opt-In, then requests `3_000`, then selects `TrueBlackOled` or `hc-dark`.
* **Then:** Without opt-in, effective opacity snaps to `10_000 bps` with `ClampReason::LinearLightContrastFloor`. With opt-in, `8_000 bps` applies with a warning flag, and `3_000 bps` clamps to `5_000 bps` (`ClampReason::OptInHardFloor`). Selecting `TrueBlackOled`, `hc-dark`, or `HostPolicyCeiling` forces `10_000 bps` opaque at once.

### CUJ 3 (`Gfx-M1`): Fail-Closed X11 and Unprobed Wayland Fallback

* **Given:** Prangri launches on X11 or an unprobed Wayland compositor with `chrome_opacity_bps = 8_000`.
* **When:** `pn-backdrop-sys` probes OS capabilities.
* **Then:** The probe returns `SurfaceBackdropCap::OpaqueOnly`. `resolve_effective_graphics` forces `PresentationRegime::DirectScanout` and `10_000 bps` with `ClampReason::UnsupportedCompositor`.

### CUJ 4 (`Gfx-M1`): Telemetry Fault Pinning Without `pn-core` Namespace Leaks

* **Given:** `pn-backdrop-sys` returns `BackdropLeafError::ProbeFailed`.
* **When:** `pn-shell` emits a `UiTelemetryEvent` into `RingTelemetrySink`.
* **Then:** `RingTelemetrySink` records the event in `pinned_fault` so later rotating events do not overwrite it. Zero Sharbh-only identifiers appear in `pn-core` or `pn-shell`.

## Technical Plan (Architecture — `Gfx-M1` Only)

### 1. Acyclic Crate Topology and `pn-core::graphics` API

All ten runtime `pn-*` crates stay at zero external dependencies with `#![forbid(unsafe_code)]`. `crates/pn-ffi` stays dedicated to Wave 2/3 C11 parity harnesses. `crates/pn-backdrop-sys` is one narrow excluded leaf crate (`#![deny(unsafe_code)]`) that depends on `pn-core` with zero cycle.

```mermaid
flowchart LR
  Core["pn-core (No Deps)"]
  Render["pn-render (CPU + Future GPU)"]
  Leaf["pn-backdrop-sys (Excluded Leaf)"]
  Shell["pn-shell"]
  Ffi["pn-ffi (C11 Parity Only)"]
  Render --> Core
  Leaf --> Core
  Shell --> Core
  Shell --> Render
  Shell --> Leaf
  Ffi --> Core
  Ffi --> Render
```

Define pure-data `Gfx-M1` types in `crates/pn-core/src/graphics.rs`, reusing `Bps` from `pn-core::fidelity`:

```rust
use crate::fidelity::Bps;

pub const CONTENT_OPACITY_SNAP_BPS: u16 = 9_200;
pub const CONTENT_OPACITY_HARD_FLOOR_BPS: u16 = 5_000;
pub const OPAQUE_BPS: u16 = 10_000;

pub enum PresentationRegime { WindowedBackdrop, DirectScanout }
pub enum SurfaceBackdropCap { OpaqueOnly, MacVibrancy, WinMica, WinAcrylic, WaylandVerifiedBlur }
pub enum HdrPolicyMode { Off, Auto }
pub enum ClampReason {
    None,
    UnsupportedCompositor,
    HighRefreshDirectScanout,
    LinearLightContrastFloor,
    OptInHardFloor,
    HighContrastTheme,
    TrueBlackOled,
    HostPolicyCeiling,
}
pub enum BackdropLeafError { UnsupportedPlatform, ProbeFailed(i32), ApplyFailed(i32) }

pub struct GraphicsConfig {
    pub chrome_opacity: Bps,
    pub content_opacity: Bps,
    pub low_contrast_opt_in: bool,
    pub hdr_policy: HdrPolicyMode,
    pub animated_shaders_opt_in: bool,
}

pub struct EffectiveGraphicsState {
    pub regime: PresentationRegime,
    pub backdrop_cap: SurfaceBackdropCap,
    pub chrome_opacity: Bps,
    pub content_opacity: Bps,
    pub clamp_reason: ClampReason,
    pub contrast_warning: bool,
}

pub trait BackdropLeaf {
    fn probe_capability(&self) -> Result<SurfaceBackdropCap, BackdropLeafError>;
    fn apply_regime(&mut self, regime: PresentationRegime, cap: SurfaceBackdropCap) -> Result<(), BackdropLeafError>;
}

pub fn resolve_effective_graphics(
    req: GraphicsConfig,
    cap: SurfaceBackdropCap,
    refresh_hz: u16,
    is_fullscreen: bool,
    is_high_contrast: bool,
    is_true_black_oled: bool,
    host_min_opacity: Option<Bps>,
) -> EffectiveGraphicsState;
```

### 2. Two-Regime Latch and Opacity Clamping Rules

* **`WindowedBackdrop`:** Selected when not fullscreen, `refresh_hz <= 144`, `cap != OpaqueOnly`, and `chrome_opacity < 10_000 bps`. Applies one window-level OS backdrop and zero nested blur subviews.
* **`DirectScanout`:** Selected for `10_000 bps` opaque defaults, fullscreen transitions, or `refresh_hz > 144`. Advertises opaque regions for direct scanout, MPO, or `ALLOW_TEARING`.
* **No per-frame flips:** Apply regime changes only at window creation or explicit fullscreen transitions.
* **Worst-case `9_200 bps` snap:** Unopted `content_opacity` values in `9_200..10_000` hold `|Lc| >= 75` in linear light; values below `9_200` snap to `10_000 bps` opaque.
* **Hard `5_000 bps` floor:** Even with `low_contrast_opt_in == true`, clamp `content_opacity` to `>= 5_000 bps` and set `contrast_warning = true`.
* **Immutable locks:** `is_high_contrast`, `is_true_black_oled`, and `host_min_opacity` always win over `low_contrast_opt_in`.

### 3. Additive `UiTelemetryEvent` and `RingTelemetrySink` Fields

In `crates/pn-core/src/telemetry.rs`, keep `UiTelemetryEvent` as a flat struct and add three optional fields:

```rust
pub backdrop_cap: Option<SurfaceBackdropCap>,
pub presentation_regime: Option<PresentationRegime>,
pub graphics_clamp_reason: Option<ClampReason>,
```

Add `pinned_fault: Option<UiTelemetryEvent>` to `RingTelemetrySink` alongside `pinned_startup`. Record the first fault event into `pinned_fault` so rotating telemetry never drops it.

## Alternatives Considered

### Alternative A: Extend `FidelityProfile` to `F5`

* **Pros:** Gives graphics options one visible tier label.
* **Cons:** Breaks five-step `F0`–`F4` parity across Trika repos and Wave 3 `.sn` ABI tables.
* **Decision:** Layer `GraphicsConfig` orthogonally above `F4`.

### Alternative B: Route GPU or Backdrop FFI Through `pn-render --> pn-ffi`

* **Pros:** Reuses an existing excluded crate directory.
* **Cons:** Creates a circular dependency because `pn-ffi` depends on `pn-core` and `pn-render` for Wave 2/3 `DualVerify`.
* **Decision:** Keep `pn-ffi` for C11 parity harnesses. Create excluded leaf `crates/pn-backdrop-sys` depending only on `pn-core`.

### Alternative C: Lock `Gfx-M2`/`Gfx-M3` File Layouts Before Live GPU Leaves Exist

* **Pros:** Describes the full future pipeline inside one implementation plan.
* **Cons:** Builds concrete plans on unbuilt `pn-core::fidelity` and CPU-only `SoftwareCompositor`.
* **Decision:** Scope `Detailed Implementation Plan` to `Gfx-M1`. Keep `Gfx-M2` and `Gfx-M3` as a non-normative roadmap.

### Alternative D: Flip `CAMetalLayer.setOpaque()` on Scroll or Frame Transitions

* **Pros:** Switches backdrop mode without transition boundaries.
* **Cons:** Causes compositor flashes and drops direct scanout fast paths.
* **Decision:** Limit regime flips to window creation or explicit fullscreen transitions.

### Alternative E: Put a Shader Compiler Inside Prangri

* **Pros:** Keeps shader compilation and execution in one repository.
* **Cons:** Duplicates Shulni compiler work and violates Trika single-authority routing.
* **Decision:** Delegate shader compilation to [Shulni Shader Compiler RFC](https://github.com/Tantrh/shulni/blob/main/design/rfc-shaders.md) behind `SrxShaderPack`.

## Non-Functional Requirements

* **Security and Isolation:** Keep `#![forbid(unsafe_code)]` and zero external crates across `pn-core`..`pn-widgets`. Isolate OS backdrop FFI inside `#![deny(unsafe_code)]` `crates/pn-backdrop-sys`. Fail closed to `OpaqueOnly` on X11 and unprobed Wayland compositors. Keep zero Sharbh-specific identifiers inside `pn-*` crates.
* **Performance and Memory:** Preserve `Target <= 180 MiB` idle PSS (`Target <= 32 MiB` SBC). Maintain `Target 0 Hz` (`Dormant0Hz`) at idle and `Target 0 submits in the 1–55 Hz OLED LFC band`. Apply `DirectScanout` above `Target 144 Hz`.
* **Accessibility and Contrast:** Preserve `WCAG 2.2` (`>= 4.5:1` standard, `>= 7.0:1` `hc-*`), `APCA-W3` (`|Lc| >= 75` default), and `Machado` CVD `ΔE_OK >= 0.12`. Enforce the `9_200 bps` unopted snap and hard `>= 5_000 bps` opt-in floor. Keep transition duration at `Target 0 ms` under `reduced_motion`.
* **ABI and Gate Discipline:** Consolidate new checks as sub-checks inside `G17`/`G18` (`0` new top-level `GateSuiteState` bits; `22` live gates post-`morph.md`). Defer Wave 3 C11 ABI updates until `Gfx-M1` Rust types stabilize.

## Research Evidence Base

| Paper | Relation | Grounding in This Document |
| :--- | :--- | :--- |
| [`10.1145/1476589.1476628`](https://doi.org/10.1145/1476589.1476628) | `adopt` | Response-time thresholds ground `Target 240–540 Hz` roadmap bursts and zero-lag feedback. |
| [`10.1145/1073204.1073303`](https://doi.org/10.1145/1073204.1073303) | `baseline` | Programmable curve rendering guides future `Gfx-M3` stem-darkening work. |
| [`10.1109/TVCG.2009.113`](https://doi.org/10.1109/TVCG.2009.113) | `adopt` | Machado CVD simulation validates `ΔE_OK >= 0.12` across scrim-clamped themes. |
| [`10.1518/001872097778543886`](https://doi.org/10.1518/001872097778543886) | `threat` | Automation complacency grounds opaque `SealedSafety` authority. |
| [`10.1145/344949.344959`](https://doi.org/10.1145/344949.344959) | `counterpoint` | Toolkit history warns against speculative 3D or compute scope before live GPU leaves exist. |

## Detailed Implementation Plan (`Gfx-M1` Only)

### Target Files to Create/Modify

#### 1. `crates/pn-core/src/graphics.rs` (Create) and `crates/pn-core/src/lib.rs` (Modify)

* **Type / Scope:** Pure-data `Gfx-M1` schema (`#![forbid(unsafe_code)]`, zero external crates).
* **Proposed Changes:** Define `CONTENT_OPACITY_SNAP_BPS`, `CONTENT_OPACITY_HARD_FLOOR_BPS`, `OPAQUE_BPS`, `PresentationRegime`, `SurfaceBackdropCap`, `HdrPolicyMode`, `ClampReason`, `BackdropLeafError`, `GraphicsConfig`, `EffectiveGraphicsState`, `BackdropLeaf`, and `resolve_effective_graphics`. Reuse `Bps` from `pn-core::fidelity`. Export `graphics` from `crates/pn-core/src/lib.rs`.

#### 2. `crates/pn-core/src/telemetry.rs` (Modify)

* **Type / Scope:** Flat telemetry struct and bounded fault pinning.
* **Proposed Changes:** Add optional `backdrop_cap`, `presentation_regime`, and `graphics_clamp_reason` fields to `UiTelemetryEvent`. Add `pinned_fault: Option<UiTelemetryEvent>` to `RingTelemetrySink`.

#### 3. `Cargo.toml` (Modify), `crates/pn-backdrop-sys/Cargo.toml` (Create), and `crates/pn-backdrop-sys/src/lib.rs` (Create)

* **Type / Scope:** Excluded `#![deny(unsafe_code)]` OS backdrop leaf crate.
* **Proposed Changes:** Add `"crates/pn-backdrop-sys"` to workspace `exclude` in root `Cargo.toml`. Depend only on `pn-core` (path dependency). Implement `BackdropLeaf` probes for macOS, Windows 11, and verified Wayland, plus fail-closed `OpaqueOnly` fallback for X11 and unprobed compositors.

#### 4. `crates/pn-shell/src/workbench.rs` (Modify) and `crates/pn-shell/src/gates.rs` (Modify)

* **Type / Scope:** Shell policy wiring and gate sub-checks.
* **Proposed Changes:** Call `resolve_effective_graphics` on window creation and fullscreen transitions. Wire `G17`/`G18` sub-checks without adding top-level `GateSuiteState` bits.

#### 5. `adr/NNNN-graphics.md` (Create at merge time), `adr/README.md` (Modify), `features/freeze.md` (Modify), and `specs/renderer.md` (Modify)

* **Type / Scope:** Governance records and renderer spec sync.
* **Proposed Changes:** Assign merge-time `ADR-NNNN` (matching `adr/NNNN-graphics.md`) and `PN-F-NNN` IDs against live `Tantrh/prangri` `origin/main`. Record `Gfx-M1` scope and `Gfx-M2`/`Gfx-M3` roadmap gates in `specs/renderer.md`.

#### 6. `crates/pn-core/tests/graphics_contract.rs` (Create) and `crates/pn-shell/tests/graphics_gates.rs` (Create)

* **Type / Scope:** Tier-1 CPU `two-halves` contract and gate tests.
* **Proposed Changes:** Include these concrete test functions and assertions:
  * `unopted_content_below_9200_snaps_opaque`: `8_000 bps` without opt-in returns `10_000 bps` and `LinearLightContrastFloor`.
  * `opt_in_clamps_to_5000_hard_floor`: `3_000 bps` with opt-in returns `5_000 bps`, `OptInHardFloor`, and `contrast_warning == true`.
  * `locks_override_opt_in`: `hc-*`, `TrueBlackOled`, and `HostPolicyCeiling` force `10_000 bps` even with opt-in.
  * `high_refresh_and_x11_force_direct_scanout`: `refresh_hz = 240` or `OpaqueOnly` returns `DirectScanout`.
  * `ring_sink_preserves_pinned_fault`: pushing `128` rotating events preserves `pinned_fault`.
  * `g17_g18_keep_22_live_gates`: confirms zero new top-level `GateSuiteState` bits above `22`.
  * **Reserved Tier-2 GPU command (`Gfx-M2`):** `cargo test --manifest-path crates/pn-gpu-sys/Cargo.toml --test offscreen_safety -- --ignored` (pixel invariance over `#000000`, `#FFFFFF`, and `#FF00FF`).

### Verification Plan

* **Workspace Format, Lint, Test, and License:** `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `cargo deny check`.
* **Excluded `pn-backdrop-sys` Checks:** `cargo fmt --manifest-path crates/pn-backdrop-sys/Cargo.toml -- --check`, `cargo clippy --manifest-path crates/pn-backdrop-sys/Cargo.toml --all-targets -- -D warnings`, `cargo test --manifest-path crates/pn-backdrop-sys/Cargo.toml`, and `cargo deny --config deny.toml --manifest-path crates/pn-backdrop-sys/Cargo.toml check`.
* **Repository Gates:** `cargo xtask docs check`, `cargo xtask gates check`, `cargo xtask abi check`, `cargo xtask site check`, `cargo xtask plan check`, `cargo xtask agents check`, and `cargo xtask changelog check`.

---

*Drafted with EGM*
