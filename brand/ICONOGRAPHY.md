# Prangri Iconography and UI Glyph Specification

* **Author:** Sarvex Jatasra
* **Version:** `0.0.1`
* **Status:** Active Standard
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-22
* **References:** [Verbal Identity Kit](./VOICE.md) | [Visual Design System](./DESIGN.md) | [Tokens Manifest](./tokens.toml) | [Sharbh Iconography](https://github.com/SharbhDev/sharbh/blob/main/brand/ICONOGRAPHY.md)

This specification defines Prangri's vector marks, UI icon rules, Safety Capsule sigils, and classical Trika artwork rules. Brand mythology stays confined to Section 4 so technical docs stay clear for first-time engineers.

---

## 1. Official Vector Marks (`brand/assets/`)

| Asset | File | Usage |
| :--- | :--- | :--- |
| Primary geometric mark | `brand/assets/mark.svg` | Pure-vector 3D faceted mark: floating Trishula on top with cosmic sapphire inlay, wide silver crescent moon, sapphire crystal cobra (`Naga`), sapphire crystal wing right, zero base. Used for favicons and print. |
| Monochrome mark | `brand/assets/mono.svg` | High-contrast documentation, CLI banners, single-color print, and dark/light mask templates (Trishula on top, crescent, cobra, zero base). |
| Standardized 3D app icon | `brand/assets/icon.jpg` | `512×512` `Register A` sculpture crop from `foundry-hero.jpg` (zero base, full wingtips). Used in `prangri.dev` navbar, `social-preview.png`, and `avatar-mark-512.png`. |
| Social & portal previews | `brand/assets/social-preview.png`, `social-banner.jpg`, `trinity-banner.jpg`, `foundry-hero.jpg` | `social-preview.png` (`1280×640`) serves as GitHub card and default `prangri.dev` `og:image`/`twitter:image`. `foundry-hero.jpg` holds the floating crystal-serpent 3D render. |
| Wordmark lockups | `brand/assets/lockup-dark.svg`, `lockup-light.svg` | Horizontal geometric crest plus `PRANGRI` wordmark (`520×128`) for dark and light surfaces. |
| Print & sticker vector pack | [Print Vector Pack](./print/README.md) (`mark-dark.svg`, `mark-light.svg`, `sticker-diecut.svg`) | Print-flattened Register A masters for personal laptop stickers and free meetup giveaways. |

Keep crisp vector proportions at `16 px`, `24 px`, `32 px`, and `76 px` render sizes. Never distort aspect ratios or apply drop shadows inside SVG files.

---

## 2. UI Icon Contract

* **Permissive source:** Use clean-room `Apache-2.0` geometric SVGs aligned with `srx-icons` on a `24 x 24` viewBox with `2 px` rounded strokes.
* **No emoji chrome:** Never substitute platform emoji for security warnings, status pills, or navigation icons.
* **Accessible labels:** Pair decorative icons with `aria-hidden="true"`. Give standalone icon buttons an explicit accessible label (`aria-label` or `AccessKit` name).
* **Terminal and SBC fallback:** Render crisp ASCII or clean-room `8x16` box-drawing glyphs when `TERM=dumb`, `NO_COLOR=1`, or KMS/DRM monochrome mode is active.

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

In classical Indian iconography, **Pratyangira** (*Maha-Pratyangira*) forms the fierce second wing of Sharabheshwara. Within the Sharbh Trika, **Prangri (`pn`)** represents the Left-Hand Path (*Vamacara / Aghora*): confronting hostile external inputs directly and keeping every rendered surface strictly contained.

| Rule | Specification |
| :--- | :--- |
| Core silhouette | Coming-Down diagonal swoop. Eight-armed luminous fair cosmic sapphire-blue winged figure with hooked raptor wings over a burning coastal obsidian fortress. |
| Crown and moon | War helmet-crown (`Kirita-Mukuta`) with an upright silver-white crescent moon on the viewer-right side. |
| Boundary symbol | Hooded dark cobra coiled around a bare neck. Short fine-bead-sized `Mundamala` (*narmund*) garland. |
| Waist and dress | Gold `Kamarbandh` with side chains and crimson-and-gold narrow front centerpiece. Bare outer hips and visible thigh fold. |
| Companions | Four uniform crowned `Mundamala` sapphire companions with crimson-and-gold waist cloths; zero animal mounts or chariots. |
| Hard prohibitions | Do not place text, watermarks, or UI badges inside raster artwork. Do not rotate the crescent moon sideways or downward. Do not copy third-party copyrighted artwork. |

Archived drafts live in `brand/drafts/`, platform social packs live in `brand/social/`, and wallpapers live in `brand/wallpapers/`. `pn-site` excludes `brand/drafts/` and `brand/social/` from all public builds and publishes `brand/wallpapers/` on `prangri.dev/brand/` (`website` target only).
