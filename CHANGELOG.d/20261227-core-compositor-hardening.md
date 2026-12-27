**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add zero-dependency `pn-core::text_fold` (`fold_char`, `folded_contains`) with `192 B` static tables, combining-mark stripping, `15` Latin ligatures, thorn, and Turkish `İ`/`ı`.
* Add `FocusModality` in `pn-core::event`, `focus_ring_visible` six-surface precedence helper in `pn-widgets::primitives::focus`, `OverlayError::GenerationOverflow`, `mount_generation`, `entry_at`, `write_render_order_indices`, `LocalEditGuard`, and `A11yCoalescer::validate_local_edit`.
* Add `RgbaSurface::fill_rect_opaque` and `blend_rect_translucent`, Stage A `SoftwareCompositor` fast paths (`band0_clears`, `flat_rect_fast_fills`, entry-point damage canonicalization), `set_glyph_buffer_str`, `glyph_buffer_mut`, and `srx-gui bench-compositor --json`.
* Add `CommandPaletteWidget::set_query_str` and `ActionList::matching_indices`.

### Changed

* Move `desktop-vector-tiles` feature ownership to `crates/pn-render` and set `default-features = false` on internal `pn-render` edges (`pn-diff`, `pn-web`, `pn-widgets` dev-deps, `pn-shell`).
* Pre-increment `StoredOverlay::next_order` from `0` so overlay mount generations start at `1`, and add `mount_generation: u64` to `AriaMirrorNode`.
* Upgrade `fuzzy_score` with Unicode folding while keeping pure-ASCII `wave3` scores bit-identical, and replace `clip_stack` `Vec` with a fixed stack array in `SoftwareCompositor`.
