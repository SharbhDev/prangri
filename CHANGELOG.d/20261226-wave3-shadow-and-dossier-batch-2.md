**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `srx-sbc-shadow` and `srx-gui-shadow` dual-run host cutover examples, integration tests, and CI `SRX_CORE_BACKEND=dual` checks in `crates/pn-ffi` (`125f561`, `04086aa`).
* Add `design/wave3-oracle-retirement.md` specifying the gated `SBC_SLAB` vs. `DESKTOP_ARENA` retirement matrix, `100,000`-iteration soak baseline, and rollback protocol (`a447591`, `66da8a2`).
* Add Dossier Batch 2 Lineage D dossiers (`a2ui`, `json-render`, `hashbrown`, `divkit`, `mcp-apps`, `webmcp`), bringing the catalog to `28` dossiers (`Interop: 4`, `Supersede: 16`) (`6043168`).

### Changed

* Synchronize `design/landscape.md`, `design/prangri.md`, `design/roadmap.md`, `design/gtm.md`, `design/business.md`, `learn/manager.md`, `plan/tasks/`, and `README.md` to `28` dossiers, `22` live gates, `10` Wave 3 packages, and `23` SBOM packages (`0f28395`, `f1457ef`).

### Fixed

* Align `wave3/pn_diff/src/pixeldiff.sn` `diff_ratio_ppm` ceiling division, `wave3/pn_core/src/overlay.sn` `OverlayState::Minimized` flags (`592u` layout frozen), and `wave3/pn_platform/src/keymap.sn` `Alt+A` bindings with Rust oracles (`f7e2e37`, `73ed628`).
* Update `pn-wave3-soak` for `ADR-0008` `SafetyModal` guards and format Wave 3 `.sn` sources (`125c2b7`, `66da8a2`).
* Install pinned `srx-flow` in `.github/workflows/ci.yml` `xtask-check`, pin `pn-flagship` version `0.0.1` in `crates/pn-flagship-sys/Cargo.toml`, and fix `clippy::format_in_format_args` in `crates/pn-site/src/prangri/routes.rs` (`9ea7e9b`).
