**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `KitError::ProtectedBuiltin`, `HandleTable::iter`, and `HandleTable::drain_where` in `pn-kit`.
* Add defaulted `PnBackendDriver::set_glyph_provider`, `KitSurface::set_glyph_provider`, and `PnKitHost::{unregister_theme, set_surface_glyph_provider, next_timer_deadline_us, poll_due_timers, live_surface_count, live_theme_count, live_timer_count}`.
* Implement `PnBackendDriver::set_glyph_provider` on `OsLeafKitDriver`, `MobileKitDriver`, and `TvKitDriver` and assert `PnKitHost::set_surface_glyph_provider` in `kit_driver_contract`.

### Changed

* Update `sharbh_six_surface_export` to format `WIDGET_CATALOG.len()` dynamically and verify timer polling back to `0 Hz` dormant idle.
