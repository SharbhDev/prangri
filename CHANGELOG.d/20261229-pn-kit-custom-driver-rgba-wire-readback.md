**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add defaulted `PnBackendDriver::rgba_surface` and `PnBackendDriver::wire_bytes` methods implemented by `SoftwareSurfaceDriver` and `WireSurfaceDriver`.
* Add `surface()` accessors on `MobileSurfaceAdapter`, `TvSurfaceAdapter`, and `OsLeafKitDriver` and implement `PnBackendDriver::rgba_surface` across all three `pn-ffi` `kit-driver` adapters.
* Add `host_custom_driver_exposes_rgba_and_wire_readback_uniformly` and `kit_driver_contract` readback assertions.

### Changed

* Delegate `KitSurface::{wire_bytes, rgba_surface, rgba_fnv1a64}` through `PnBackendDriver` for `KitSurface::Custom` hosts.

### Fixed

* Deduplicate `host_renders_m3b_batch9_to_10_widgets_across_six_surfaces_with_seal` in `crates/pn-kit/src/session.rs` while preserving ARIA uniqueness, Band 2 seal, and `RGBA8` readback assertions.
