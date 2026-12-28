<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-12b"
key = "t-pn12-s1-studio-gates"
kind = "task"
title = "Wire G13 builtin audit, showcase presets, DisplayListWireV1, and studio playback"
status = "done"
priority = "p1"
epic = "e-pn12-design-system-substrate"
depends_on = ["t-pn12-phase0-tokens-sdf"]

[ext]
milestone = "v0.2.0"
```

# Task: Phase-S1 `G13`, Showcase Presets, `DisplayListWireV1`, and Studio Playback

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Done
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Extend `G13-theme-44-state` to call `audit_all_quantized_themes_apca()` and `pn_core::theme::audit_builtin_themes()`.
* Add deterministic `sbc`, `desktop`, and `web` showcase presets in `pn-shell` and `--ppm-dir` in `srx-gui`.
* Implement bounded `DisplayListWireV1` (`PNW1`, `<= 64 KiB`, `Target`) in `pn-web::wire` with border pre-insetting.
* Add `/play/studio/` surface selector (`SBC`, `Desktop`, `Web`), `studio_set_surface`, `studio_cmd_ptr`, and `studio_cmd_len`.
* Expand `verify_brand_token_parity` to check all `PRANGRI_DARK`, `PRANGRI_LIGHT`, and `PRANGRI_METRICS` fields.
* Emit compressed showcase proof PNGs capped at `100 KiB` (`Target`) in `pn-site`.
