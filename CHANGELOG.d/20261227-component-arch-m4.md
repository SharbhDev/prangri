**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `crates/pn-shell/src/showcase.rs` (`SHOWCASE_GOLDEN_HASHES`, `ShowcaseReport`, `ShowcaseSceneResult`, `run_showcase`) with five `320x180` covering-array scenes across `18/18` `WIDGET_CATALOG` entries.
* Add `srx-gui showcase [--verify] [--dump-ppm DIR] [--json]` with atomic nofollow binary `P6` PPM output.
* Add live gate `VER-SURF-68-component-catalog-showcase` verifying Tier 1 `48`-state token contrast, Tier 2 Band 2 sealing and two-tick `0 Hz` dormancy, and Tier 3 `const` FNV-1a golden hashes.

### Changed

* Bump `EXPECTED_LIVE_GATES` from `22` to `23` across `crates/pn-xtask/src/gates.rs`, `crates/pn-shell/src/gates.rs`, `crates/pn-shell/src/ref_catalog.rs`, `.srx/reference-facts.yaml`, and `crates/pn-shell/tests/shell_contract.rs`.
* Mark `t-pn09-m4-verification` and `e-pn09-component-architecture` done.
