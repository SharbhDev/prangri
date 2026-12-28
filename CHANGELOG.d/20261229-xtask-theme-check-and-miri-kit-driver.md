**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `cargo xtask theme check` verifying zero drift between `brand/themes/prangri.toml`, `brand/tokens.toml`, and `pn_core::theme::{PRANGRI_DARK, PRANGRI_LIGHT, PRANGRI_METRICS}` with `PNT1` roundtrip verification.
* Add `cargo xtask theme check` to `.github/workflows/ci.yml` and `pn-ffi --features kit-driver,native-fonts --test kit_driver_contract` to `.github/workflows/miri.yml`.

### Changed

* Update `learn/cookbook-pn-kit.md` with `cargo xtask theme check`, `kit_driver_contract`, `set_surface_glyph_provider`, `unregister_theme`, and dormant timer polling guidance.
