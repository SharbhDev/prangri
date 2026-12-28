**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `NumericStepper`, `ChipGroup`, `ContextMenu`, `LogStreamViewer`, and `ShortcutHelpSheet` to `crates/pn-widgets` (`M3B` Batch 3).
* Add `crates/pn-widgets/tests/m3b_batch3_suite.rs` covering bounds clamping, separator skipping, `follow_tail` pause/resume, Band 2 seal suppression, `DEG-SHADOW-FLAT`, `0 B` SBC cell projection, and `scrub_k_inv_12`.
* Add showcase scene `desktop-m3b-batch3` to `crates/pn-shell/src/showcase.rs` with a locked `const` FNV-1a hash.

### Changed

* Extend `design/component-m3b-addendum.md` and `design/README.md` with Batch 3 widget specifications (`15` `M3B` widgets total).
* Expand `WIDGET_CATALOG` in `crates/pn-widgets/src/catalog.rs` from `28` to `33` entries.
* Update `VER-SURF-68-component-catalog-showcase` threshold in `.srx/gates.yaml` from `28` to `33` entries.
