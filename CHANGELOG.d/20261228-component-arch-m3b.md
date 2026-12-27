**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `design/component-m3b-addendum.md` and register it in `design/README.md`.
* Add `ToggleControl` (`Checkbox`/`Switch`), `SelectControl`, `TreeView`, `StatusToastBar`, and `ThemeCvdPicker` to `crates/pn-widgets`.
* Add `crates/pn-widgets/tests/m3b_controls_suite.rs` covering keyboard navigation, Band 2 seal suppression, `DEG-SHADOW-FLAT`, tickless `0 Hz` expiry, cycle guards, and `0 B` SBC cell projection.
* Add showcase scene `desktop-m3b-controls` to `crates/pn-shell/src/showcase.rs` with a locked `const` FNV-1a hash.

### Changed

* Expand `WIDGET_CATALOG` in `crates/pn-widgets/src/catalog.rs` from `18` to `23` entries.
* Update `VER-SURF-68-component-catalog-showcase` threshold in `.srx/gates.yaml` from `18` to `23` entries.
