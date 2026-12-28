# Changelog Fragment: `pn-kit` Six-Surface Export Session and Offline Consumer Gate

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `PnKitHost`, `KitSurface`, `KitWidgetSlot`, and `SurfaceDegradationMode` to `crates/pn-kit` for single-crate six-surface export.
* Add `SurfaceKind::default_safe_insets_px` (`>= 5%` overscan on `Tv10ft`), `to_surface_profile`, and `KitError::ThemePackInvalid`.
* Add runnable single-crate example `crates/pn-kit/examples/sharbh_six_surface_export.rs`.
* Add Slice C single-crate `pn-kit` offline consumer verification to `cargo xtask consumer check`.
