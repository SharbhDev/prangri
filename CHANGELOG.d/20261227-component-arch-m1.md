**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `crates/pn-core/src/sanitize.rs` (`is_unsafe_ui_char`, `strip_unsafe_ui_chars`, `strip_unsafe_ui_chars_with_count`) and zero-dependency `crates/pn-core/src/event.rs` (`WidgetId`, `KeyModifiers`, `WidgetKey`, `PointerButton`, `ImeClauseRange`, `WidgetEvent`).
* Add pull-only `AriaMirrorNode`, `AriaMirrorSnapshot`, `AriaMirrorBuilder`, `A11yStateFlags`, and `A11yLivePoliteness` in `pn-core::a11y` and expand `A11yRole` from `9` to `17` variants.
* Add `OverlayPaintToken`, `OverlayDispatcher::{push_with_trigger, push_safety_modal_with_trigger, restore_target_for, has_active_unminimized_safety_modal, dismiss_with_restore, pop_protected_with_restore, resolve_safety_modal_with_restore, begin_band2_pass}`, and `SrxDisplayList::close_non_overlay_clips`.
* Add `DirtyReason`, five `SecurityCounters` fields, and dirty-source tracking methods on `RingTelemetrySink`.
* Add `LayoutTree::clear()` and `LayoutTree::compute_into()` retaining scratch buffers across frames.
* Add `KeyEvent::F6`, `ComponentTokens`, `C8Palette` slots `37..=52`, `srgb_to_oklab`, `delta_e_ok`, and `audit_all_component_tokens()`.
* Add `DisplayListCellBackend` in `crates/pn-render/src/cell_backend.rs` (`0 B` vector tiles, `DirtyGrid` output).
* Add `SoftwareCompositor::new_with_tile_budget`, `CompositorStats.tile_evictions`, and `O(1)` `shaped_run_index` lookup.
* Add five `crates/pn-widgets/src/primitives/` modules (`context`, `input`, `focus`, `text_edit`, `viewport`), `catalog.rs` (`WIDGET_CATALOG`), additive `desktop-vector-tiles` feature, and `tests/primitives_suite.rs`.

### Changed

* Guard `U+E0000..=U+E007F` Unicode Tag characters inside `crates/pn-seam/src/posture.rs` without adding a `pn-seam -> pn-core` edge.
* Update `brand/tokens.toml` with `fg_disabled`, `bg_selection`, and `C8` component bank indices (`37..=53`).
* Sync `crates/pn-ffi` `AccessKit` role mappings (`17` roles) and `KeyEvent::F6` parity arm.
* Mark `t-pn09-m1-primitives` done and `e-pn09-component-architecture` in progress.
