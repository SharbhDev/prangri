# Changelog Fragment: Opt-In `pn-ffi --features kit-driver` Host Adapters

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add opt-in `kit-driver` feature and `crates/pn-ffi/src/kit_driver.rs` (`OsLeafKitDriver`, `MobileKitDriver`, `TvKitDriver`) implementing `pn_kit::PnBackendDriver`.
* Add `set_glyph_buffer_str`, `set_clear_argb`, and `rgba_fnv1a64` helpers on `MobileSurfaceAdapter` and `TvSurfaceAdapter`.
* Add `crates/pn-ffi/tests/kit_driver_contract.rs` verifying circuit-breaker CPU fallback and six-surface theme hot-swaps through `PnKitHost`.
* Wire `kit-driver,native-fonts` Clippy and contract tests into CI.
