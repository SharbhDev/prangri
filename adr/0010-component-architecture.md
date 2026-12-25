# ADR-0010: Three-Layer Component Architecture and Single Visual Authority

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** `2026-12-26`
* **Scope:** `crates/pn-widgets` (`primitives`, `controls`, `composites`), `pn-core::sanitize`, sealed Band 2 `PaintContext`, `DisplayListCellBackend`, `pn-web` ARIA shadow mirror, `PN-F-034`–`PN-F-036`, and `e-pn09`.

## Context

`crates/pn-widgets` exports **9** widgets across **8** source modules. Five `wave3/pn_widgets` Shulni (`.sn`) modules mirror **6** of those widgets at `SRX_ABI_VERSION = 1u`. Existing widgets reset local `glyph_cursor = 0u32` values without a shared text buffer. The crate lacks shared headless interaction primitives, core controls, and explicit six-surface degradation rules.

`pn-sbc::SbcScene` renders `[Option<DirtyGrid>; 4]` directly and does not consume `SrxDisplayList`. On `pn-web`, `DOCUMENT_CSP` enforces `style-src 'self'`, which blocks inline geometry styles required by live interactive DOM chrome.

## Decision

1. **Organize `crates/pn-widgets` into three acyclic submodules:**
   * Partition code into `primitives/`, `controls/`, and `composites/` inside `crates/pn-widgets/src/`.
   * Preserve 100% of existing root `pub use` module and type re-exports.
   * Set `--no-default-features` as the `0 B` vector-tile SBC baseline (`Target`). Enable `desktop-vector-tiles` additively through `default`.
   * Use integer `u32`/`u64` handle IDs in Rust primitives. Reserve `#[repr(C)]` POD layouts for `wave3/pn_widgets/abi/pn_widgets.h`.

2. **Enforce single visual authority across all six surfaces:**
   * Emit all controls and widgets through the closed 10-primitive `SrxDisplayList`.
   * Supersede interactive DOM chrome (`leptos`) in [renderer.md](../design/renderer.md) §3 on `pn-web` with a non-visual `sr-only` ARIA shadow mirror and hidden IME `<textarea>` under `style-src 'self'`.
   * Add `Canvas2dBackend::set_glyph_buffer` and route non-glyph frames to `Canvas2dBackend` without latching `WebGpuFailoverMachine`.
   * Add `DisplayListCellBackend` inside `crates/pn-render` so `pn-sbc` stays zero-dependency while projecting `SrxDisplayList` onto `DirtyGrid` (`8x16` cells, `0 B` vector tiles `Target`).

3. **Seal Band 2 `SafetyModal` and unify text sanitization:**
   * Keep `PaintContext::list` private behind typed emission methods and require `OverlayPaintToken` from `OverlayDispatcher::begin_band2_pass` for Band 2 writes.
   * Reserve `BAND2_RESERVED_OPS = 512` and `BAND2_RESERVED_CLIPS = 4`. Auto-close lingering Band 0/1 clips before Band 2 writes.
   * Check `has_active_unminimized_safety_modal()` first in `EscPrecedence`, `HitMap` blocking, and `pn-web` `inert` so `Alt+A` unblocks input.
   * Enforce the lazy `300 ms` cooldown on `PointerDown`, `PointerUp`, and `Key` confirm with clock-regression re-anchoring.
   * Move `is_unsafe_ui_char` and `strip_unsafe_ui_chars` into `pn-core::sanitize`. Block `U+E0000..=U+E007F` in `pn-platform/src/clipboard.rs` and `pn-seam/src/posture.rs`.

4. **Extend tokens, feature freeze, and delivery plan (`M1`–`M4`):**
   * Allocate `C8Palette` slots `37..=44` (normal) and `45..=52` (CVD) for `ComponentTokens` and verify all `44` quantized states in `G13`.
   * Add `PN-F-034`, `PN-F-035`, and `PN-F-036` to [freeze.md](../features/freeze.md) and [ledger.yaml](../features/ledger.yaml).
   * Track Milestones `M1`–`M4` under [e-pn09-component-architecture](../plan/epics/e-pn09-component-architecture.md).

5. **Preserve crate graph and ABI boundaries:**
   * Keep `pn-seam` dependent only on `pn-sbc` (zero `pn-seam -> pn-core` edge).
   * Keep `wave3/pn_widgets` at `SRX_ABI_VERSION = 1u` and C11 `srx_intent__IntentItem_t` at 8 bytes.
   * Keep deferred external-agent IPC (`surface_id`, `epoch`, `A11yAction`, `ActionOrigin`) out of `M1`–`M2`.

## Consequences

* **Positive:** Multi-widget text composition, Band 2 sealing, SBC cell projection, and `pn-web` CSP compliance share one architecture.
* **Positive:** Additive Cargo features prevent workspace feature-unification leaks into SBC builds.
* **Trade-off:** Coarse static CSS grid classes align the hidden IME `<textarea>` on `pn-web` under `style-src 'self'`.
* **Trade-off:** Demand-driven `M3B` controls require per-widget addenda before coding starts.

## Cross-References

* [ADR Index](./README.md)
* [ADR-0005: Namespace and Governance](./0005-namespace-and-governance.md)
* [ADR-0008: Wave 3 Parity Scope](./0008-abi-parity-and-snapshot-replay.md)
* [ADR-0009: Morph Policy Integration](./0009-morph.md)
* [Component Architecture Design](../design/component-architecture.md)
* [Renderer Design](../design/renderer.md)
