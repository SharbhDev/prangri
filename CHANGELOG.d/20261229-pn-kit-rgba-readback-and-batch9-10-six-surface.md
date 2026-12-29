**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `KitSurface::rgba_surface` and `PnKitHost::{surface_rgba, surface_rgba_pixels, catalog_spec, widgets_on_surface}` in `pn-kit` with stale-handle rejection tests.
* Add `host_renders_m3b_batch9_to_10_widgets_across_six_surfaces_with_seal` verifying all 10 M3B Batch 9–10 widgets across six surfaces with Band 2 seal, `PNW1` wire validation, and `RGBA8` readback parity.

### Changed

* Update `sharbh_six_surface_export` and the offline Slice C consumer gate to check `catalog_spec`, `surface_rgba_pixels`, and dormant timer polling.
