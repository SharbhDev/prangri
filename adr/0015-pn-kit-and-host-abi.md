# ADR-0015: `pn-kit` Export Facade, `PN_HOST_ABI_VERSION`, `GlyphAtlas`, and `ThemePackV1`

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-28
* **References:** [pn-kit & Host ABI RFC](../design/pn-kit-and-host-abi.md) | [Design System Spec](../design/design-system-and-pn-kit.md) | [ADR-0004](./0004-shulni-evolution.md) | [ADR-0013](./0013-desktop-host-and-staged-shulni.md) | [ADR-0014](./0014-design-system-and-display-op-v2.md) | [ADR-0016](./0016-desktop-preview.md)

## Context

Phase-0 and Phase-S1 (`e-pn12`) delivered `pn_core::theme`, `pn_core::glyph`, `DisplayOp` v2 SDF AA, and `DisplayListWireV1`. Sharbh Track B needs one safe widget export facade, a bounded native glyph atlas, external binary theme admission, and fixed-point contrast LUTs for Wave 3 `.sn` graduation without changing the ten-crate root workspace SBOM or blocking Track A (`gpui 0.3.x`).

## Decision

1. Place `crates/pn-kit` as a zero-dependency `#![forbid(unsafe_code)]` export facade under root `Cargo.toml` `exclude` until Track B integration promotes it.
2. Keep Wave 2 and Wave 3 `SRX_ABI_VERSION = 1u` headers frozen; isolate future six-surface host vtables under `PN_HOST_ABI_VERSION = 1u` in `crates/pn-ffi/abi/pn_host.h`.
3. Add `pn_core::theme_pack` (`ThemePackV1`, magic `PNT1`, `<= 4_096 B`, `Target`) admitted unconditionally under `ThemeTrustTier::Untrusted`.
4. Add `pn_core::theme_lut` (`Q16.16` APCA-W3 and Machado OKLab LUTs, `<= 4_096 B` static ROM, `Target`) verified against the `f64` oracle.
5. Add `pn_render::glyph_atlas` (`<= 1 MiB` desktop cap, `0 B` SBC default, `Page 0` pinned safety sigils, LRU `Pages 1..=3`).
6. Add `cargo xtask theme compile|verify` using pure-Rust strict flat TOML parsing with zero external dependencies.

## Consequences

* Root `[workspace.members]` stays at ten zero-dependency crates.
* [ADR-0016](./0016-desktop-preview.md) closes the public `0.x` `pn-kit` list to the hello-world set in [design/usability.md](../design/usability.md).
* Stop glob-exporting `pn_widgets` before any crates.io publish.
* Keep `WIDGET_CATALOG`, `PnBackendDriver`, and `PN_HOST_ABI_VERSION` off the public author list.
* Optional feature `window` adds `PnWindow` and depends on published `pn-desktop`.
* External theme packs require zero runtime TOML parser and fail closed on checksum or anti-spoofing violations.
* Safety Capsule ASCII sigils remain permanently pinned on `Page 0` of `GlyphAtlas`.
* `pn_core::theme_lut` removes runtime `f64::powf`/`cbrt` dependencies ahead of `wave3/pn_core/src/theme.sn`.
