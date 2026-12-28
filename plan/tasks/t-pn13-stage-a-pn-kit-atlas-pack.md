<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-13a"
key = "t-pn13-stage-a-pn-kit-atlas-pack"
kind = "task"
title = "Implement ADR-0015, pn-kit facade, R8 GlyphAtlas, ThemePackV1, and Q16.16 LUTs"
status = "done"
priority = "p1"
epic = "e-pn13-pn-kit-host-abi"
depends_on = ["t-pn12-s1-studio-gates"]

[ext]
milestone = "v0.3.0"
```

# Task: Stage A `pn-kit` Facade, `R8` `GlyphAtlas`, `ThemePackV1`, and `Q16.16` LUTs

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Done
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Record `ADR-0015` and keep root `[workspace.members]` at ten zero-dependency crates.
* Implement `crates/pn-kit` exporting all 33 `WIDGET_CATALOG` entries, `KitHandle<T>`, `HandleTable`, and `PnBackendDriver`.
* Implement `pn_render::glyph_atlas` (`<= 1 MiB` desktop cap, `0 B` SBC default, pinned `Page 0`, LRU `Pages 1..=3`).
* Implement `pn_core::theme_pack` (`PNT1`, `<= 4_096 B`, `Untrusted` admission) and `pn_core::theme_lut` (`<= 4_096 B` ROM, `<= 0.05 Lc`, `<= 0.0005 ΔE_OK`).
* Add `cargo xtask theme compile|verify`.
