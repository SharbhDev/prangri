**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Guard `Rom8x16Provider::rasterize_into` and `CachedGlyphProvider::rasterize_into` in `crates/pn-render` with `is_unsafe_ui_char_for_mode(ch, UnicodeTextMode::ContentBuffer)` so invalid scalars, controls, BiDi overrides, interlinear annotations, Unicode Tags, and non-VS16 Variation Selectors return `GlyphError::UnsupportedCodepoint` before cache insertion (`PN-ASSURE-03`).
* Re-export `pn_core::sanitize` `PN-ASSURE-03` symbols (`MAX_TAINT_ORIGIN_LABEL_BYTES`, `UnicodeTextMode`, `is_unsafe_ui_char`, `is_unsafe_ui_char_for_mode`, `sanitize_ui_text_for_mode`, `strip_unsafe_ui_chars`, `strip_unsafe_ui_chars_with_count`, and `validate_taint_origin_label`) from `crates/pn-kit/src/lib.rs`.
* Mark Phase `P1` (`PN-ASSURE-03`, `PN-ASSURE-06`) implemented in `design/assurance.md`.
