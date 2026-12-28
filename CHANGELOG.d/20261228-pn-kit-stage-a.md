**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Record `ADR-0015` governing `crates/pn-kit`, `PN_HOST_ABI_VERSION`, `ThemePackV1`, `R8` `GlyphAtlas`, and `Q16.16` theme LUTs.
* Add standalone zero-dependency `crates/pn-kit` export facade with `KitHandle<T>`, `HandleTable`, `PnBackendDriver`, and all 33 `WIDGET_CATALOG` entries.
* Add `pn_render::glyph_atlas` (`<= 1 MiB` desktop cap, `0 B` SBC default, pinned `Page 0` safety sigils, LRU `Pages 1..=3`).
* Add `pn_core::theme_pack` (`ThemePackV1`, `PNT1`, `<= 4_096 B`, `Untrusted` admission) and `pn_core::theme_lut` (`Q16.16` APCA/OKLab LUTs, `<= 4_096 B` ROM).
* Add `cargo xtask theme compile|verify` and `e-pn13` plan records (`t-pn13-stage-a-pn-kit-atlas-pack` done, `t-pn13-stage-b-host-abi-faults` todo).
