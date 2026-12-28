# Changelog Fragment: `pn-kit` Canvas Theme Clear, Pluggable Driver, and Cookbook

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Add `SoftwareCompositor::set_clear_argb` and `clear_argb`, and update `SoftwareSurfaceDriver::set_theme` to update and clear the canvas background.

### Added

* Add `KitSurface::Custom`, `PnKitHost::register_driver`, `PnKitHost::surface_theme`, and `PnKitHost::render_context` in `crates/pn-kit/src/session.rs`.
* Add `learn/cookbook-pn-kit.md` and register it in `learn/README.md`.
