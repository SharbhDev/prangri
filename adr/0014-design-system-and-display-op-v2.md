# ADR-0014: Default Design System and `DisplayOp` v2 Amendment

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-27
* **References:** [Design System Spec](../design/design-system-and-pn-kit.md) | [Feature Freeze](../features/freeze.md) | [Brand Tokens](../brand/tokens.toml) | [Prangri Theme](../brand/themes/prangri.toml)

## Context

Prangri needs a pure-Rust runtime design system and HiDPI SDF rendering primitives. `brand/tokens.toml` and `brand/themes/prangri.toml` lacked scale metrics, interactive chrome states, and passing CVD overlay hues. `DisplayOp::FillRect` lacked border fields, and `DisplayOp::ShadowRect` lacked a corner radius field.

## Decision

1. Keep `DisplayOp` closed at ten primitives under `PN-F-005`.
2. Add `border_width_px: u16` and `border_argb: u32` to `DisplayOp::FillRect`.
3. Add `radius_px: u16` to `DisplayOp::ShadowRect`.
4. Keep `size_of::<DisplayOp>() <= 48` bytes (`Target`).
5. Add zero-dependency, `#![forbid(unsafe_code)]` modules `pn_core::theme` and `pn_core::glyph`.
6. Update `brand/tokens.toml` and `brand/themes/prangri.toml` with additive scale, chrome state, and passing CVD overlay tokens.
7. Keep Wave 2 and Wave 3 C11 render headers unchanged until Wave 3 `pn_render` migrates.

## Consequences

* `FillRect` renders borders and fills in one SDF pass without double-blending translucent fills.
* `ShadowRect` evaluates rounded falloff across `radius_px + spread_px + blur_px` without an interior cutout.
* `SealedSafety` rejects translucent `border_argb` values when `border_width_px > 0`.
* `pn_core::theme` enforces WCAG 2.1, APCA-W3, Machado CVD `ΔE_OK >= 0.12`, and anti-spoofing floors.
* `pn_core::glyph::GlyphProvider` lets renderers rasterize into caller-owned scratch buffers with zero per-glyph heap allocation.
* Existing `DisplayOp` callers pass `0` for the new fields until Stage 2 widgets opt into them.
