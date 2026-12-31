# Prangri Iconography and UI Glyph Specification

* **Author:** Sarvex Jatasra
* **Version:** `0.0.1`
* **Status:** Active Standard
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-22
* **References:** [Verbal Identity Kit](./VOICE.md) | [Visual Design System](./DESIGN.md) | [Tokens Manifest](./tokens.toml) | [Sharbh Iconography](https://github.com/Tantrh/sharbh/blob/main/brand/ICONOGRAPHY.md)

This specification defines the Prangri vector marks, UI icon rules, Safety Capsule sigils, and classical Trika artwork rules. Brand mythology stays confined to Section 4 so technical docs stay clear for first-time engineers.

---

## 1. Official Vector Marks (`brand/assets/`)

| Asset | File | Usage |
| :--- | :--- | :--- |
| Primary geometric mark | `brand/assets/mark.svg` (`256×256`) | README header and Register A scalable vector and print mark (`Indranila` sapphire wing blades + upright crescent moon). |
| App, navbar, and hero icon | `brand/assets/icon.jpg` (`512×512`) | Hybrid Wave 5 + Cobra icon for `prangri.dev` navbar (`30×30`), hero (`72×72` desktop, `52×52` mobile), and derived favicons (`favicon.ico`, `favicon-32x32.png`, `apple-touch-icon.png`). |
| Monochrome mark | `brand/assets/mono.svg` (`256×256`) | High-contrast documentation, CLI banners, single-color print, and dark/light mask templates. |
| Social & portal previews | `brand/assets/social-preview.png`, `social-banner.jpg`, `trinity-banner.jpg`, `foundry-hero.jpg` | `social-preview.png` (`1280×640`) serves as GitHub social preview and default `prangri.dev` `og:image` / `twitter:image`. `foundry-hero.jpg` holds the Hybrid Wave 5 + Cobra 3D foundry render (obsidian titanium, cobalt glass wings, Trishula on top, crescent moon, crystal cobra, zero base). |
| Wordmark lockups | `brand/assets/lockup-dark.svg` (`520×128`), `lockup-light.svg` (`520×128`) | Horizontal geometric crest plus `PRANGRI` wordmark for dark and light surfaces. |
| Print & sticker vector pack | [Print Vector Pack](./print/README.md) (`mark-dark.svg`, `mark-light.svg`, `sticker-diecut.svg`) | Print-flattened Register A masters for personal laptop stickers and free meetup giveaways. |

[Asset Manifest](./manifest.yaml) locks all `14` Foundry assets: master (`1344×756`, also the unified desktop and mobile `prangri.dev` backdrop), icon (`512×512`), favicons (`32×32` PNG and ICO, `180×180` touch icon), social preview (`1280×640`), avatar (`512×512`), banners (`1500×500`, `1584×396`, `2560×1440`, `1200×630`), and wallpapers (`2560×1440`, `3440×1440`, `1290×2796`). Keep crisp vector proportions at `16 px`, `24 px`, `32 px`, and `76 px` render sizes. Never distort aspect ratios or apply drop shadows inside SVG files.

---

## 2. UI Icon Contract

* **Permissive source:** Use clean-room `Apache-2.0` geometric SVGs aligned with `srx-icons` on a `24 x 24` viewBox with `2 px` rounded strokes.
* **No emoji chrome:** Never substitute platform emoji for security warnings, status pills, or navigation icons.
* **Accessible labels:** Pair decorative icons with `aria-hidden="true"`. Give standalone icon buttons an explicit accessible label (`aria-label` or `AccessKit` name).
* **Terminal and SBC fallback:** Render crisp ASCII or clean-room `8x16` box-draw glyphs when `TERM=dumb`, `NO_COLOR=1`, or KMS/DRM monochrome mode is active.

---

## 3. Safety Capsule and Diff Sigils

Never encode security or diff semantics by color alone:

| State | Text Sigil | Semantic Token | Purpose |
| :--- | :--- | :--- | :--- |
| Low risk | `[LOW]` | `status_info` | Informational action with zero privilege escalation. |
| Medium risk | `[MED]` | `status_warn` | Scoped workspace mutation or soft gate notice. |
| High risk | `[HIGH]` | `accent_primary` | External egress, FFI boundary, or destructive action. |
| Blocked | `[BLKD]` | `status_fail` | Fail-closed denial by `INV-GUI-02`, `INV-GUI-08`, or CSP. |
| Diff add | `+` | `diff.add_fg` | Inserted line or added test assertion. |
| Diff delete | `-` | `diff.del_fg` | Removed line or retired duplicate code. |
| Diff hunk | `@` | `diff.hunk_fg` | Hunk header delimiter (always non-color distinguishable). |

---

## 4. Classical Trika Origin and Artwork Rules

In classical Indian iconography, **Pratyangira** (*Maha-Pratyangira*) forms the fierce second wing of Sharabheshwara. Within the four-pillar `Sharbh Vyuha`, **Prangri (`pn`)** confronts hostile external inputs directly and keeps every rendered surface contained.

| Rule | Specification |
| :--- | :--- |
| Core silhouette | Coming-Down diagonal swoop. Eight-armed luminous fair cosmic sapphire-blue winged figure with hooked raptor wings over a coastal obsidian fortress under fire. |
| Crown and moon | War helmet-crown (`Kirita-Mukuta`) with an upright silver-white crescent moon on the viewer-right side. |
| Boundary symbol | Hooded dark cobra coiled around a bare neck. Short fine-bead-sized `Mundamala` (*narmund*) garland. |
| Waist and dress | Gold `Kamarbandh` with side chains and crimson-and-gold narrow front centerpiece. Bare outer hips and visible thigh fold. |
| Companions | Four uniform crowned `Mundamala` sapphire companions with crimson-and-gold waist cloths; zero animal mounts or chariots. |
| Hard prohibitions | Do not place text, watermarks, or UI badges inside raster artwork. Do not rotate the crescent moon sideways or downward. Do not copy third-party copyrighted artwork. |

Archived drafts live in `brand/drafts/`, platform social packs live in `brand/social/`, and wallpapers live in `brand/wallpapers/`. `pn-site` excludes `brand/drafts/` and `brand/social/` from all public builds and publishes `brand/wallpapers/` on `prangri.dev/brand/` (`website` target only).

## Generated Assets

<!-- srx:brand:start:inventory_assets -->
| Path | Size | Bytes | SHA-256 |
| :--- | :--- | ---: | :--- |
| `brand/assets/apple-touch-icon.png` | 180x180 | 23546 | `7fcef7566077` |
| `brand/assets/favicon-32x32.png` | 32x32 | 1546 | `0cfbdf09ce70` |
| `brand/assets/favicon.ico` | 32x32 | 1568 | `6e023e230d55` |
| `brand/assets/foundry-hero.jpg` | 1344x756 | 70645 | `ec352a0f286a` |
| `brand/assets/icon.jpg` | 512x512 | 34055 | `1c0b8550a331` |
| `brand/assets/lockup-dark.svg` | vector | 23125 | `4e0f10501f7f` |
| `brand/assets/lockup-light.svg` | vector | 23126 | `d07a4fa39ab8` |
| `brand/assets/mark-light.svg` | vector | 1108 | `83a217fa30b3` |
| `brand/assets/mark.svg` | vector | 1108 | `6594b3983203` |
| `brand/assets/mono.svg` | vector | 535 | `b1e795b94849` |
| `brand/assets/social-banner.jpg` | 1200x630 | 69877 | `0a954253f90e` |
| `brand/assets/social-preview.png` | 1280x640 | 271932 | `23fb13461fc7` |
<!-- srx:brand:end:inventory_assets -->
