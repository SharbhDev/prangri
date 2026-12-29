# Prangri Visual Design System

* **Author:** Sarvex Jatasra
* **Version:** `0.0.1`
* **Status:** Active Specification
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-22
* **References:** [Verbal Identity Kit](./VOICE.md) | [Iconography](./ICONOGRAPHY.md) | [Tokens Manifest](./tokens.toml) | [Prangri Theme TOML](./themes/prangri.toml) | [Sharbh Design System](https://github.com/Tantrh/sharbh/blob/main/brand/DESIGN.md) | [ADR-0005](../adr/0005-namespace-and-governance.md)

This document defines the visual grammar, semantic colors, hardware quantization rules, typography, motion limits, and anti-spoofing contracts for **Prangri (`pn`)** across all six screens: Desktop, Web, Mobile, Tablet, TV (`10-foot`), and `512 MiB` SBC.

Brand ownership splits cleanly with the Sharbh Trika:
* **Prangri owns** `brand/tokens.toml` (Prangri wing manifest, Safety Capsule hardware banks, `RGB565`/`C8` quantization contract), `brand/themes/prangri.toml` (`prangri-dark` and `prangri-light` palettes), `brand/DESIGN.md`, and `brand/ICONOGRAPHY.md`.
* **Sharbh owns** the other ten Trika theme families in `Tantrh/sharbh/brand/tokens.toml`. Prangri does not fork all 24 theme definitions here.

---

## 1. Token Layers

Prangri organizes design tokens into three layers:

1. **`Primitive`:** Raw `OKLCH` anchors (`indranila-abyss`, `indranila-light`, `flame-gold`, `lion-crimson`, `celestial-cyan`) declared in [tokens.toml](./tokens.toml).
2. **`Semantic`:** Polarity-aware roles (`bg_canvas`, `bg_recessed`, `bg_elevated`, `bg_overlay`, `fg_primary`, `fg_muted`, `border_default`, `focus_ring`, `accent_primary`, and `status_*`) stored in [themes/prangri.toml](./themes/prangri.toml).
3. **`Component`:** Sealed `Safety Capsule` palettes (`[LOW]`, `[MED]`, `[HIGH]`, `[BLKD]`), diff hunk tints, ANSI-16 terminal colors, and 20 Tree-sitter syntax roles (`SyntaxTokens`).

---

## 2. Canonical Palette Parity (`prangri-dark` and `prangri-light`)

`pn-site check` validates that primary hex anchors in [tokens.toml](./tokens.toml) match [themes/prangri.toml](./themes/prangri.toml) exactly. `pn-sbc` verifies all 48 theme/`CVD` states across `Sharbh` families after hardware quantization (`G13`).

| Semantic Role | `prangri-dark` | `prangri-light` | Purpose |
| :--- | :--- | :--- | :--- |
| `bg_canvas` | `#051925` | `#E4F4FF` | Primary surface canvas (`C8` slot `0`). |
| `fg_primary` | `#EBF3F9` | `#0D171E` | Primary readable body and code ink. |
| `accent_primary` | `#ED9C0A` | `#7F5600` | Flame-gold wing accent (`L <= 0.76`). |
| `focus_ring` | `#FDE68A` | `#075985` | Keyboard and D-pad focus indicator. |
| `status_pass` | `#4ADE80` | `#14532D` | Pass gate and healthy state. |
| `status_warn` | `#ED9C0A` | `#7F5600` | Warning, caution, or target budget note. |
| `status_fail` | `#ED537C` | `#980447` | Fail gate, blocked input, or risk alert. |
| `status_info` | `#38BDF8` | `#075985` | Informational signal and `Foundation` badge. |

---

## 3. Hardware Quantization Contract (`G13`)

Low-memory displays cannot assume 32-bit `RGBA8` framebuffers. Prangri verifies readability *after* quantization:

* **`RGB565` packing:** Shift 8-bit channels directly (`r >> 3`, `g >> 2`, `b >> 3`). Maximum blitter resolution is `1920 x 1080` (`8,294,400 B` double buffer).
* **`DRM_FORMAT_C8` indexed LUT:** Cap palettes at `256` entries. Reserve slot `0` strictly for `bg_canvas`. Require `GAMMA_LUT` probe at startup or fall back to `RGB565`.
* **Sealed Safety Capsule banks:** Reserve slots `0..16` for standard risk tiers and slots `16..32` for `CVD`-safe risk tiers (`unoccludable = true` in Band 2).
* **Contrast floors:** Require `>= 4.5:1` for standard text, `>= 7.0:1` for high-contrast text, `>= 3.0:1` for icons/borders/focus rings, and Machado (2009) `ΔE_OK >= 0.12` under protanopia, deuteranopia, and tritanopia.

---

## 4. Typography, Spacing, and Motion

* **Self-hosted monospace webfont:** `prangri.dev` sets `--pn-font-mono` to `Sharbh Mono Nerd Font` and `Sharbh Symbols Nerd Font` (`Apache-2.0`). CI builds self-hosted WOFF 1.0 subsets from `Tantrh/sharbh` with `0 B` of font binaries in Git. The live specimen is at `https://sharbh.dev/fonts/`.
* **Native OS UI default:** Ship `0 B` of bundled `OFL-1.1` font binaries. Desktop, Web, Mobile, and Tablet UI prose defaults to `system-ui` with tabular numerals. Optional desktop sidecars use `Sharbh Nerd Font` (`Apache-2.0`).
* **SBC bitmap ROM:** `pn-sbc/src/font.rs` supplies a clean-room `Apache-2.0` `8x16` monochrome font ROM (`95` printable ASCII glyphs plus edge-join box-draw glyphs).
* **Spacing grid:** Align padding, icon boxes, and pane gutters to a `4 px` base unit.
* **Touch and TV targets:** Enforce `>= 44 pt` on compact/mobile/tablet layouts, `>= 28 pt` on expanded desktop, and `>= 64 pt` on `10-foot` TV kiosks.
* **Motion caps:** Keep fast state transitions at `120 ms` and standard transitions at `200 ms`. Cap flash rates at `<= 3 Hz`. Drop all animation duration to `0 ms` when reduced motion is active.
* **Manifest lock:** [Asset Manifest](./manifest.yaml) locks `11` Foundry assets derived from `brand/assets/foundry-hero.jpg` (`1344×756`) via `srx-brand`.

---

## 5. Anti-Spoofing Rules

* Untrusted repository configs must never override `Safety Capsule` palettes, focus rings, `reduced_motion`, or `cvd_safe` modes.
* `pn-site` copies only `brand/assets/` into public output and generates deterministic Open Graph PNG cards into `assets/og/`. Draft archives (`brand/drafts/`) and social media packs (`brand/social/`) stay excluded from site builds.

---

## 6. Cross-References

* [brand/ICONOGRAPHY.md](./ICONOGRAPHY.md) · [principles/capsules.md](../principles/capsules.md) · [principles/ergonomics.md](../principles/ergonomics.md) · [design/portal.md](../design/portal.md)
