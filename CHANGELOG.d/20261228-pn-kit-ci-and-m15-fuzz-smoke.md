**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Wire Epic `e-pn13` CI checks into `.github/workflows/ci.yml`: strict C11/C23 UBSan verification of `crates/pn-ffi/abi/pn_host.h`, `crates/pn-kit` `fmt`/`clippy`/`test`/`cargo-deny`, and `crates/pn-ffi --features native-fonts,surface-leaves` `clippy`/`test`/zero-`zbus` checks.
* Add `fuzz_smoke_m15_theme_pack_glyph_atlas_and_host_abi` in `crates/pn-ffi/tests/hostile_input_fuzz_smoke.rs` covering `ThemePackV1`, `GlyphAtlas`, `FfiFaultRing`, `host_abi`, and `theme_lut`.
