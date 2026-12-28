<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-e-13"
key = "e-pn13-pn-kit-host-abi"
kind = "epic"
title = "pn-kit Export Facade, GlyphAtlas, ThemePackV1, and Six-Surface Host ABI"
status = "in_progress"
priority = "p1"

[ext]
milestone = "v0.3.0"
wave = "Wave 4"
```

# Epic: `pn-kit` Export Facade, `GlyphAtlas`, `ThemePackV1`, and Six-Surface Host ABI

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** In Progress
* **Standard:** ASD-STE100 Issue 9

## Scope

Deliver Stage A (`crates/pn-kit`, `pn_render::glyph_atlas`, `pn_core::theme_pack`, `pn_core::theme_lut`, `cargo xtask theme`) and Stage B (`crates/pn-ffi/abi/pn_host.h`, `FfiFaultRing`, native font providers, and mobile/tablet/TV adapters) per [pn-kit-and-host-abi.md](../../design/pn-kit-and-host-abi.md) and [ADR-0015](../../adr/0015-pn-kit-and-host-abi.md).
