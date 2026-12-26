# Adaptive Fidelity in Prangri (`pn`)

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-26
* **References:** [Core Principles](../principles/README.md) | [Architecture](./architecture.md) | [Renderer](./renderer.md) | [SBC Architecture](./sbc.md) | [Portal](./portal.md) | [Agentic UI Hardening](./agentic-ui-hardening.md) | [Component Architecture](./component-architecture.md) | [Feature Freeze](../features/freeze.md) | [ADR-0009](../adr/0009-morph.md) | [ADR-0011](../adr/0011-adaptive-fidelity-unification.md) | [ABI Spec](../specs/abi.md) | [Seam Spec](../specs/seam.md) | [Renderer Spec](../specs/renderer.md) | [Morph Spec](../specs/morph.md)

---

## Overview

Adaptive fidelity scaling currently resides in `../sharbh` (`adr/0021-morph.md`, `design/morph.md`, and `crates/srx-kit/src/morph.rs`). This design moves canonical specification and runtime ownership into **Prangri (`pn-*`)**, the GUI toolkit of the Sharbh Trinity (`Sharbh` Agentic Development Environment, `Shulni` `.sn` language, and `Prangri`).

This runtime slice delivers six pure-visual fidelity tiers (`F0 Plain`–`F5 Optical`), uncapped display-native variable refresh rate (VRR) pacing with `0 Hz` tickless idle, and fail-closed `SealedSafety` overlays inside Prangri's ten zero-dependency `#![forbid(unsafe_code)]` crates. All surfaces default to `Auto`, including `prangri.dev`. On `prangri.dev`, a tiny SRI-pinned `assets/prefs.js` helper (`<= 1,024 B` gzip, `script-src 'self'`) saves the selected tier in `localStorage`. It adds additive Wave 3 Shulni (`.sn`) C11 ABI parity (`SRX_ABI_VERSION = 1u`) while keeping `pn-seam` and `RingTelemetrySink` unchanged.

---

## The Problem

Six gaps block Prangri from serving as the canonical adaptive fidelity engine across SBC, mobile, tablet, desktop, web, and TV surfaces:

1. **Fragmented ownership and unsafe runtime dependencies:** `../sharbh/crates/srx-kit/src/morph.rs` imports `serde`, `srx_proto`, and `toml_edit`. Prangri forbids third-party dependencies inside its ten runtime crates. That policy engine also attenuates the first EWMA sample by `4x`, omits a clock-regression guard, and verifies only `10` output-only fixture rows.
2. **Hardcoded `120 Hz` ceiling and Wave 3 pacer drift:** `crates/pn-render/src/pacer.rs` fixes interactive pacing at `PacingMode::Interactive120Hz` (`8,333 us`). That ceiling caps `144 Hz` to `540 Hz` displays. In addition, `wave3/pn_render/src/pacer.sn` omits the clock-regression guard present in Rust `pacer.rs` and freezes `srx_pacer__FramePacerState_t` at `16 B`.
3. **Optical safety violation and naming collisions:**
   * `crates/pn-shell/src/workbench.rs` (`L1099-L1107`) and `crates/pn-widgets/src/safety.rs` (`L107-L128`) emit blurred `DisplayOp::ShadowRect` ops on `SafetyModal` and `SafetyCapsuleCard`.
   * Prangri already uses "morph" for `WorkspaceKind` layout switches (`morph_workspace`, `W4-morph-50-zero-leak`).
   * `RenderBand` numbers bottom-to-top (`0 = Chrome` to `2 = Overlay`), whereas Sharbh's optical zones number top-to-bottom (`0 = Safety` to `2 = Ambient`).
   * Sharbh domain names (`LlmYield`, `OrgMdmCap`) violate `ADR-0005` portability inside `pn-*` crates.
4. **Uncoordinated software fallback ceilings:** `GpuRecoveryController` (`3`-in-`60 s` desktop resets) and `WebGpuFailoverMachine` (`2x` `GPUDevice.lost`) switch to software rasterizers without asserting a `F0`–`F1` ceiling into fidelity policy.
5. **Accessibility and zero-JS portal drift:** `A11yRole` lacks `Slider`. On `pn-site`, `/showcase/` repeats a detached `role="radiogroup"` bar without descendant radio inputs, `crates/pn-site/assets/tokens.css:1170` runs an infinite `5.5 s` `F4` orbital animation conflicting with `Dormant0Hz`, and `showcase.rs` still names `srx-kit::morph` as canonical.
6. **Governance and bitmask constraints:** Both `design/agentic-ui-hardening.md` and `design/component-architecture.md` reference `ADR-0010` and `PN-F-033+`. In addition, `wave3/pn_shell/src/gates.sn:17-35` caps `GateSuiteState` at `31` bits (`U32` bitmask), so six separate top-level gates would exhaust remaining headroom.

---

## Goals

* **Canonical pure-data kernel (`pn-core::morph`):** Build an allocation-free, zero-dependency policy engine with `FidelityProfile` (`F0`–`F4`), `TierRange`, `FidelityMode`, `FidelityControlState`, `RefreshRate`, `Bps`, `FidelityClampMask`, `HostPolicyCeiling`, `BackdropMode`, `LatchedBackdropCap`, `EffectiveBackdropPresentation`, `ShaderPassId`, and an inline `10`-entry transition ring.
* **Overflow-free windowing and static APCA scrims:** Use a single fixed `750 ms` tumbling window with a `32`-bin `u16` histogram (`64 B` POD, `O(1)` insert, zero sorting) feeding `ewma_p95_us`. Store a static `22`-entry (`44 B`) `THEME_SCRIM_MIN_BPS` table verified in `#[cfg(test)]` by `pn-sbc::theme::apca_lc` across all `22` themes and `44` states (standard and color-vision-deficiency-safe variants per theme).
* **Uncapped display-native VRR pacing (`pn-render::pacer`):** Replace `PacingMode::Interactive120Hz` with `PacingMode::InteractiveNative(RefreshRate)` using integer nanosecond intervals (`1_000..=1_000_000 mHz`). Preserve `Dormant0Hz` (`idle_timers() == 0`) and apply one shared clock-regression-safe core in Rust and Wave 3 `.sn`.
* **Fail-closed `SealedSafety` authority:** Keep `DisplayOp` closed at `10` primitives (`PN-F-005`) and `RenderBand` at `3` bands. Add a one-way pure-Rust `SrxDisplayList::begin_sealed_safety()` cursor rejecting `blur_px > 0` and foreground `alpha < 255`. Remove `ShadowRect` from `SafetyCapsuleCard::paint` and `workbench.rs:1099-L1107` while keeping non-safety overlay shadows intact.
* **Zero `pn-seam` and `RingTelemetrySink` churn:** Keep `pn-seam`, `UiIntent`, `wave3/pn_seam` (`8 B` `IntentItem_t`), and `RingTelemetrySink` structurally unchanged. Route fidelity mode and pressure updates through `PrangriWorkbench` host methods and emit scrubbed `UiTelemetryEvent` summaries (`K-INV-12` secret redaction).
* **Surface wiring, `A11yRole::Slider`, and Layer A portal fixes:** Wire unified `F0..=F1` software ceilings (`GpuRecoveryController`, `WebGpuFailoverMachine`, `pn-sbc`), `F2..=F3` WebGPU scrim-only bounds (`Target <= 2.0 MiB` gzip, `Target <= 8 KiB` WGSL), `A11yRole::Slider`, and `FidelityPopover` (`OverlayLayer::ContextMenu = 2`). Fix `pn-site` Layer A (zero-JS standard route) `/showcase/` ARIA roles, finite `F4` CSS settle (`Target <= 300 ms`), and canonical docs while keeping Trinity `nx.css` and `nx.rs` byte-identical.
* **Additive Wave 3 `.sn` parity and consolidated gates:** Add `wave3/pn_core/src/fidelity.sn` and additive `16 B` `srx_pacer__NativeFramePacerState_t` in `wave3/pn_render/src/pacer.sn` under `SRX_ABI_VERSION = 1u`. Verify `DualVerify` (Rust-against-C11 parity) and C11 UBSan with `~25` curated static conformance vectors mirrored in `../sharbh` during Track A (`v0.1.0`–`v0.4.0` on `gpui 0.3.x`). Consolidate `VER-SURF-72`–`77` into `2` live gates (`20` to `22`), add `cargo xtask morph check` and `srx-gui morph-probe --json`, and assign the next free ADR and `PN-F-*` IDs at merge time.

---

## Non-Goals

* **No Phase-B GPU runtime machinery in this milestone:** Defer `OpticalFramePlan` F3 replay (`optical.rs`), `ShaderCircuitBreaker` and `OffscreenTargets` epoch machines (`breaker.rs`), `AckOffscreenYield`, and CPU-only `morph-bench` until a live GPU backend lands.
* **No live OS GPU, display-link, thermal, or VRAM FFI probes** (`Metal`, `DXGI`, `Wayland`) until `pn-ffi` OS leaves land.
* **No Sharbh ADE host integration inside `pn-*`:** Keep `srxd` opcodes (`0x0329`–`0x032B`), `ResourceLeaseBroker`, and `srx-kernel` `INV-SURF-02` repository lockdown in Sharbh host adapters.
* **No new dependencies or `pn-seam` edits:** Keep `pn-core`, `pn-sbc`, and `pn-xtask` at zero dependencies, keep `pn-seam` unchanged, keep parsers out of renderer crates, and leave `ui-state.v1.json` untouched (`VER-SURF-29`).
* **No Track A Cargo coupling:** Keep zero Cargo dependency between `../sharbh` and `./prangri/` until Track B (native Prangri graduation) retires `srx-kit::morph`.
* **No JS/WASM on standard `pn-site` routes** and no unilateral fork of byte-identical Trinity `nx.css`/`nx.rs`.

---

## Open Questions

* **Question 1 — Phase-0 hardware GPU measurements (`../sharbh` `ADR-0021` exit trigger):** Measure `1440p`/`4K` VRAM deltas (`F3` against `F4`) across macOS Metal, Linux Vulkan, and Windows DX11, plus Windows `Mica` latency (`144 Hz` against `240 Hz`), once live GPU leaves land. Those readings calibrate Phase-B offscreen memory caps.
* **Question 2 — Sequencing with [agentic-ui-hardening.md](./agentic-ui-hardening.md) Stage 0 and Stage 2:** Land `agentic-ui-hardening.md` Stage 0 (`SafetyModal` wiring) and Stage 2 (`SRX_CORE_BACKEND` rename) before Stage 3 of this plan, or carry `SafetyCapsuleCard::paint` zero-blur alignment in the first merged PR.

---

## Critical User Journeys (CUJs)

### CUJ 1: Low-Memory SBC (`512 MiB`) Enforces `F0`–`F1` Ceiling

* **Given:** Prangri runs on a `512 MiB` ARM SBC targeting `pn-sbc` with `TierRange { min: F0, max: F1 }`.
* **When:** A user selects `F4` through `FidelityControlState`.
* **Then:** `FidelityPolicyKernel` clamps the active tier to `F1`, keeps `Target <= 32 MiB` `VmRSS`, disables shadows and blur, and reports `requested = F4`, `effective = F1`, and `FidelityClampMask::SOFTWARE_BACKEND`.

### CUJ 2: `480 Hz` VRR Desktop Runs `F4` and Settles to `0 Hz` Idle

* **Given:** `PrangriWorkbench` runs on an AC workstation reporting `RefreshRate::from_millihertz(480_000)`, hardware GPU, `FidelityMode::Auto`, and `BackdropMode::Auto`.
* **When:** The user edits code, switches workspace layouts (`ThreadFirst` and `IdeFull`), and stops input for `2 s`.
* **Then:** `FramePacer` paces active frames at `2,083,333 ns` (`480 Hz`). `BackdropMode::Auto` latches `Opaque` above `144 Hz`, while `F4` keeps high-rate transitions (`Target <= 300 ms`). Idle frames enter `Dormant0Hz` (`idle_timers() == 0`, `W1` idle gate), and `50` layout switches leak `0` observers (`W4` soak gate).

### CUJ 3: External Host Pressure Steps Down Without Burning Oscillation Backoff

* **Given:** `PrangriWorkbench` runs in `F4` under `FidelityMode::Auto`.
* **When:** A host adapter calls `apply_external_pressure` with `HostPolicyCeiling { max_tier: F3, domain_id, reason_code }` and `pressure_active = true`.
* **Then:** `FidelityPolicyKernel` bypasses the `350 ms` transition rate limit (`0 ms`), steps to `F3` with `0 px` layout shift, leaves `FRAME_BUDGET` oscillation backoff unchanged, appends a `FidelityTransitionRecord` to its inline `10`-entry ring, and records a `K-INV-12`-scrubbed `UiTelemetryEvent` in `RingTelemetrySink`.

### CUJ 4: `SealedSafety` Modal and `ShunyaDark` / High-Contrast Themes Stay Opaque

* **Given:** A window latches `LatchedBackdropCap::Vibrancy` at creation, displays a `SafetyModal` (`SafetyCapsuleCard`), and cycles through all `22` themes (`44` states).
* **When:** `PrangriWorkbench::step_frame` emits `SrxDisplayList`.
* **Then:** `SrxDisplayList::begin_sealed_safety()` rejects `blur_px > 0` or foreground `alpha < 255` fail-closed. `THEME_SCRIM_MIN_BPS` meets APCA-W3 floors (`|Lc| >= 75` code, `>= 90` high contrast, `>= 9_200 bps` snapped to `10_000 bps`). `ShunyaDark` (true-black OLED `#000000`) and `HcDark`/`HcLight` force `OpaqueOccluded` (`alpha = 255`) without recreating the window.

### CUJ 5: Software Fallback Asserts Permanent `<= F1` Ceiling

* **Given:** `PrangriWorkbench` or `WebSurfaceHost` (`pn-web`) runs on a GPU backend.
* **When:** `GpuRecoveryController` exhausts `3` resets in `60 s` or `WebGpuFailoverMachine` encounters `2` `GPUDevice.lost` events.
* **Then:** The fallback path (`VulkanLavapipe`, `Warp`, `Cpu`, or `Canvas2dFallback`) asserts `FidelityClampMask::SOFTWARE_BACKEND`. Policy clamps active fidelity to `<= F1` opaque so stability timers never promote software rasterizers back to `F4`.

### CUJ 6: Track A Isolation, Wave 3 `.sn` Parity, and Zero-JS Portal

* **Given:** `../sharbh` keeps zero Cargo dependency on `./prangri/`, while Prangri builds pure-Rust crates, Wave 3 `.sn` modules, and `pn-site`.
* **When:** CI runs `cargo xtask morph check`, `cargo xtask gates check`, `cargo xtask abi check`, and `pn-site check --repo .`.
* **Then:** Rust, Wave 3 `.sn` C11 UBSan, and `pn-ffi` `DualVerify` match bit-for-bit across all `~25` curated conformance vectors. `srx-gui morph-probe --json` reports `ProbeHealth::Unsupported` (`<= F3` fail-closed). All `22` live gates pass, and `pn-site` passes with `0 B` JS, `0 B` WASM, valid ARIA markup, and byte-identical `nx.css`.

---

## Technical Plan (Architecture)

### 1. Crate Ownership and Acyclic Dependency Graph

Prangri adds **zero** new Cargo edges. `pn-core`, `pn-sbc`, and `pn-xtask` remain zero-dependency roots. `pn-seam` and `RingTelemetrySink` remain untouched.

```mermaid
flowchart TD
    Core["pn-core: fidelity policy, LUT, IR"]
    Sbc["pn-sbc: 22 themes, APCA test oracle"]
    Render["pn-render: VRR pacer, compositor"]
    Plat["pn-platform: GpuRecoveryController"]
    Widgets["pn-widgets: FidelityControl, Safety"]
    Web["pn-web: Canvas2D, WebGPU F2-F3"]
    Shell["pn-shell: Workbench, probe, 22 gates"]
    Ffi["pn-ffi: Wave 3 .sn C11 DualVerify"]
    Xtask["pn-xtask: morph check/probe (0 dep)"]
    Site["pn-site: Layer A 0 B JS showcase"]

    Core --> Render
    Sbc --> Render
    Core --> Plat
    Sbc --> Plat
    Core --> Widgets
    Sbc --> Widgets
    Core --> Web
    Render --> Web
    Render --> Shell
    Plat --> Shell
    Widgets --> Shell
    Web --> Shell
    Core -.-> Ffi
    Render -.-> Ffi
    Xtask -.-> Shell
    Xtask -.-> Ffi
    Shell -.-> Site
```

| Crate / Package | Role in Phase-A Adaptive Fidelity | Dependency Rule |
| :--- | :--- | :--- |
| `pn-core` | Owns `pn_core::fidelity` (policy kernel, `64 B` tumbling histogram, `44 B` `THEME_SCRIM_MIN_BPS`, inline `10`-entry transition ring, `ShaderPassId` enum), `A11yRole::Slider`, and `SrxDisplayList::begin_sealed_safety()`. | Zero external or internal deps. |
| `pn-sbc` | Retains private `srgb_channel_to_linear` and public `apca_lc` / `allows_elevation_shadow()` for `#[cfg(test)]` `44`-state oracle checks; clamped to `F0..=F1`. | Zero external or internal deps. |
| `pn-seam` | Unchanged (`UiIntent` and `wave3/pn_seam` `8 B` `IntentItem_t` stay frozen). | Unchanged (`pn-sbc` only). |
| `pn-render` | Replaces `PacingMode::Interactive120Hz` with `InteractiveNative(RefreshRate)` using nanosecond math; exposes `WebGpuFailoverMachine` `SOFTWARE_BACKEND` clamp helper. | Unchanged (`pn-core`, `pn-sbc`). |
| `pn-platform` | Exposes `GpuRecoveryController::software_fallback_clamp_mask()`; leaves `ui-state.v1.json` untouched (`VER-SURF-29`). | Unchanged (`pn-core`, `pn-sbc`). |
| `pn-widgets` | Removes blurred `ShadowRect` from `SafetyCapsuleCard::paint`; adds `FidelityControlWidget` (`A11yRole::Slider`) reusing `DensityProfile`. | Unchanged (`pn-core`, `pn-layout`, `pn-sbc`). |
| `pn-web` | Caps WebGPU at `F2..=F3` scrim-only (`Target <= 8 KiB` WGSL, zero `@compute`) and `Canvas2dFallback` at `F0..=F1`. | Unchanged (`pn-core`, `pn-layout`, `pn-render`). |
| `pn-shell` | Wires `FidelityPolicyKernel`, host methods (`set_fidelity_mode`, `apply_external_pressure`), `FidelityPopover`, `srx-gui morph-probe --json` (reusing `push_json_escaped`), and `2` consolidated live gates (`G17`, `G18`). | Unchanged (all `9` runtime crates). |
| `wave3/pn_core`, `wave3/pn_render`, `pn-ffi` | Adds `fidelity.sn`, fixes `pacer.sn` via shared `pacer_deadline_core`, adds `16 B` `srx_pacer__NativeFramePacerState_t`, updates `sn.lock`, `abi_parity.rs`, and `DualVerify`. | Preserves `10`-package Wave 3 layout. |
| `pn-xtask` | Adds zero-dep `cargo xtask morph check` and `morph probe --json` via `Command`; updates `EXPECTED_LIVE_GATES` (`20` to `22`). | Zero deps (unchanged). |
| `pn-site` | Fixes `/showcase/` detached `role="radiogroup"`, finite `F4` CSS settle (`tokens.css:1170`), `routes.rs:1332`, `showcase.rs`, and `F2`–`F4` proof PNGs (`Target <= 102,400 B`). | `0 B` JS/WASM; byte-identical `nx.css`. |

### 2. Six-Tier Fidelity Model and Pure-Data Policy Kernel (`pn-core::morph`)

| Tier | Name | Visual & Optical Posture | Allowed Surfaces |
| :---: | :--- | :--- | :--- |
| `F0` | `Plain` | Monospace wireframe, `0 px` corners, `0` shadows, `0` motion (`0%`, `0 bps`). | All surfaces (SSH / headless / SBC). |
| `F1` | `Solid` | Static flat opaque panels, `0` blur, `0` shadows, `0` motion (`20%`, `2_000 bps`). | SBC (`pn-sbc`), all software fallbacks (`SOFTWARE_BACKEND`). |
| `F2` | `Flat` | Sharp flat panels, crisp borders, `0` blur, `0` shadows (`40%`, `4_000 bps`). | Desktop GPU, WebGPU, Mobile, Tablet, TV (`2 Hz`). |
| `F3` | `Balanced` | Subtle elevation shadows (non-safety overlays on allowed themes), APCA `ContrastScrim`, `150 ms` motion (`60%`, `6_000 bps`). | Desktop GPU, WebGPU (scrim-only), Mobile, Tablet. |
| `F4` | `Layered` | Display-P3 materials and native OS vibrancy (`<= 144 Hz`) or `Opaque` Direct-to-Display (`> 144 Hz`), `250 ms` motion (`80%`, `8_000 bps`). | Desktop Hardware GPU (`AC`, nominal thermal/RAM). |
| `F5` | `Optical` | Phase-B audited `DualKawaseModalBlurQuarterRes` (`APCA Lc >= 75`, 1-strike breaker), HDR/EDR specular optics, `300 ms` motion (`100%`, `10_000 bps`). | Desktop Hardware GPU (`AC`, nominal thermal/RAM, live probes). |

* **Typed units and domain-neutral clamps:** Wrap millihertz in `RefreshRate` (`[1_000..=1_000_000]`, `0` defaults to `60_000 mHz`) and basis points in `Bps(u16)` (`[0..=10_000]`). Use `#[repr(transparent)] pub struct FidelityClampMask(u16)` for universal physical and accessibility clamps (reserving `SHADER_BREAKER`, `VRAM_PRESSURE`, and `SOFTWARE_BACKEND` hook bits) plus opaque `HostPolicyCeiling { max_tier, domain_id, reason_code }` for host-defined rules. Exact bit positions, per-bit ceilings, and threshold constants live in `specs/morph.md`.
* **Single `750 ms` tumbling histogram (`64 B` POD):** Replace `../sharbh`'s unbounded `VecDeque` with one fixed `750 ms` tumbling window holding `32` budget-relative `u16` bins. Each frame updates one bin in `O(1)`. On window close, branch-free `O(32)` scan extracts `p95`, updates `ewma_p95_us` (initializing directly on the first window to remove `../sharbh`'s `4x` attenuation), and resets the bins. Backward timestamps clamp `dt_ms = 0`.
* **Analytical event-time hysteresis (`0 Hz` safe):** Separate lazy `quiescent_wall_ms` cooldown (advances on wake from `Dormant0Hz` with zero timers) from `clean_active_ms` and `clean_active_frames` (`>= 5_000 ms` and `>= 30` active frames to step up). Downward safety, thermal, or pressure demotions bypass the `350 ms` rate limit (`0 ms`). Only `FRAME_BUDGET` oscillation advances the `30 s -> 120 s -> 600 s -> session-latched` backoff; transient `HostPolicyCeiling` preemption uses cooldown only.
* **Inline transition ring and backdrop split:** Store `[FidelityTransitionRecord; 10]` and `FidelityStartupVerdict` inline inside `FidelityPolicyKernel` (zero heap, `.sn`-self-contained). Separate `LatchedBackdropCap` (window creation; `Auto` latches `Opaque` above `144 Hz`) from `EffectiveBackdropPresentation` (`TranslucentWithScrim` or `OpaqueOccluded`). `F0`–`F2`, `ShunyaDark`, `HcDark`, `HcLight`, `REDUCED_TRANSPARENCY`, or active refresh `> 144 Hz` force `OpaqueOccluded` (`alpha = 255`) without recreating the window.

### 3. Uncapped Display-Native VRR Pacer and Fail-Closed `SealedSafety`

* **VRR pacing (`pn-render::pacer`):** `PacingMode::InteractiveNative(RefreshRate)` computes `interval_ns = 1_000_000_000_000u64 / u64::from(rate.millihertz())` (non-zero divisor for `@no_trap` `.sn`) and exposes `interval_us()`. `Stream15Hz`, `TvWallboard2Hz`, and `Dormant0Hz` (`idle_timers() == 0`) remain intact. Both Rust `pacer.rs` and Wave 3 `pacer.sn` guard backward clocks (`now < last` returns `Some(now)` when dirty, `None` when clean).
* **One-way `SealedSafety` cursor (`pn-core::display_list`):** Keep `DisplayOp` closed at `10` primitives and `RenderBand` at `3` bands (`Chrome = 0`, `GlyphGrid = 1`, `Overlay = 2`). Add `begin_sealed_safety()` (recording `safety_seal_start: Option<usize>`) and `DisplayListError::SealedSafetyViolation`. Once active, `push` rejects `blur_px > 0` and translucent foregrounds (`alpha < 255`, permitting transparent `GlyphSlab.bg_argb` over an opaque `FillRect`). Non-safety overlays (`CommandPalette`, `FidelityPopover`, `Tooltip`) emit before `begin_sealed_safety()` and retain theme-allowed elevation shadows. Remove `ShadowRect` from `SafetyCapsuleCard::paint` (`crates/pn-widgets/src/safety.rs:107-L128`) and `workbench.rs:1099-L1107`.
* **Static APCA-verified scrim table (`44 B`):** `pn-core::morph` stores `THEME_SCRIM_MIN_BPS: [u16; 22]`, precomputed for the `22` canonical themes against `#000000` and `#FFFFFF` in both linear light and `8`-bit sRGB blending (`max(alpha_linear, alpha_srgb)`, snapping `>= 9_200 bps` to `10_000 bps`). `#[cfg(test)]` verifies every entry against `pn-sbc::theme::apca_lc` (`|Lc| >= 75` code, `>= 90` HC). No APCA `powf(2.4)` math enters `.sn`.
* **Normative 3-rung fault order:** `specs/morph.md` reserves the 3-rung ladder (`Rung 1: ShaderCircuitBreaker F4 -> F3` -> `Rung 2: OffscreenTargets yield` -> `Rung 3: GpuRecoveryController / WebGpuFailoverMachine`). In Phase A, Rung 3 wires directly into `FidelityClampMask::SOFTWARE_BACKEND` (`<= F1`); Rungs 1 and 2 stay deferred until a live GPU backend exists.

### 4. Multi-Surface Ceilings, Portal Accessibility, Wave 3 ABI, and Conformance

| Surface | `TierRange` | Pacing | Optical / Resource Posture |
| :--- | :---: | :--- | :--- |
| SBC (`pn-sbc`) | `F0..=F1` | Tickless demand | `C8`/`RGB565`, `0` shadows/blur, `Target <= 32 MiB` `VmRSS`. |
| Mobile (host adapter) | `F1..=F3` | OS display link | Thermal/battery clamp, scrim-only, no desktop vibrancy. |
| Tablet (host adapter) | `F1..=F3` | OS display link | Thermal/battery clamp, scrim-only, compact/spacious density. |
| Desktop SW / Recovery | `F0..=F1` | `InteractiveNative` / `0 Hz` | `SOFTWARE_BACKEND` flat opaque (`SoftwareCompositor` / `Lavapipe` / `Warp`). |
| Desktop HW GPU | `F2..=F4` | `InteractiveNative` / `0 Hz` | Live stepping, `BackdropMode::Auto`, `Target <= 180 MiB` idle PSS. |
| Web (`pn-web`) | `F0..=F3` | Browser `rAF` / demand | WebGPU `F2..=F3` scrim-only (`Target <= 2.0 MiB` gzip, `Target <= 8 KiB` WGSL); `Canvas2dFallback` `F0..=F1`. |
| TV (`pn-core::tv`) | `F2..=F2` | `TvWallboard2Hz` | `5%` overscan, OLED shift, D-pad `>= 64 pt`, zero continuous glow. |

* **Accessibility & Portal (`pn-core::a11y`, `pn-site`):** Add only `A11yRole::Slider` in `pn-core::a11y` (deferring `A11yCommit` range/valuetext fields to `design/component-architecture.md` Wave 1). Map `FidelityPopover` onto `OverlayLayer::ContextMenu = 2` (preserving `SafetyModal = 4`). On `pn-site`, keep `nx.css` and `nx.rs` byte-identical across Trinity sites, render `/showcase/`'s `.showcase-bar` as `role="group"` (eliminating the duplicate detached `role="radiogroup"`), replace `tokens.css:1170`'s infinite `5.5 s` `orbit-beam` with a finite settle pass (`Target <= 300 ms`), and update `routes.rs:1332` and `showcase.rs`.
* **Additive Wave 3 `.sn` ABI (`SRX_ABI_VERSION = 1u`):** Keep the `10`-package topology and `.srx/abi-golden.yaml` (`header_count: 20`, `10` Wave 2 + `10` Wave 3 headers) intact. Inside `wave3/pn_render/src/pacer.sn`, extract `pacer_deadline_core` to fix legacy `sn_pacer__pacer_next_deadline_us` in place and add `16 B` `srx_pacer__NativeFramePacerState_t` (`mode@0`, `has_last_present@1`, `refresh_mhz@4`, `last_present_ns@8`) plus `16 B` `srx_pacer__NativeDeadlineResult_t`. Inside `wave3/pn_core/src/fidelity.sn`, export fixed-POD `FidelityPolicyKernel` functions (`sn_fidelity__fidelity_engine_new`, `sn_fidelity__fidelity_theme_scrim_min_bps`, `sn_core_fidelity_verify`). Exact C11 struct layouts live in `specs/morph.md`.
* **Static Conformance & Consolidated Gates:** Check in `~25` curated deterministic vectors (covering `VER-SURF-72`–`77`: clamps, `1,000 Hz` histogram, first-window EWMA, clock regression, `0 Hz` idle, `44`-state APCA scrims, `SealedSafety`, `SOFTWARE_BACKEND`, and `pn-web` failover) verified by Rust tests, `pn_core_harness.c` (C11 UBSan), `pn-ffi` `DualVerify`, and `../sharbh` during Track A. Map `VER-SURF-72`–`77` into `2` live gates (`G17-adaptive-fidelity` and `G18-optical-safety`), raising `EXPECTED_LIVE_GATES` from `20` to `22` (preserving `9` free slots under `GateSuiteState`'s `31`-bit cap). `cargo xtask morph check` runs the suite; `srx-gui morph-probe --json` reuses `crates/pn-shell/src/gates.rs::push_json_escaped` and reports `ProbeHealth::Unsupported` (`Source: Headless/Simulated`).

| Gate ID | Covered Verification IDs | Invariant Verified |
| :--- | :--- | :--- |
| `G17-adaptive-fidelity` | `VER-SURF-72`, `73`, `74`, `76` | `~25` conformance vectors, `1–1,000 Hz` VRR + clock regression + `0 Hz` idle, `HostPolicyCeiling` without backoff, `SOFTWARE_BACKEND <= F1`, `A11yRole::Slider`. |
| `G18-optical-safety` | `VER-SURF-75`, `77` | `22`-theme / `44`-state `THEME_SCRIM_MIN_BPS` against APCA-W3, `SealedSafety` zero-blur (`SafetyCapsuleCard` + `workbench.rs`), `OpaqueOccluded`, `pn-web` failover, `pn-site` `0 B` JS. |

---

## Alternatives Considered

| Alternative | Trade-Off and Technical Reason Not Selected |
| :--- | :--- |
| **OS hardware probes & `[surface]` TOML policy inside `pn-*`** | Pulls unsafe FFI and Sharbh repository security rules into portable zero-dependency runtime crates. |
| **Policy state machine only (skip VRR, `SealedSafety`, surfaces)** | Leaves `120 Hz` cap, blurred `SafetyModal` overlays, and unwired `pn-web`/`pn-sbc` ceilings unresolved. |
| **Immediate Cargo path link from `../sharbh` to `./prangri/`** | Breaks `../sharbh` `ADR-0009` and `ADR-0021` Track A isolation while Track A ships on `gpui 0.3.x`. |
| **Phase-B GPU state machines (`optical.rs`, `breaker.rs`, `morph-bench`) now** | Adds unexercised shader/VRAM state machines and CPU-only benchmark noise before any live GPU backend exists. |
| **Add `pn-seam -> pn-core` edge and `UiIntent` pressure/yield variants** | Breaks `wave3/pn_seam`'s frozen `8 B` `IntentItem_t`, violates `agentic-ui-hardening.md:110`, and risks `QueueFull` drops. |
| **`512`-slot raw sample ring (`4,096 B` POD) & runtime Q16 APCA LUT** | Overflows at `1,000 Hz`, freezes `> 4 KiB` POD + sorting into ABI v1, and mismatches APCA-W3 `powf(2.4)`. |
| **Keep `../sharbh` symbol names (`MorphPolicyEngine`, `Zone 0..2`, `LlmYield`)** | Collides with `morph_workspace`, inverts `RenderBand 0..2` (`INV-GUI-08`), and leaks ADE nouns into `pn-*`. |
| **11th Wave 3 package, hardcoded `ADR-0010`, or `6` top-level live gates** | Modifies `10`-package `pn-ffi` lists, collides with `agentic-ui-hardening.md`/`component-architecture.md`, and consumes `6/11` remaining `GateSuiteState` bits. |
| **3-language custom TSV parser + `10,000`-step cross-repo RNG lockstep** | High maintenance across a temporary Track A bridge with poor failure locality compared to `~25` curated vectors. |

---

## Risks and Mitigations

| Risk | Impact | Mitigation |
| :--- | :--- | :--- |
| **Track A dual-repo drift (`../sharbh` vs `prangri`)** | Divergence before Track B cutover. | Share `~25` deterministic vectors (identical SHA-256) verified in both repos until Track B deletes `srx-kit::morph`. |
| **Sibling `Proposed` design collisions** | Merge conflicts on `workbench.rs`, `safety.rs`, `ADR-0010`, `PN-F-033+`. | Keep `pn-seam`/`RingTelemetrySink`/`A11yCommit` untouched, assign ADR/`PN-F-*` sequentially at merge time, and sequence with `agentic-ui-hardening.md`. |
| **Histogram `p95` quantization error** | Slight over- or under-estimation of frame time. | Round each bin to its upper bound (fail-closed) and validate across `1–1,000 Hz` synthetic traces in unit tests. |
| **`GateSuiteState` `31`-bit `U32` ceiling** | Exhaustion of Wave 3 gate mask. | Consolidate `VER-SURF-72`–`77` into `2` live gates (`20` to `22`), leaving `9` free slots. |
| **Trinity `nx.css` / `nx.rs` drift** | Breaks byte-identity across `sharbh`/`shulni`/`prangri` sites. | Restrict `pn-site` edits to `tokens.css:1170`, `routes.rs`, `showcase.rs`, and `proofs.rs`; keep `nx.css`/`nx.rs` untouched. |
| **Uncalibrated Phase-0 GPU VRAM budgets** | Speculative `F4` offscreen limits. | Defer GPU `OffscreenTargets` and `ShaderCircuitBreaker` until real Metal/Vulkan/DX11 measurements land. |

---

## Non-Functional Requirements

* **Security:** `SrxDisplayList::begin_sealed_safety()` enforces `blur_px == 0` and foreground `alpha == 255` (`INV-GUI-08`). `PrangriWorkbench` scrubs diagnostic strings through `scrub_k_inv_12` before recording telemetry. Renderer crates contain zero parsers; `srx-gui morph-probe --json` reuses `push_json_escaped` (RFC 8259 C0 `< 0x20`). `pn-site` standard routes stay `0 B` JS and `0 B` WASM.
* **Performance and Memory (`Target` until measured on named hardware):** `pn-sbc` stays `Target <= 32 MiB` `VmRSS`. Desktop `pn-shell` stays `Target <= 180 MiB` idle PSS (`Target <= 250 MiB` `VmRSS` at `1440p`, `Target <= 320 MiB` active PSS). `pn-web` stays `Target <= 2.0 MiB` gzip and `Target <= 8 KiB` WGSL. `FidelityPolicyKernel` uses `64 B` histogram + `44 B` scrim table (`0` per-frame heap allocations). Idle pacing stays `0 Hz` (`idle_timers() == 0`, `W1`); keystroke isolation keeps `dirty_panes == 1` (`W2`); `50` layout switches leak `0` observers (`W4`).
* **Compatibility and Rollback:** `ui-state.v1.json` stays unchanged (`VER-SURF-29`). `SRX_ABI_VERSION = 1u` stays strictly additive (`16 B` `srx_pacer__FramePacerState_t` preserved; `16 B` `srx_pacer__NativeFramePacerState_t` additive). Rollback between Rust and Wave 3 `.sn` stays within `1` process restart (`P-06`). Duplicate Rust policy bodies retire only after `DualVerify` soak passes (`ADR-0004`).

---

## Future Improvements

* **Live OS Hardware Probes (`pn-ffi` OS leaves):** Replace `ProbeHealth::Unsupported` defaults with macOS, Windows, and Linux display/GPU/thermal probes when OS leaves land.
* **Phase-B GPU Shader & Offscreen Pipeline:** Add `OpticalFramePlan`, `ShaderCircuitBreaker`, `OffscreenTargets` (`1/4` linear `W/4 x H/4` targets), and GPU `morph-bench` (with `/usr/bin/time -l` peak RSS on macOS) once a live GPU backend exists.
* **Wave 3 Rust Oracle Retirement:** Delete duplicate Rust `FidelityPolicyKernel` and `FramePacer` bodies after `pn-wave3-soak` clears all live gates (`ADR-0004`; `SN-PREREQ-1..3` is already closed per `specs/abi.md:54`).

---

## Detailed Implementation Plan

### Target Files to Create or Modify

Paths are relative to the `SharbhDev/prangri` repository root in buildable stage order (`Stage 1` through `Stage 4`). Each entry states scope, concrete edits, and rationale without implementation code.

#### Stage 1 — Pure-Rust Policy Kernel, VRR Pacer, `SealedSafety`, and Static Vectors (Buildable Checkpoint)

1. `crates/pn-core/src/fidelity.rs` (`Create`) and `crates/pn-core/src/lib.rs` (`Modify`)
   * **Scope:** Zero-dependency `#![forbid(unsafe_code)]` adaptive fidelity kernel.
   * **Rationale & Changes:**
     * Define `FidelityProfile`, `TierRange`, `RefreshRate`, `Bps`, `FidelityMode`, `#[repr(transparent)] FidelityClampMask(u16)`, `HostPolicyCeiling`, `BackdropMode`, `LatchedBackdropCap`, `EffectiveBackdropPresentation`, `ProbeHealth`, `ProbeHealthMap`, `GpuAdapterKind`, `PowerSource`, `ThermalLevel`, `RemoteKind`, `ShaderPassId`, `HostCapabilitySnapshot`, `ExternalPressureEvent`, `FidelityControlState`, `EffectIntent`, `FidelityTransitionRecord`, and `FidelityStartupVerdict`.
     * Add `THEME_SCRIM_MIN_BPS: [u16; 22]` precomputed for all `22` themes (`>= 9_200 bps` snapped to `10_000 bps`).
     * Implement `FidelityPolicyKernel` with a `32`-bin `750 ms` tumbling `u16` histogram (`64 B` POD), direct first-window EWMA initialization, clock-regression guard, analytical event-time hysteresis, `HostPolicyCeiling` separation from oscillation backoff, and inline `[FidelityTransitionRecord; 10]`.
     * Export `pub mod fidelity` in `crates/pn-core/src/lib.rs`.
2. `crates/pn-core/src/display_list.rs` (`Modify`) and `crates/pn-core/src/a11y.rs` (`Modify`)
   * **Scope:** Fail-closed `SealedSafety` cursor and slider accessibility role.
   * **Rationale & Changes:**
     * Add `safety_seal_start: Option<usize>`, `begin_sealed_safety()`, and `DisplayListError::SealedSafetyViolation` to `SrxDisplayList`.
     * Enforce `blur_px == 0` and foreground `alpha == 255` on all ops pushed after `begin_sealed_safety()` while keeping `DisplayOp` at `10` variants and `RenderBand` at `3` bands.
     * Add `A11yRole::Slider` to `crates/pn-core/src/a11y.rs` without altering `A11yCommit`.
3. `crates/pn-sbc/src/theme.rs` (`Modify`)
   * **Scope:** `44`-state APCA-W3 oracle test.
   * **Rationale & Changes:** Add a `#[cfg(test)]` verification test proving every entry in `THEME_SCRIM_MIN_BPS` meets `apca_lc` (`|Lc| >= 75` code, `>= 90` HC) in both linear light and `8`-bit sRGB blending without widening public `pn-sbc` APIs.
4. `crates/pn-render/src/pacer.rs` (`Modify`), `crates/pn-render/src/failover.rs` (`Modify`), `crates/pn-platform/src/recovery.rs` (`Modify`), `crates/pn-shell/src/workbench.rs` (`Modify`), `crates/pn-ffi/tests/dual_run_parity.rs` (`Modify`), and `crates/pn-ffi/tests/wave3_dual_run_parity.rs` (`Modify`)
   * **Scope:** Uncapped VRR `FramePacer` and compile-safe caller migration.
   * **Rationale & Changes:**
     * Replace `PacingMode::Interactive120Hz` with `PacingMode::InteractiveNative(RefreshRate)` using nanosecond intervals (`1_000_000_000_000u64 / millihertz`), preserving `interval_us()`, `idle_timers() == 0`, and clock-regression protection.
     * Update all existing `Interactive120Hz` callers (`workbench.rs:212`, `dual_run_parity.rs:213`, `wave3_dual_run_parity.rs:1255`) in Stage 1 so the workspace and `pn-ffi` compile cleanly.
     * Add `software_fallback_clamp_mask() -> FidelityClampMask` to `GpuRecoveryController` (`recovery.rs`) and `WebGpuFailoverMachine` (`failover.rs`), returning `SOFTWARE_BACKEND` when software fallback activates.
5. `crates/pn-widgets/src/safety.rs` (`Modify`), `crates/pn-widgets/src/fidelity.rs` (`Create`), and `crates/pn-widgets/src/lib.rs` (`Modify`)
   * **Scope:** Zero-blur `SafetyCapsuleCard` and `FidelityControlWidget`.
   * **Rationale & Changes:**
     * Remove blurred `DisplayOp::ShadowRect` emission from `SafetyCapsuleCard::paint` (`safety.rs:107-L128`) so `SafetyModal` passes `begin_sealed_safety()` across all `22` themes.
     * Create `FidelityControlWidget` implementing `A11yNodeSpec` (`A11yRole::Slider`) and reusing `DensityProfile` from `crates/pn-widgets/src/thread.rs`.
     * Export `fidelity` in `crates/pn-widgets/src/lib.rs`.
6. `crates/pn-web/src/host.rs` (`Modify`) and `.srx/morph-vectors-v1.txt` (`Create`)
   * **Scope:** `pn-web` tier ceilings and curated conformance vectors.
   * **Rationale & Changes:**
     * Clamp `WebSurfaceHost` to `F2..=F3` scrim-only on WebGPU (`Target <= 8 KiB` WGSL, zero `@compute`) and `F0..=F1` on `Canvas2dFallback`.
     * Check in `~25` curated static conformance vectors at `.srx/morph-vectors-v1.txt` (`REUSE.toml` covers `.srx/**`) verifying `VER-SURF-72`–`77` boundaries.

#### Stage 2 — Workbench Wiring, Headless Probe CLI, `22` Live Gates, and `xtask morph`

7. `crates/pn-shell/src/workbench.rs` (`Modify`)
   * **Scope:** Integrated `PrangriWorkbench` host methods and `SealedSafety` rendering.
   * **Rationale & Changes:**
     * Embed `FidelityPolicyKernel` and `FidelityControlState` inside `PrangriWorkbench`.
     * Add `set_fidelity_mode` and `apply_external_pressure` host methods (zero `pn-seam` changes).
     * Derive `HIGH_CONTRAST` and `TRUE_BLACK_OLED` from `self.theme`.
     * Remove blurred `ShadowRect` on `OverlayLayer::SafetyModal` (`L1099-L1107`) and invoke `begin_sealed_safety()` before emitting `SafetyModal` ops.
     * Map `FidelityPopover` onto `OverlayLayer::ContextMenu = 2` and record `K-INV-12`-scrubbed transition summaries to `RingTelemetrySink`.
8. `crates/pn-shell/src/bin/srx-gui.rs` (`Modify`)
   * **Scope:** Headless CLI probe and legacy fixture text cleanup.
   * **Rationale & Changes:**
     * Add `srx-gui morph-probe --json` reusing `crates/pn-shell/src/gates.rs::push_json_escaped`, reporting `ProbeHealth::Unsupported`, `<= F3` fail-closed, and `"source": "headless-simulated"`.
     * Replace legacy `pg-*` text at `L405` with `pn-*` and update `20/20` at `L414` to `22/22`.
9. `crates/pn-shell/src/gates.rs` (`Modify`), `.srx/gates.yaml` (`Modify`), `crates/pn-xtask/src/gates.rs` (`Modify`), and `README.md` (`Modify` by running `cargo xtask docs sync`)
   * **Scope:** Two consolidated live gates (`G17-adaptive-fidelity`, `G18-optical-safety`) and inventory sync.
   * **Rationale & Changes:**
     * Add `G17-adaptive-fidelity` (`VER-SURF-72`, `73`, `74`, `76`) and `G18-optical-safety` (`VER-SURF-75`, `77`) to `crates/pn-shell/src/gates.rs` and `.srx/gates.yaml`.
     * Increase `EXPECTED_LIVE_GATES` from `20` to `22` in `crates/pn-xtask/src/gates.rs` and run `cargo xtask docs sync` in Stage 2 so `README.md` inventory checks stay green.
10. `crates/pn-xtask/src/morph.rs` (`Create`), `crates/pn-xtask/src/main.rs` (`Modify`), and `crates/pn-xtask/src/lib.rs` (`Modify`)
    * **Scope:** Zero-dependency `cargo xtask morph <check|probe>` orchestrator.
    * **Rationale & Changes:**
      * Keep `crates/pn-xtask/Cargo.toml` at zero dependencies.
      * Run `cargo test`, `srx-gui morph-probe --json`, strict C11 UBSan compilation (`-ffp-contract=off`), and `pn-ffi --features link-wave3` (when the environment sets `SRX_SN_BIN` or `--with-shulni` is passed) through `Command`.

#### Stage 3 — Additive Wave 3 Shulni (`.sn`) Parity, `sn.lock`, `abi_parity.rs`, and `DualVerify`

11. `wave3/pn_core/src/fidelity.sn` (`Create`), `wave3/pn_core/src/lib.sn` (`Modify`), `wave3/pn_core/abi/pn_core.h` (`Modify`), `wave3/pn_core/sn.lock` (`Modify`), and `wave3/pn_core/pn_core_harness.c` (`Modify`)
    * **Scope:** Wave 3 `.sn` fidelity policy module inside existing `wave3/pn_core`.
    * **Rationale & Changes:**
      * Implement `@no_trap` fixed-POD `srx_fidelity__PolicyEngineState_t` (`64 B` histogram + inline `10`-entry ring), `sn_fidelity__step`, `sn_fidelity__theme_scrim_min_bps` (`44 B` static table), and `sn_fidelity__verify`.
      * Regenerate `wave3/pn_core/sn.lock` and `abi/pn_core.h` (`SRX_ABI_VERSION = 1u` with `_Static_assert` on sizes and offsets) and verify all `~25` vectors in `pn_core_harness.c` under C11 UBSan.
12. `wave3/pn_render/src/pacer.sn` (`Modify`), `wave3/pn_render/src/lib.sn` (`Modify`), `wave3/pn_render/abi/pn_render.h` (`Modify`), `wave3/pn_render/sn.lock` (`Modify`), and `wave3/pn_render/pn_render_harness.c` (`Modify`)
    * **Scope:** Shared clock-regression-safe core and additive `16 B` VRR pacer.
    * **Rationale & Changes:**
      * Extract `pacer_deadline_core` in `pacer.sn` so legacy `sn_pacer__pacer_next_deadline_us` gains the clock-regression guard with zero ABI break.
      * Add `16 B` `srx_pacer__NativeFramePacerState_t` (`mode@0`, `has_last_present@1`, `refresh_mhz@4`, `last_present_ns@8`), `16 B` `srx_pacer__NativeDeadlineResult_t`, and `sn_pacer__native_*` exports.
      * Regenerate `wave3/pn_render/sn.lock` and verify under C11 UBSan in `pn_render_harness.c`.
13. `wave3/pn_shell/src/gates.sn` (`Modify`), `wave3/pn_shell/sn.lock` (`Modify`), `wave3/pn_shell/pn_shell_harness.c` (`Modify`), and `crates/pn-ffi/src/bin/pn_wave3_soak.rs` (`Modify`)
    * **Scope:** Wave 3 gate-count parity (`20` to `22`).
    * **Rationale & Changes:** Update `TOTAL_PRANGRI_GATES` (`gates.sn:17`), `sn_gates__gate_suite_new(22u)` / `i < 22u` (`pn_shell_harness.c:41-42`), `pn_wave3_soak.rs:703-704` (`0..22u32`), and `wave3/pn_shell/sn.lock`.
14. `crates/pn-ffi/src/wave3.rs` (`Modify`), `crates/pn-ffi/tests/abi_parity.rs` (`Modify`), `crates/pn-ffi/tests/wave3_dual_run_parity.rs` (`Modify`), and `.srx/abi-golden.yaml` (`Modify` by running `cargo xtask abi sync`)
    * **Scope:** `pn-ffi` ABI mirrors, layout checks, and `DualVerify` parity.
    * **Rationale & Changes:**
      * Register all new Wave 3 structs in `wave3_rust_layouts()` (`crates/pn-ffi/tests/abi_parity.rs:2508-2571`) and `crates/pn-ffi/src/wave3.rs`.
      * Update `gate_suite_new(22)` / `0..22u32` (`wave3_dual_run_parity.rs:2698-2703`) and add `DualVerify` tests asserting bit-exact POD equality across all `~25` vectors.
      * Run `cargo xtask abi sync` keeping `header_count: 20`.

#### Stage 4 — Zero-JS Portal, Sequential ADR, Normative Spec, Plan DAG, and Track A Sync

15. `crates/pn-site/src/prangri/routes.rs` (`Modify`), `crates/pn-site/assets/tokens.css` (`Modify`), `crates/pn-site/src/prangri/showcase.rs` (`Modify`), `crates/pn-site/src/prangri/proofs.rs` (`Modify`), and `design/portal.md` (`Modify`)
    * **Scope:** Layer A `0 B` JS portal fixes preserving byte-identical `nx.css`/`nx.rs`.
    * **Rationale & Changes:**
      * Render `/showcase/`'s `.showcase-bar` as `role="group"` (no duplicate detached `role="radiogroup"` and no duplicate `id`s) while leaving `nx.css` and `nx.rs` untouched.
      * Replace `animation: orbit-beam 5.5s linear infinite;` (`tokens.css:1170`) with a finite settle pass (`Target <= 300 ms`), and update `routes.rs:1332` and `showcase.rs` (`PacingMode::InteractiveNative`, canonical Prangri ownership, `Target` tags).
      * Add `proof-fidelity-f2.png`, `proof-fidelity-f3.png`, and `proof-fidelity-f4.png` (`Target <= 102,400 B` each) in `proofs.rs`, and update `design/portal.md:14,40` (`22` live gates, `11` proof specimens).
16. Next available `adr/NNNN-adaptive-fidelity.md` (`Create`), `adr/README.md` (`Modify`), `specs/morph.md` (`Create`), `specs/README.md` (`Modify`), `specs/abi.md` (`Modify`), `specs/renderer.md` (`Modify`), `specs/seam.md` (`Modify`), `features/freeze.md` (`Modify`), and `features/ledger.yaml` (`Modify`)
    * **Scope:** Sequential ADR, normative spec, and feature-freeze ledger.
    * **Rationale & Changes:**
      * Recorded as `ADR-0011` (`PN-F-037`, `e-pn10-adaptive-fidelity`) extending `ADR-0009` on `origin/main`.
      * Record amendments to `PN-F-005`, `PN-F-016`, `PN-F-018`, `PN-F-019`, and `PN-F-030` in `features/freeze.md` and `features/ledger.yaml`.
      * Create `specs/morph.md` containing exact `FidelityClampMask` bit positions, histogram thresholds, C11 POD layouts, normative 3-rung Phase-B fault order, and `.srx/morph-vectors-v1.txt` schema; cross-link from `specs/{README,abi,renderer,seam}.md`.
17. `plan/epics/e-pn-adaptive-fidelity.md` (`Create`), `plan/tasks/t-pn-fidelity-core.md` (`Create`), `plan/tasks/t-pn-fidelity-gates.md` (`Create`), `plan/tasks/t-pn-fidelity-wave3.md` (`Create`), `plan/README.md` (`Modify` by running `cargo xtask plan sync`), `README.md` (`Modify` by running `cargo xtask docs sync`), and `CHANGELOG.d/20261226-adaptive-fidelity-morph.md` (`Create`)
    * **Scope:** Plan DAG, root inventory, and `YYYYMMDD-<slug>.md` changelog fragment.
    * **Rationale & Changes:** Add acyclic TOML epic and tasks (keys `<= 34` characters), run `cargo xtask plan sync` and `cargo xtask docs sync`, and add the valid changelog fragment.
18. Separate `../sharbh` Track A follow-up PR (`../sharbh/crates/srx-kit/src/morph.rs`, `../sharbh/crates/srx-xtask/src/morph.rs`)
    * **Scope:** Zero-Cargo-dependency Track A parity bridge.
    * **Rationale & Changes:** Align first-window EWMA, clock-regression guard, single `750 ms` tumbling histogram, and `.srx/morph-vectors-v1.txt` SHA-256 verification in `../sharbh`; delete `srx-kit::morph` when Track B migrates to Prangri.

### Verification Plan

* **Formatting, Compilation, and `wasm32` Checks:**
  * `cargo fmt --all -- --check`.
  * `cargo check --workspace --all-targets`.
  * `cargo check --target wasm32-unknown-unknown -p pn-core -p pn-render -p pn-web`.
  * `cargo clippy --workspace --all-targets -- -D warnings`.
* **Pure-Rust Unit, Oracle, and Integration Tests:**
  * `cargo test --workspace` (verifies `RefreshRate` bounds and `0 -> 60_000 mHz`, inverted `TierRange`, `1–1,000 Hz` histogram without overflow, direct first-window EWMA, backward clock, `quiescent_wall_ms` wake, `0 ms` safety bypass, `HostPolicyCeiling` backoff immunity, `44`-state `THEME_SCRIM_MIN_BPS` against APCA-W3, `begin_sealed_safety()` zero-blur, `SOFTWARE_BACKEND <= F1`, `W1` `0 Hz` idle, `W2` `dirty_panes == 1`, `W4` `50`-switch zero-leak, and `pn-web` failover).
  * `cargo test --manifest-path crates/pn-xtask/Cargo.toml` and `cargo test --manifest-path crates/pn-site/Cargo.toml`.
  * `cargo run --bin srx-gui -- gates --json` (verifies that all `22` live gates pass).
* **Wave 3 Shulni (`.sn`) C11 UBSan and `pn-ffi` Parity:**
  * Run `sn-verify --strict-no-trap` on `wave3/pn_core`, `wave3/pn_render`, and `wave3/pn_shell`.
  * Compile `wave3/pn_core/pn_core_harness.c`, `wave3/pn_render/pn_render_harness.c`, and `wave3/pn_shell/pn_shell_harness.c` with `cc -std=c11 -pedantic-errors -Wall -Wextra -Werror -ffp-contract=off -fsanitize=undefined -fno-sanitize-recover=all` and run each binary.
  * `cargo test --manifest-path crates/pn-ffi/Cargo.toml` (verifies `abi_parity` layout assertions).
  * `cargo test --manifest-path crates/pn-ffi/Cargo.toml --features link-wave2` (verifies Wave 2 `dual_run_parity`).
  * `cargo test --manifest-path crates/pn-ffi/Cargo.toml --features link-wave3` (verifies Wave 3 `DualVerify` bit-exact POD equality across all `~25` vectors).
* **Adaptive Fidelity and Governance Gates:**
  * `cargo xtask morph check`.
  * `cargo xtask morph probe --json` (verifies `ProbeHealth::Unsupported`, `<= F3` fail-closed, and `"source": "headless-simulated"`).
  * `cargo xtask abi check`, `cargo xtask gates check`, `cargo xtask docs check`, `cargo xtask plan check`, `cargo xtask agents check`, `cargo xtask changelog check`, `cargo xtask sbom --check`, and `cargo xtask site check` (`pn-site check --repo .` verifying `0 B` JS, `0 B` WASM, zero broken links, valid DAG, and ASD-STE100 headers).
