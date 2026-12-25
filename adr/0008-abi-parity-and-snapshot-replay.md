# ADR-0008: `SBC_SLAB` Wave 3 Parity Scope, Guarded Overlay ABI, and Offline Snapshot Replay

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** `2026-12-26`
* **Scope:** `SRX_ABI_VERSION = 1u` additive overlay guards, `SBC_SLAB` retirement scope, `SRX_CORE_BACKEND`, UTF-8 `GlyphSlab` offsets, and lean `srx-gui dump-state` / `replay` (`PN-F-033`).

## Context

Phase 0 hardening (`19cff14`) guarded `OverlayDispatcher::pop()` and `OverlayDispatcher::dismiss(id)` in `pn-core` against `OverlayLayer::SafetyModal`, extended linear `scrub_k_inv_12`, and wired `SafetyCapsuleCard` rendering in `pn-shell`.

Three architecture gaps remained between the Rust oracle crates and the frozen Wave 3 C11 ABI (`SRX_ABI_VERSION = 1u`):

1. **Capacity mismatch:** Wave 3 packages allocate small fixed inline slabs (`SignalGraph64`, `CodeEditor128`, `OverlayStack32`), whereas desktop Rust crates support `10,000` signals and `50,000` editor lines.
2. **Environment-variable collision:** `specs/seam.md` defined `SRX_GUI_BACKEND=gpui|srx-sbc`, colliding with `crates/pn-ffi/src/rollback.rs` (`rust|shulni|dual`).
3. **Detached inspection gaps:** `wave3/pn_core/src/overlay.sn` lacked `overlay_pop_protected` and guarded `overlay_dismiss`, `DisplayOp::GlyphSlab` used character counts instead of UTF-8 byte offsets, and `srx-gui` lacked bounded offline state dump and replay commands.

## Decision

1. **Freeze `SRX_ABI_VERSION = 1u` layouts (minimal additive surface):**
   * Preserve all existing struct sizes and offsets: `srx_overlay__OverlayStack32_t = 592u`, `srx_intent__IntentItem_t = 8u`, `srx_res_* = 16u/24u` (scalar/`FrameSlice`), and `srx_res_tv__TvGrid16_tv__TvErr_t = 232u`.
   * Append `sn_overlay__overlay_pop_protected` and guard `sn_overlay__overlay_dismiss` against `OverlayLayer::SafetyModal` in `wave3/pn_core/src/overlay.sn` and `wave3/pn_core/abi/pn_core.h`.
   * Do not add `srx_diag_record_t` or parallel `_diag` C11 wrappers. Reconstruct bounds and capacity diagnostics caller-side inside `pn-ffi`.

2. **Scope Wave 3 parity and retirement to `SBC_SLAB`:**
   * Run `DualVerify` strictly from `pn-ffi` (`pn-wave3-soak`, `100_000` max iterations, `0` mismatches) on fixed `SBC_SLAB` limits: `IntentRing256`, `FrameSlab4096`, `ObserverTable64`, `SignalGraph64`, `OverlayStack32`, `TvGrid16`, `CodeEditor128`, `UnifiedDiff64`, and `Palette32`.
   * Keep `DESKTOP_ARENA` (`10,000` signals, `50,000` lines) Rust-authoritative until a later slab-backed ABI wave.
   * Rename the Wave 3 rollback selector in `crates/pn-ffi/src/rollback.rs` to `SRX_CORE_BACKEND=rust|shulni|dual`. Keep `SRX_GUI_BACKEND=gpui|srx-sbc` reserved for host UI shells.
   * Retire duplicate Rust submodule logic only after `DualVerify` passes `0` mismatches in a separate post-soak PR. Post-deletion rollback uses the prior release tag.

3. **Standardize UTF-8 byte offsets on `DisplayOp::GlyphSlab`:**
   * Convert `.chars().count()` offsets to validated UTF-8 byte offsets (`is_char_boundary`) across `pn-render`, `pn-shell`, and `pn-widgets`.
   * Expose read-only getters on `SoftwareCompositor` for `glyph_text`, `shaped_runs`, and `atlases`.

4. **Add lean offline `dump-state` and `replay` commands (`PN-F-033`):**
   * Implement `srx-gui dump-state` and `srx-gui replay --events` inside `pn-shell` with zero `pn-ffi` dependency.
   * Reuse `gates.rs::write_json_escaped`, `scrub_k_inv_12`, `pn-platform::state::JsonParser`, `read_regular_file_capped_nofollow`, and `write_atomic_nofollow`. Keep runtime renderer crates parser-free.
   * Emit `schema_version: 1`, `overlay_stack`, `modal_state`, `pane_rects`, `telemetry_ring`, `display_op_count`, a bounded scrubbed `display_ops` summary, and `truncation_reason`.
   * Enforce default caps: `max_bytes = 65_536`, `max_ops = 1_024`, `max_events = 1_024`, and `max_file_bytes = 262_144`.
   * Use exit codes: `0` pass, `1` I/O or runtime error, `2` schema error, `3` invariant violation, and `4` parity mismatch.

5. **Defer `ADR-0009` (scoped agent accessibility delivery):**
   * Defer `A11yNodeSnapshot`, `buffer_rev` CAS actions, `ExportAudience` allowlists, and `dispatch_a11y_action` until `srx` specifies concrete consumer intents.
   * Retain Phase 0 modal `A11yRole` (`ModalDialog`, `SafetyBanner`) and `A11yCommit` tracking in `pn-shell`.

## Consequences

* `SRX_GUI_BACKEND` and `SRX_CORE_BACKEND` hold disjoint, unambiguous enum domains across docs and code.
* Frozen `SRX_ABI_VERSION = 1u` structs avoid breaking ABI goldens while closing the Wave 3 `overlay_dismiss` bypass.
* `pn-ffi` stays zero-dependency standalone; `pn-core`, `pn-seam`, `pn-widgets`, and `pn-web` add zero new Cargo dependencies.
* Offline CI fixtures gain deterministic, secret-scrubbed JSON snapshots and replay without pulling a parser into runtime renderer crates.

## Cross-References

* [ADR Index](./README.md) | [ADR-0004](./0004-shulni-evolution.md) | [ADR-0005](./0005-namespace-and-governance.md)
* [ABI Spec](../specs/abi.md) | [Seam Spec](../specs/seam.md) | [Renderer Spec](../specs/renderer.md)
* [Agentic UI Hardening Design](../design/agentic-ui-hardening.md)
