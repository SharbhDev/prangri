**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `TextArea`, `Combobox`, `SegmentedControl`, `TooltipPopover`, and `KpiStatCard` to `crates/pn-widgets` (`M3B` Batch 5).
* Add `crates/pn-widgets/tests/m3b_batch5_suite.rs` covering multi-line editing, folded combobox filtering, segmented tabs, clamped tooltip popovers, KPI sparkline clipping, Band 2 seal suppression, `0 B` SBC cell projection, and `scrub_k_inv_12`.
* Add `hostile_m3b_batch5_widgets_enforce_bounds_sanitization_and_seal` to `crates/pn-ffi/tests/hostile_input_fuzz_smoke.rs`.
* Add showcase scene `desktop-m3b-batch5` to `crates/pn-shell/src/showcase.rs` with a locked `const` FNV-1a hash.

### Changed

* Expand `WIDGET_CATALOG` in `crates/pn-widgets/src/catalog.rs` from `38` to `43` entries and update `crates/pn-kit/src/lib.rs` export test to `43`.
* Update `VER-SURF-68-component-catalog-showcase` threshold in `.srx/gates.yaml` from `38` to `43` entries.
* Extend `design/component-m3b-addendum.md` and `design/README.md` with Batch 5 widget specifications (`25` `M3B` widgets total).
