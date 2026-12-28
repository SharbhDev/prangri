**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `bridge()` and `set_glyph_provider()` on `MobileSurfaceAdapter` and `TvSurfaceAdapter`, plus `set_glyph_provider()` and feature-gated `enable_native_fonts()` on `OsLeafKitDriver`, `MobileKitDriver`, and `TvKitDriver`.
* Add `kit_driver_contract` integration coverage for `NativeGlyphProvider` rasterization and `LEAF_GLYPH` circuit-breaker fallback to `Rom8x16Provider`.
* Publish the `/learn/cookbook-pn-kit/` route, canonical `/docs/learn` mapping, `/learn/` hub card, and `llms.txt` entry in `pn-site`.
