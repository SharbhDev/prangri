**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `GlyphAtlas::read_r8` and `CachedGlyphProvider` in `pn-render` (`<= 1 MiB` desktop atlas cache, `0 B` SBC pass-through).
* Add `SoftwareSurfaceDriver::set_glyph_provider` and re-export companion `pn-core`, `pn-layout`, `pn-render`, and `pn-sbc` types from `pn-kit` for single-crate consumption.
* Add desktop atlas cache-hit and `Sbc512MiB` `0 B` pass-through assertions in `kit_driver_contract`.

### Changed

* Wrap `NativeGlyphProvider` in `CachedGlyphProvider` inside `OsLeafKitDriver`, `MobileKitDriver`, and `TvKitDriver::enable_native_fonts` (`0` pages on `Sbc512MiB`).
* Update `sharbh_six_surface_export` and the offline Slice C consumer gate to import `FlexDirection` and `CachedGlyphProvider` solely from `pn-kit`.
