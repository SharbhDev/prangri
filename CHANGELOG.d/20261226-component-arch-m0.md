**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Accept `ADR-0010` locking the three-layer `pn-widgets` architecture, sealed Band 2 `PaintContext`, `DisplayListCellBackend`, and `pn-web` non-visual ARIA shadow mirror.
* Register `PN-F-034`, `PN-F-035`, and `PN-F-036` in `features/freeze.md` and `features/ledger.yaml`.
* Add epic `e-pn09-component-architecture` and tasks `t-pn09-m1-primitives` through `t-pn09-m4-verification` in `plan/`.
* Add ten component-architecture technical names to `.srx/ste-glossary.toml`.

### Changed

* Amend `design/renderer.md` §3 to note that `ADR-0010` supersedes interactive DOM chrome (`leptos`) on `pn-web`.
* Add the three-layer widget catalog row to `features/matrix.md`.
* Sync `plan/README.md` and `README.md` inventories for Milestone `M0`.
