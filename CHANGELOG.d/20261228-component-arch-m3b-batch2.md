**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `ProgressMeter`, `BreadcrumbTrail`, `AccordionGroup`, `DataTable`, and `DialogSheet` to `crates/pn-widgets` (`M3B` Batch 2).
* Add `crates/pn-widgets/tests/m3b_batch2_suite.rs` covering sparkline bounds, path folding, accordion modes, virtualized sorting, and Band 2 seal suppression.
* Add showcase scene `desktop-m3b-batch2` to `crates/pn-shell/src/showcase.rs` with a locked `const` FNV-1a hash.

### Changed

* Extend `design/component-m3b-addendum.md` and `design/README.md` with Batch 2 widget specifications (`10` `M3B` widgets total).
* Expand `WIDGET_CATALOG` in `crates/pn-widgets/src/catalog.rs` from `23` to `28` entries.
* Update `VER-SURF-68-component-catalog-showcase` threshold in `.srx/gates.yaml` from `23` to `28` entries.
