**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `pn_core::theme`, `pn_core::glyph`, `pn_render::sdf`, and `pn_render::rom_glyph` with `ADR-0014` (`DisplayOp` v2 border and radius fields).
* Add `pn_web::wire` (`DisplayListWireV1`, `PNW1`, `64 KiB` cap, border pre-insetting) for `/play/studio/` Desktop and Web DPR playback.
* Add deterministic `sbc`, `desktop`, and `web` surface showcase presets to `pn-shell` and `pn-site` proof PNGs (`<= 100 KiB`, `Target`).
* Add `studio_set_surface`, `studio_cmd_ptr`, and `studio_cmd_len` exports to `pn-island-sys` and `<select id="st-surf">` to `/play/studio/`.
* Add `plan/epics/e-pn12-design-system-substrate.md` and `t-pn12` task records.

### Changed

* Extend `G13-theme-44-state` to audit `audit_all_quantized_themes_apca()` and `pn_core::theme::audit_builtin_themes()`.
* Expand `verify_brand_token_parity` in `pn-site` to check every field of `PRANGRI_DARK`, `PRANGRI_LIGHT`, and `PRANGRI_METRICS`.
