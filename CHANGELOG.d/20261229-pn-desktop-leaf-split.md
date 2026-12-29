**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

- Created standalone zero-`unsafe` `crates/pn-desktop` owning `DesktopHost`, `a11y_bridge`, `shaper`, `window`, and `crates/pn-desktop/deny.toml` (`t-pn14-pn-desktop-leaf`, `ADR-0016`).
- Added pointer-click hit-testing, focus updates, `PointerDown` routing (`route_pointer_click`), and `winit` mouse/key translation helpers to `pn-desktop`.
- Added contract tests in `crates/pn-desktop/tests/desktop_leaf_contract.rs` and wired `pn-desktop` into `.github/workflows/ci.yml`.

### Changed

- Refactored `crates/pn-ffi --features desktop-host` to depend optionally on `pn-desktop` and delegate `pn_ffi::desktop_host::DesktopHost` while keeping `pn-ffi` `default = []`.
- Updated `t-pn14-pn-desktop-leaf` to `done` and `e-pn14-desktop-preview` to `in_progress`.
