<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-12a"
key = "t-pn12-phase0-tokens-sdf"
kind = "task"
title = "Add pn_core theme, DisplayOp v2 SDF AA, and zero-alloc GlyphProvider"
status = "done"
priority = "p1"
epic = "e-pn12-design-system-substrate"
depends_on = ["t-pn09-m4-verification", "t-pn10-fidelity-wave3"]

[ext]
milestone = "v0.2.0"
```

# Task: Phase-0 Tokens, `DisplayOp` v2 SDF AA, and `GlyphProvider`

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Done
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Record `ADR-0014` amending `PN-F-005` for `FillRect` border fields and `ShadowRect.radius_px`.
* Add `typography.scale`, `radii`, `borders`, flat `elevation`, and Machado-verified CVD overlays to `brand/tokens.toml` and `brand/themes/prangri.toml`.
* Implement `pn_core::theme`, `pn_core::glyph`, `pn_sbc::font::rasterize_8x16_into`, `pn_render::sdf`, and `pn_render::rom_glyph`.
* Gate `desktop-vector-tiles` cleanly and keep `DisplayOp` at or under `48 B` (`Target`).
