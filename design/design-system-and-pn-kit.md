# Prangri Default Design System and HiDPI Rendering Substrate

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Implemented
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-27
* **References:** [Brand Design](../brand/DESIGN.md) | [Brand Tokens](../brand/tokens.toml) | [Prangri Theme](../brand/themes/prangri.toml) | [Component Architecture](./component-architecture.md) | [Morph](./morph.md) | [Architecture](./architecture.md) | [Portal](./portal.md) | [pn-kit & Host ABI RFC](./pn-kit-and-host-abi.md) | [ADR-0003](../adr/0003-shulni-exclusive.md) | [ADR-0004](../adr/0004-shulni-evolution.md) | [ADR-0005](../adr/0005-namespace-and-governance.md) | [ADR-0006](../adr/0006-os-leaf-ime-dpi-a11y.md) | [ADR-0007](../adr/0007-airgap-proximity.md) | [ADR-0008](../adr/0008-abi-parity-and-snapshot-replay.md) | [ADR-0009](../adr/0009-morph.md) | [ADR-0010](../adr/0010-component-architecture.md) | [ADR-0011](../adr/0011-adaptive-fidelity-unification.md) | [ADR-0012](../adr/0012-testing.md) | [ADR-0013](../adr/0013-desktop-host-and-staged-shulni.md) | [ADR-0014](../adr/0014-design-system-and-display-op-v2.md) | [C11 ABI Spec](../specs/abi.md) | [Feature Freeze](../features/freeze.md)

> [!NOTE]
> **Implemented on `main` (`e-pn12`):** Stage 1 landed in `e38d572` (`ADR-0014`, `pn_core::{theme,glyph}`, `DisplayOp` v2, `pn_render::{sdf,rom_glyph}`). Stage 2 landed in `0369def` (extended `G13`, showcase presets, `DisplayListWireV1`, `/play/studio/` multi-surface playback, `pn-site` token parity, and `<= 100 KiB` proof PNGs). Deferred scope continues in [pn-kit-and-host-abi.md](./pn-kit-and-host-abi.md).

## Overview

This specification defines the remaining Phase-0 and Phase-S1 visual substrate for **Prangri (`pn`)** on `main` (`8ce83a4`). Sibling epics `e-pn08` (`ADR-0008`), `e-pn09` M1–M3A (`ADR-0010`), `e-pn10` (`ADR-0011`), and `e-pn11` (`ADR-0013`) already landed on `main`.

This proposal delivers three targeted upgrades:

1. **Default Runtime Design System:** Add scale, state, and passing CVD overlay tokens to `brand/tokens.toml` and `brand/themes/prangri.toml`. Compile them into pure-Rust `const` tables in `pn_core::theme`.
2. **HiDPI Rendering and Text Substrate:** Extend the closed 10-primitive `DisplayOp` IR (`PN-F-005`) via `ADR-0014` with border and radius fields. Add deterministic integer SDF anti-aliasing, rounded `ClipPush`, `desktop-vector-tiles` gating, and zero-allocation `pn_core::glyph::GlyphProvider`.
3. **Verifiable Web and Offline Proofs:** Reuse `pn_web::Canvas2dBackend` with a bounded `DisplayListWireV1` stream for `/play/studio/`. Coordinate offline `srx-gui showcase --verify` (`fnv1a64` hashes) with `t-pn09-m4-verification`, and enforce compressed `pn-site` PNG proofs (`<= 100 KiB`, `Target`).

The workspace stays at **10 zero-dependency `#![forbid(unsafe_code)]` crates**. `crates/pn-core/src/telemetry.rs` and `crates/pn-core/src/morph.rs` stay unchanged.

A follow-on RFC will specify `crates/pn-kit`, a six-surface `OsSurfaceLeafV1` ABI, `FfiFaultRing`, binary `ThemePackV1` envelopes, and LRU `R8` glyph atlases. Those contracts wait until `e-pn09` M4 completes and Sharbh Track B starts.

### Baseline Already Landed on `main` (`8ce83a4`)

* `e-pn08` (`ADR-0008`): `SBC_SLAB` Wave 3 parity, guarded overlay dismissal, and `dump-state`/`replay`.
* `e-pn09` M1–M3A (`ADR-0010`): `PaintContext`, `WidgetEvent`, `AriaMirrorSnapshot`, and three-layer `pn-widgets` (`primitives/`, `controls/`, `composites/`).
* `e-pn10` (`ADR-0011`): `pn_core::morph` adaptive fidelity engine, `THEME_SCRIM_MIN_BPS`, and live gates `G17`/`G18` (22 live gates total).
* `e-pn11` (`ADR-0013`): Opt-in `pn-ffi --features desktop-host` leaf spike and three-OS CI.
* **Themes:** `pn_sbc::theme` covers **24 Vyuha themes / 48 `G13` states** (including `Mandrh`). Gate ID `"G13-theme-44-state"` reports `states=48`.
* **Compositor and web helpers:** `SoftwareCompositor` already implements UTF-8 `is_char_boundary` slicing in `draw_glyph_slab`, `O(1)` `shaped_run_index`, and `new_with_tile_budget`. `Canvas2dBackend` already implements `set_glyph_buffer` (`MAX_CANVAS_GLYPH_BUF_BYTES = 262_144`). `pn_shell` already exports `write_json_escaped`. `pn-island/Cargo.toml` already depends on `pn-core` and `pn-sbc`.

### Live Phase-S1 Surface Matrix

| Surface | Phase-S1 Implementation | Text Path | Tile Cache Budget (`Target`) | Deferred Scope |
| :--- | :--- | :--- | :--- | :--- |
| **Desktop** | `SoftwareCompositor` integer SDF AA | `Rom8x16Provider` (`0 B` atlas, `Target`) | `<= 4 MiB` (`desktop-vector-tiles`) | Native GPU & OS font leaves (`PN-DEF-006`) |
| **Web** | `pn_web::Canvas2dBackend` + `DisplayListWireV1` | Browser `system-ui` / `Sharbh Mono` | `0 B` (`default-features = false`) | WebGPU backend (`GLYPH_GRID_WGSL`) |
| **`512 MiB` SBC** | `pn-sbc` pixel output & `putImageData` | Direct `8x16` monochrome ROM | `0 B` (`desktop-vector-tiles` off) | Physical board soak (`G14` / `G14b`) |
| **Mobile / Tablet / TV** | Out of scope for Phase S1 | — | — | Deferred to Phase S2 RFC |

### Inline Glossary

* **Band 2 (Safety Capsules):** Overlay band (`C8` slots `0..32`) for unoccludable risk indicators (`[LOW]`, `[MED]`, `[HIGH]`, `[BLKD]`).
* **`C8` / `RGB565`:** Compact 256-entry indexed palette (`C8`) and 16-bit framebuffer format (`RGB565`) used on low-memory SBCs.
* **`G13` (`48` states):** Live verification gate (`"G13-theme-44-state"`) checking 24 Vyuha themes in normal and CVD modes.
* **`PN-F-005`:** Feature-freeze rule locking `DisplayOp` to a closed set of 10 draw primitives.
* **`PN-AF-008`:** Anti-feature requiring retirement of temporary Rust differential oracle modules after Shulni `.sn` Wave 3 soak.
* **`PN-AF-009`:** Anti-feature banning client-side `.js`/`.mjs` scripts on standard `prangri.dev` documentation routes (`script-src 'none'`).
* **`PN-DEF-006`:** Deferred native desktop GPU and OS font leaf work.
* **`Track A` / `Track B`:** Sharbh Track A (`v0.1.0`–`v0.4.0` on `gpui 0.3.x`, zero Prangri Cargo link) versus later Track B integration.
* **`Wave 3` / `@no_trap`:** Shulni (`.sn`) core migration phase requiring trap-free fixed-width integer arithmetic without `libm` float drift.
* **`prangri.dev` / `/play/studio/`:** Static portal that `pn-site` builds; `/play/studio/` plus arcade and flagship routes host interactive WASM.
* **`srx-gui`:** CLI binary in `crates/pn-shell/src/bin/srx-gui.rs` that runs gates and offline proofs.
* **`VectorTileCache`:** Bounded LRU cache in `pn-render` that `desktop-vector-tiles` controls (`0 B`, `Target`, when off).
* **`TextRunTable` / `shaped_runs`:** Lookup table mapping `DisplayOp::ShapedRun.run_id` values to UTF-8 strings (`MAX_SHAPED_RUNS = 2_048`).
* **`scrim`:** Translucent backdrop layer behind modals; `morph.md` owns `THEME_SCRIM_MIN_BPS`.

---

## The Problem

Six concrete gaps remain on live `main` (`8ce83a4`):

1. **Incomplete runtime tokens:** `brand/themes/prangri.toml` (`schema_version = 2`) defines full palettes, yet `pn_core` exposes no `theme` module.
2. **Missing scale metrics:** Neither `brand/tokens.toml` nor `brand/themes/prangri.toml` defines typography scales, radii, borders, elevation tiers, or `bg_active` / `accent_hover` / `accent_active` / `border_strong`.
3. **Unwired APCA checks and failing CVD overlays:** `pn_sbc::theme::audit_all_quantized_themes_apca()` exists, but `G13` calls only `audit_all_quantized_themes()`. Live `[cvd_overlay.prangri-dark]` and `[cvd_overlay.prangri-light]` fail Machado `ΔE_OK >= 0.12`.
4. **Incomplete `DisplayOp` and SDF AA:** `DisplayOp::FillRect` lacks border fields, `DisplayOp::ShadowRect` lacks corner radius, and `SoftwareCompositor` ignores `ClipPush.radius_px`.
5. **Heap-allocating glyph trait:** `pn_platform::GlyphRasterizer` allocates a `Vec<u8>` on each call, and `pn_core` lacks a shared zero-allocation `GlyphProvider` trait.
6. **SBC-only studio previews:** `/play/studio/` (`pn-island`) renders only `640x360` `pn-sbc` pixels. `pn_web::Canvas2dBackend` lacks `register_shaped_run` and a bounded wire stream.

---

## Goals

* **G1 (Complete Default Theme):** Add scale, state, and passing CVD tokens to brand manifests. Compile `prangri-dark` and `prangri-light` into pure-Rust `const` tables in `pn_core::theme`.
* **G2 (Single-Path Contrast and Anti-Spoofing):** Seal `focus_ring`, `focus_ring_outer`, `reduced_motion`, `cvd_safe`, and `DesignMetrics` safety floors for untrusted themes. Run `pn-sbc` APCA-W3 and `pn-core` interactive and CVD audits in `G13`.
* **G3 (HiDPI 10-Op Geometry and Zero-Alloc Text):** Amend `DisplayOp` (`PN-F-005`) via `ADR-0014` for borders and rounded shadows. Add `i64`/`u64` SDF AA, `desktop-vector-tiles` gating, and `pn_core::glyph::GlyphProvider::rasterize_into`.
* **G4 (Bounded Studio and Offline Proofs):** Reuse `pn_web::Canvas2dBackend` with `DisplayListWireV1` in `/play/studio/` inside `120 KiB` gzip WASM and `4 KiB` gzip `boot.js` (`Target`). Verify offline `srx-gui showcase --verify` hashes and `pn-site` PNGs (`<= 100 KiB`, `Target`).

## Non-Goals

* **No 11th workspace crate:** Defer `crates/pn-kit` until `e-pn09` M4 finishes and Sharbh Track B starts.
* **No premature six-surface host ABI:** Defer `OsSurfaceLeafV1`, `abi/pn_host.h`, `PN_HOST_ABI_VERSION`, and `FfiFaultRing` beyond existing `e-pn11` `desktop-host`.
* **No binary theme wire format:** Defer `#[repr(C)]` `ThemePackV1` envelopes and `cargo xtask theme compile` until Track B loads external packs.
* **No CPU LRU `R8` glyph atlas:** Keep `RgbaAtlas` intact for `DisplayOp::AtlasQuad`. Defer shelf-packed LRU `R8` pages until a native font rasterizer exists.
* **No `UiTelemetryEvent` or `morph.md` changes:** Leave `crates/pn-core/src/telemetry.rs` and `crates/pn-core/src/morph.rs` unchanged.
* **No new `GateSuiteState` bit:** Keep the **22** live gates unchanged by extending `G13` and running `srx-gui showcase --verify`.
* **No Track A coupling or TOML forks:** Keep zero Cargo links from Sharbh Track A. Do not duplicate the other 22 Sharbh theme TOMLs.
* **No `pn-seam -> pn-core` edge:** Keep `pn-seam` dependent only on `pn-sbc`.
* **No WASM cap relaxation:** Keep `ISLAND_WASM_GZIP_HARD_CAP = 122_880` (`120 KiB` gzip, `Target`) and `ISLAND_BOOT_JS_GZIP_HARD_CAP = 4_096` (`4 KiB` gzip, `Target`).
* **No Phase-S2 native implementations:** Defer iOS, Android, and TV OS hosts to Phase S2.

## Open Questions

None.

---

## Critical User Journeys

### CUJ 1: Load Default Theme and Reject Spoofed Focus Rings
* **Given:** A contributor runs `cargo run -p pn-shell --bin srx-gui -- gates --json` or calls `DesignSystem::try_apply_tokens`.
* **When:** `G13` audits `prangri-dark`, `prangri-light`, and all 24 `pn-sbc` palettes, or an untrusted config modifies `focus_ring` or `borders.focus_px`.
* **Then:** `G13` passes WCAG 2.1, APCA-W3, and Machado `ΔE_OK >= 0.12` checks. The untrusted config fails closed with `ThemeValidationError::AntiSpoofRejected` and keeps the previous valid theme.

### CUJ 2: Render Bordered HiDPI Panel and Multi-Byte Text
* **Given:** `SoftwareCompositor` runs with `sdf_aa = true` on `1280x720` (`2x` scale) or `pn-sbc` renders an SBC frame (`0 B` `VectorTileCache`, `Target`).
* **When:** A display list emits `FillRect` with `border_width_px = 4` (`radius_px = 16`), `ShadowRect` with `radius_px = 16`, rounded `ClipPush`, and `GlyphSlab` containing `'·'`.
* **Then:** HiDPI mode draws non-overlapping inner borders with `i64`/`u64` integer SDF AA and zero overflow. Existing UTF-8 byte slicing preserves `'·'` without truncation. SBC mode uses direct `8x16` ROM output (`0 B` tile cache, `Target`).

### CUJ 3: Inspect Live Surfaces in `/play/studio/` and Verify Offline Showcases
* **Given:** A developer opens `/play/studio/#t=18` (no `#surf=` parameter; index `18` is `prangri-dark`) or runs `srx-gui showcase --verify`.
* **When:** The user switches `<select id="st-surf">` between `SBC`, `Desktop`, and `Web`.
* **Then:** Omitting `#surf=` defaults to `SBC` (`putImageData`, `640x360`, bit-exact `pn-sbc` pixels). `Desktop` and `Web` replay `DisplayListWireV1` on DPR-native `Canvas2D` at `0 Hz` idle (`Target`). Bundle caps stay `<= 120 KiB` gzip WASM and `<= 4 KiB` gzip `boot.js` (`Target`). Offline `showcase --verify` matches deterministic `RgbaSurface::fnv1a64()` hashes, and `pn-site` writes proof PNGs `<= 100 KiB` (`Target`).

---

## Technical Plan

### 1. Crate Topology and Acyclic Dependency Graph

All ten workspace crates stay in `[workspace.members]` with `#![forbid(unsafe_code)]`. `pn-core` and `pn-sbc` stay disjoint zero-dependency sibling roots.

Arrows below point from **dependent to dependency** (`A --> B` means `A` depends on `B`). Solid arrows mark workspace Cargo dependencies; dashed arrows carry labels marking excluded-crate or ABI-mirror relationships.

```mermaid
flowchart TD
    Core["pn-core (zero deps, forbid unsafe)"]
    Sbc["pn-sbc (zero deps, forbid unsafe)"]
    Layout["pn-layout"]
    Seam["pn-seam"]
    Render["pn-render (SDF + RgbaAtlas)"]
    Platform["pn-platform (adapter shim)"]
    Widgets["pn-widgets"]
    Web["pn-web (Canvas2d + wire)"]
    Diff["pn-diff"]
    Shell["pn-shell (srx-gui, G13)"]
    Island["pn-island (excluded WASM)"]
    IslandSys["pn-island-sys (excluded)"]
    Site["pn-site (excluded SSG)"]
    Xtask["pn-xtask (excluded CLI)"]
    Ffi["pn-ffi (excluded, deny unsafe)"]

    Layout --> Core
    Seam --> Sbc
    Render --> Core
    Render --> Sbc
    Platform --> Core
    Platform --> Sbc
    Widgets --> Core
    Widgets --> Layout
    Widgets --> Sbc
    Web --> Core
    Web --> Layout
    Web --> Render
    Diff --> Core
    Diff --> Render
    Diff --> Sbc
    Shell --> Core
    Shell --> Layout
    Shell --> Sbc
    Shell --> Seam
    Shell --> Render
    Shell --> Platform
    Shell --> Widgets
    Shell --> Web
    Shell --> Diff
    Island -. "excluded dep" .-> Sbc
    Island -. "excluded dep" .-> Core
    Island -. "excluded dep" .-> Web
    IslandSys -. "excluded dep" .-> Island
    Site -. "excluded dep" .-> Core
    Site -. "excluded dep" .-> Diff
    Site -. "excluded dep" .-> Render
    Site -. "excluded dep" .-> Sbc
    Site -. "excluded dep" .-> Shell
    Ffi -. "dev/ABI mirror" .-> Core
```

* **Zero `pn-seam -> pn-core` edge:** `pn-seam` depends only on `pn-sbc`. `pn-sbc` never imports `pn-core`.
* **Excluded crates (9):** `crates/pn-ffi`, `crates/pn-site`, `crates/pn-arcade`, `crates/pn-arcade-sys`, `crates/pn-flagship`, `crates/pn-flagship-sys`, `crates/pn-island`, `crates/pn-island-sys`, and `crates/pn-xtask` remain in `[workspace.exclude]`.
* **No `pn-shell -> pn-ffi` edge:** `crates/pn-shell` stays `#![forbid(unsafe_code)]` with zero link to `pn-ffi`.
* **Feature-unification hygiene:** `pn-diff`, `pn-web`, and `pn-shell` depend on `pn-render` with `default-features = false` and declare `default = ["desktop-vector-tiles"]` forwarding `pn-render/desktop-vector-tiles`.
* **WASM bloat isolation:** `pn-island` already depends on `pn-core` and adds `pn-web` (`default-features = false`), without instantiating `SoftwareCompositor` or `pn_layout::SignalGraph`, letting LTO strip unused code.

---

### 2. Brand Manifests, Pure-Rust `pn_core::theme`, and `G13` Audits

Add flat scalar TOML tables to `brand/tokens.toml` and additive chrome plus passing CVD overlay updates to `brand/themes/prangri.toml` (`schema_version = 2`).

#### Additive `brand/tokens.toml` Tables

| Table | Key | Value |
| :--- | :--- | :--- |
| `[typography.scale]` | `display_px` / `line_height_display_px` | `28` / `36` |
| `[typography.scale]` | `title_px` / `line_height_title_px` | `20` / `28` |
| `[typography.scale]` | `heading_px` / `line_height_heading_px` | `16` / `24` |
| `[typography.scale]` | `body_px` / `line_height_body_px` | `14` / `20` |
| `[typography.scale]` | `caption_px` / `line_height_caption_px` | `12` / `16` |
| `[typography.scale]` | `code_px` / `line_height_code_px` | `13` / `20` |
| `[radii]` | `none_px`, `sm_px`, `md_px`, `lg_px`, `pill_px` | `0`, `4`, `8`, `12`, `9999` |
| `[borders]` | `hairline_px`, `default_px`, `focus_px` | `1`, `1`, `2` |
| `[elevation]` | `level_0_{offset_y_px, spread_px, blur_px, alpha_bps}` | `0, 0, 0, 0` |
| `[elevation]` | `level_1_{offset_y_px, spread_px, blur_px, alpha_bps}` | `2, 0, 6, 1800` |
| `[elevation]` | `level_2_{offset_y_px, spread_px, blur_px, alpha_bps}` | `6, 0, 14, 2800` |
| `[elevation]` | `level_3_{offset_y_px, spread_px, blur_px, alpha_bps}` | `12, 2, 24, 3800` |

#### Additive & Updated `brand/themes/prangri.toml` Keys

| Section | Key | `prangri-dark` | `prangri-light` |
| :--- | :--- | :--- | :--- |
| `chrome` (add) | `bg_active` | `"#235777"` | `"#8BBCE0"` |
| `chrome` (add) | `bg_active_alpha` | `0.50` | `0.50` |
| `chrome` (add) | `accent_hover` | `"#F6B32E"` | `"#694600"` |
| `chrome` (add) | `accent_active` | `"#D68908"` | `"#543800"` |
| `chrome` (add) | `border_strong` | `"#8FA4B2"` | `"#313F47"` |
| `cvd_overlay` (update) | `status_pass` | `"#38E8FF"` | `"#0369A1"` |
| `cvd_overlay` (update) | `status_warn` | `"#FEF08A"` | `"#925E00"` |
| `cvd_overlay` (update) | `status_fail` | `"#FB7185"` | `"#881337"` |
| `cvd_overlay` (update) | `status_info` | `"#A78BFA"` | `"#3B0764"` |

* **Measured CVD overlay verification (`rustc` standalone check, Machado 2009 `s = 1.0`, linear RGB -> OKLab):**
  * `prangri-dark`: `min WCAG = 6.58` (`bg_canvas`), `5.85` (`bg_elevated`); `P = 0.1750`, `D = 0.1673`, `T = 0.1909`.
  * `prangri-light`: `min WCAG = 4.89` (`bg_canvas`), `4.13` (`bg_elevated`); `P = 0.1254`, `D = 0.1340`, `T = 0.1244`.

#### Pure-Rust `pn_core::theme` Contract

Create `crates/pn-core/src/theme.rs` with zero binary wire framing and zero TOML parser:

```rust
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemePolarity { Dark = 0, Light = 1 }

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeTrustTier { Builtin = 0, Untrusted = 1 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeValidationError { ContrastBelowFloor, CvdDeltaBelowFloor, AntiSpoofRejected }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ElevationSpec { pub offset_y_px: i16, pub spread_px: u16, pub blur_px: u16, pub alpha_bps: u16 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DesignMetrics {
    pub display_px: u16, pub line_height_display_px: u16,
    pub title_px: u16, pub line_height_title_px: u16,
    pub heading_px: u16, pub line_height_heading_px: u16,
    pub body_px: u16, pub line_height_body_px: u16,
    pub caption_px: u16, pub line_height_caption_px: u16,
    pub code_px: u16, pub line_height_code_px: u16,
    pub radius_none_px: u16, pub radius_sm_px: u16, pub radius_md_px: u16,
    pub radius_lg_px: u16, pub radius_pill_px: u16,
    pub border_hairline_px: u16, pub border_default_px: u16, pub border_focus_px: u16,
    pub elevation: [ElevationSpec; 4],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemeTokens {
    pub polarity: ThemePolarity,
    pub bg_canvas: u32, pub bg_recessed: u32, pub bg_elevated: u32, pub bg_overlay: u32,
    pub bg_hover: u32, pub bg_hover_alpha_bps: u16,
    pub bg_active: u32, pub bg_active_alpha_bps: u16,
    pub bg_selection: u32, pub bg_selection_alpha_bps: u16,
    pub fg_primary: u32, pub fg_secondary: u32, pub fg_muted: u32, pub fg_inverse: u32, pub fg_disabled: u32,
    pub border_subtle: u32, pub border_default: u32, pub border_strong: u32,
    pub focus_ring: u32, pub focus_ring_outer: u32,
    pub accent_primary: u32, pub accent_hover: u32, pub accent_active: u32, pub accent_on_primary: u32,
    pub status_pass: u32, pub status_warn: u32, pub status_fail: u32, pub status_info: u32,
    pub cvd_status_pass: u32, pub cvd_status_warn: u32, pub cvd_status_fail: u32, pub cvd_status_info: u32,
    pub reduced_motion: bool, pub cvd_safe: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeContrastDiagnostic {
    pub min_wcag_text: f64, pub min_wcag_ui: f64, pub min_apca_lc: f64, pub min_cvd_delta_e_ok: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DesignSystem { pub tokens: ThemeTokens, pub metrics: DesignMetrics, pub trust: ThemeTrustTier }

impl DesignSystem {
    pub fn try_from_tokens(
        tokens: ThemeTokens, metrics: DesignMetrics, trust: ThemeTrustTier,
    ) -> Result<Self, ThemeValidationError>;
    pub fn try_apply_tokens(
        &mut self, tokens: ThemeTokens, metrics: DesignMetrics, trust: ThemeTrustTier,
    ) -> Result<ThemeContrastDiagnostic, ThemeValidationError>;
}
pub fn audit_builtin_themes() -> Result<[ThemeContrastDiagnostic; 2], ThemeValidationError>;
```

* Export `pub const PRANGRI_DARK: ThemeTokens`, `pub const PRANGRI_LIGHT: ThemeTokens`, and `pub const PRANGRI_METRICS: DesignMetrics`.
* Leave `THEME_SCRIM_MIN_BPS` inside `pn_core::morph`.
* **Anti-spoofing (`brand/DESIGN.md` §5):** Under `ThemeTrustTier::Untrusted`, compare against the polarity-matched built-in baseline (`PRANGRI_DARK` or `PRANGRI_LIGHT`). Seal `focus_ring`, `focus_ring_outer`, `reduced_motion`, `cvd_safe`, and `DesignMetrics` safety floors (`border_focus_px >= 2`, `body_px >= 12`, every `line_height_*_px >= *_px`, `blur_px <= 48`, `spread_px <= 16`). Mismatches return `Err(ThemeValidationError::AntiSpoofRejected)`, and `try_apply_tokens` keeps the previous valid state.
* **Band 2 `C8` authority:** `pn_sbc::theme::build_theme_palette` owns the fixed Band 2 risk-tier slots (`Medium`/`High`/`Blocked` normal and all `CVD` capsule slots excluding theme-driven slots `0, 1, 2, 3, 7, 11, 15, 19, 23, 27, 31`).
* **Deterministic admission contrast matrix (`const SRGB_LINEAR_LUT: [f64; 256]`, matching `theme_toml.rs`):**
  * Pre-composite `bg_hover`, `bg_active`, and `bg_selection` over `bg_canvas` and `bg_elevated` using integer sRGB basis-point blending: `(fg * alpha_bps + bg * (10_000 - alpha_bps) + 5_000) / 10_000`.
  * Require WCAG `>= 4.5` for `fg_primary`, `fg_secondary`, and `fg_muted` over `bg_canvas` and `bg_elevated`.
  * Require APCA-W3 `|Lc| >= 60.0` for `fg_primary` and `fg_secondary`, and `|Lc| >= 45.0` for `fg_muted`, over `bg_canvas` and `bg_elevated`.
  * Require WCAG `>= 4.5` and APCA-W3 `|Lc| >= 60.0` for `fg_primary` and `fg_secondary` over all 6 pre-composited interactive backgrounds.
  * Require WCAG `>= 3.0` for `fg_disabled`, `border_default`, `border_strong`, and `focus_ring` over `bg_canvas` and `bg_elevated`.
  * Require WCAG `>= 4.5` for `accent_on_primary` over `accent_primary`, `accent_hover`, and `accent_active`, and WCAG `>= 3.0` for those three accents over `bg_canvas`.
  * Require `cvd_status_{pass,warn,fail,info}` over `bg_canvas` (`WCAG >= 4.5`) and `bg_elevated` (`WCAG >= 3.0`).
  * Require Machado (2009) severity `1.0` linear-RGB simulation (`PROTAN`, `DEUTAN`, `TRITAN` 3x3 matrices) -> OKLab `ΔE_OK >= 0.12` across all 6 `cvd_status_*` pairs.
* **Single-path `G13` wiring:** `crates/pn-shell/src/gates.rs` calls `audit_all_quantized_themes()`, `audit_all_quantized_themes_apca()` (24 Vyuha palettes / 48 states), and `pn_core::theme::audit_builtin_themes()` (`PRANGRI_DARK` and `PRANGRI_LIGHT`).
* **Portal token parity:** `verify_brand_token_parity` in `crates/pn-site/src/core/verify.rs` (`line 2037`) checks every field of `PRANGRI_DARK`, `PRANGRI_LIGHT`, and `PRANGRI_METRICS`. It converts TOML alpha floats via `(val * 10_000.0).round() as u16` and updates the minimum checked-key assertion.

---

### 3. Closed 10-Op `DisplayOp` Amendment, Integer SDF AA, and Zero-Alloc `pn_core::glyph`

Keep `DisplayOp` closed at 10 primitives (`PN-F-005`; `ADR-0014` in Stage 1 amends this rule):

* `DisplayOp::FillRect`: add `border_width_px: u16` and `border_argb: u32`.
* `DisplayOp::ShadowRect`: add `radius_px: u16`.
* `size_of::<DisplayOp>()` invariance: `GlyphSlab` holds a 40-byte payload, so these additions keep `size_of::<DisplayOp>() <= 48` (`Target`). A `pn-core` unit test verifies this bound.
* Wave 2/3 C11 ABI note: Existing Wave 2 and Wave 3 C11 render headers stay unchanged until Wave 3 `pn_render` migrates.

#### Deterministic Integer SDF Rasterizer (`crates/pn-render/src/sdf.rs`)

* Evaluate pixel centers on a half-pixel grid `(2*x + 1, 2*y + 1)` using `i64` coordinates (`Q8` scale = `256`) and `u64` squared distance with floor integer square root (`isqrt`).
* Map signed distance `d` linearly to coverage `[0..=255]` across `[-128, +128]` (`clamp((128 - d) * 255 / 256, 0, 255)`).
* Clamp `radius_px` to `min(rect.width, rect.height) / 2`.
* Compute inner-corner radius as `radius_px.saturating_sub(border_width_px)` when `border_width_px > 0`.
* Blend fill and border coverage in one pass per pixel so translucent fills never double-blend with borders. For pixels straddling both edges, compute `border_cov = outer_cov.saturating_sub(inner_cov)` and composite border over pre-blended fill.
* Evaluate rounded `ShadowRect` falloff across `radius_px + spread_px + blur_px` with linear decay across `blur_px`. Remove the axis-aligned `point_in_rect` interior cutout in `compositor.rs`.
* Implement rounded `ClipPush { rect, radius_px }` inside `SoftwareCompositor`. Cap active rounded clip masks at `MAX_ACTIVE_ROUNDED_CLIPS = 4`; degrade a 5th+ nested rounded clip to an axis-aligned rectangular clip.
* Skip SDF AA when `sdf_aa == false` or when `border_width_px == 0 && radius_px == 0`.

#### `SoftwareCompositor` and Zero-Alloc `pn_core::glyph`

* **Keep existing compositor wins:** Preserve `RgbaAtlas` (`DisplayOp::AtlasQuad`), existing UTF-8 `is_char_boundary` slicing in `draw_glyph_slab`, and `O(1)` `shaped_run_index`. Cap `shaped_runs` at `MAX_SHAPED_RUNS = 2_048`.
* **Keep `VectorTileCache` compiled unconditionally:** `desktop-vector-tiles` controls only the default capacity (`4 MiB` when enabled, `0` entries / `0 B` when disabled, `Target`).
* **AA toggle:** Add `pub fn set_sdf_aa(&mut self, enabled: bool)` and an `sdf_aa: bool` parameter on `new_with_tile_budget` (existing `new` defaults to `sdf_aa = true`).
* **Zero-allocation `pn_core::glyph`:**
  ```rust
  #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
  pub struct GlyphKey { pub codepoint: u32, pub font_role: u8, pub px_size_q4: u16, pub scale_q8: u16 }

  #[derive(Clone, Copy, Debug, PartialEq, Eq)]
  pub struct GlyphMetrics { pub width: u16, pub height: u16, pub bearing_x: i16, pub bearing_y: i16, pub advance_q8: u16 }

  #[derive(Clone, Copy, Debug, PartialEq, Eq)]
  pub enum GlyphError { BufferTooSmall { needed: usize }, UnsupportedCodepoint, InvalidScale }

  pub trait GlyphProvider: core::fmt::Debug {
      fn rasterize_into(&mut self, key: GlyphKey, dst_r8: &mut [u8]) -> Result<GlyphMetrics, GlyphError>;
      fn clone_box(&self) -> Box<dyn GlyphProvider>;
  }
  ```
* **Preserve `Clone + Debug`:** Implement `Clone` manually on `SoftwareCompositor` calling `self.glyph_provider.clone_box()`. Keep a fixed `MAX_GLYPH_SCRATCH_BYTES = 16_384` (`128x128` `R8`, `Target`) reusable scratch buffer inside `SoftwareCompositor`.
* **Single shared `8x16` routine:** Add `pub fn rasterize_8x16_into(ch: char, scale: u8, dst_r8: &mut [u8]) -> Option<(u16, u16)>` in `crates/pn-sbc/src/font.rs`. Both `pn_platform::keymap::Builtin8x16Rasterizer` and `pn_render::rom_glyph::Rom8x16Provider` delegate to it with zero new Cargo edges.
* **Compatibility adapter in `pn-platform/src/keymap.rs`:** Keep `GlyphKey`, `RasterizedGlyph`, `GlyphRasterizer`, and `Builtin8x16Rasterizer` as adapters over `pn_core::glyph::GlyphProvider` and `pn_sbc::font::rasterize_8x16_into`. Preserve all existing caller signatures.

---

### 4. Bounded `/play/studio/` (`pn_web` Reuse) and Offline `srx-gui showcase`

Arrows below show **runtime data flow** inside `/play/studio/` from Rust scene emission through `boot.js` to the browser `<canvas>`.

```mermaid
flowchart LR
    DL["SrxDisplayList (10 ops)"]
    C2D["pn_web::Canvas2dBackend"]
    Wire["DisplayListWireV1 (PNW1)"]
    Wasm["pn_island.wasm (Target cap)"]
    Boot["boot.js (Target cap)"]
    Dom["Canvas2D (DPR-native)"]
    Rom["pn-sbc 8x16 ROM"]
    Put["putImageData (640x360)"]

    DL --> C2D
    C2D --> Wire
    Wire --> Wasm
    Rom --> Wasm
    Wasm -->|"modes 1,2"| Boot
    Wasm -->|"mode 0"| Boot
    Boot --> Dom
    Boot --> Put
```

* **`pn_web::Canvas2dBackend` updates:** Align `Canvas2dOp::FillRect` (`+ border_width_px: u16, border_argb: u32`), `Canvas2dOp::ShadowRect` (`+ radius_px: u16`), and `Canvas2dOp::ClipRect(Rect, u16)`. Keep existing `set_glyph_buffer` and add `register_shaped_run(&mut self, run_id: u64, utf8: &str)` (`MAX_SHAPED_RUNS = 2_048`).
* **Bounded `DisplayListWireV1` (`crates/pn-web/src/wire.rs`):**
  * Public API: `pub fn encode_wire_v1(backend: &Canvas2dBackend, out: &mut Vec<u8>) -> Result<(), WireError>` (`MAX_STUDIO_CMD_BYTES = 65_536`, `Target`).
  * Header (`20 B`, little-endian): `magic: [u8; 4] = b"PNW1"`, `version: u16 = 1`, `flags: u16 = 0`, `op_count: u32`, `text_slab_offset: u32`, `text_slab_len: u32`.
  * Single-owner border inset in `wire.rs`: When `border_width_px > 0` and `2 * border_width_px < min(w, h)`, emit tag `0` fill inset by `border_width_px` plus inner stroke. When `2 * border_width_px >= min(w, h)`, emit a solid `border_argb` fill.
  * Op records (1-byte tag + little-endian fields; trailing UTF-8 text slab holds resolved `GlyphSlab` and `ShapedRun` strings):

| Tag | Op | Payload Fields (little-endian) | Payload Bytes |
| :---: | :--- | :--- | :---: |
| `0` | `FillRect` | `x:i32, y:i32, w:u32, h:u32, color:u32, radius:u16, border_w:u16, border_argb:u32` | `28` |
| `1` | `ShadowRect` | `x:i32, y:i32, w:u32, h:u32, spread:u16, blur:u16, radius:u16, pad:u16, color:u32` | `28` |
| `2` | `HairlineRule` | `x0:i32, y0:i32, x1:i32, y1:i32, color:u32` | `20` |
| `3` | `ClipPush` | `x:i32, y:i32, w:u32, h:u32, radius:u16, pad:u16` | `20` |
| `4` | `ClipPop` | *(none)* | `0` |
| `5` | `GlyphSlab` | `x:i32, y:i32, w:u32, h:u32, cols:u16, rows:u16, cw:u16, ch:u16, fg:u32, bg:u32, off:u32, len:u32` | `40` |
| `6` | `ShapedRun` | `x:i32, y:i32, w:u32, h:u32, fg:u32, off:u32, len:u32` | `28` |
| `7` | `ImeUnderline` | `x:i32, y:i32, w:u32, color:u32, dashed:u8, pad:u8[3]` | `20` |
| `8` | `AtlasQuad` | `dst_x:i32, dst_y:i32, dst_w:u32, dst_h:u32, tint:u32` *(tinted placeholder)* | `20` |
| `9` | `CachedVectorTile` | `x:i32, y:i32, w:u32, h:u32` *(no-op in `0 B` cache, `Target`)* | `16` |

* **Studio modes and WASM ABI (`crates/pn-island`, `crates/pn-island-sys`, `routes.rs`):**
  * Support only live Phase-S1 surfaces. Mode `0` renders `SBC` (`640x360`, `putImageData`). Modes `1` (`Desktop`) and `2` (`Web`) render `1280x720` logical coordinates at native DPR (`canvas.width = 1280 * dpr`, `canvas.height = 720 * dpr`, `ctx.setTransform(dpr, 0, 0, dpr, 0, 0)`).
  * Mode `0` resets `canvas.width = 640`, `canvas.height = 360`, and `ctx.setTransform(1, 0, 0, 1, 0, 0)`.
  * Keep 5-arg `studio_render` unchanged. Add `StudioEngine::set_surface(&mut self, surface_idx: u8)` and WASM exports `studio_set_surface(surface_idx: u32)`, `studio_cmd_ptr() -> *const u8`, and `studio_cmd_len() -> usize`.
  * Add `<select id="st-surf">` (`0` SBC, `1` Desktop, `2` Web) in `crates/pn-site/src/prangri/routes.rs`. Missing or out-of-range `#surf=` defaults to `0` (`SBC`).
  * `STUDIO_BOOT_JS` validates header magic, version, buffer bounds, and text-slab bounds before any `Canvas2D` call, sets `ctx.textBaseline = "top"` and explicit `font`, and runs only on DOM change events (`0 Hz` idle, `Target`).
* **Portal budgets:** `ISLAND_WASM_GZIP_HARD_CAP = 122_880` (`120 KiB` gzip, `Target`) and `ISLAND_BOOT_JS_GZIP_HARD_CAP = 4_096` (`4 KiB` gzip, `Target`) stay unchanged in `crates/pn-site/src/core/verify.rs`. Update the `boot.js` size unit test in `crates/pn-island/src/lib.rs` only if `STUDIO_BOOT_JS` stays `<= 4_096 B` gzip and `<= 8_192 B` raw (`Target`). Standard documentation routes (`script-src 'none'`) ship `0 B` JS/WASM (`Target`).
* **Offline showcase (`crates/pn-shell/src/showcase.rs`) vs PNG proofs (`crates/pn-site/src/prangri/proofs.rs`):**
  * Coordinate `showcase.rs` with open task `t-pn09-m4-verification`. Add `srx-gui showcase --verify` (`--json`, `--ppm-dir <dir>`). Render three deterministic presets using `PRANGRI_DARK` (bordered `FillRect` card with translucent hover/active fill, rounded `ShadowRect`, rounded `ClipPush`, `GlyphSlab` containing `'·'`): `sbc` (`640x360` px, `1x`, `sdf_aa = false`), `desktop` (`1280x720` px / `640x360` logical at `2x`, `sdf_aa = true`), and `web` (`1280x720` px / `640x360` logical at `2x`, `sdf_aa = true`).
  * Verify `RgbaSurface::fnv1a64()` golden hashes inside zero-dependency `pn-shell` (JSON keys: `preset`, `width`, `height`, `fnv1a64`, `passed`, formatted with existing `pn_shell::write_json_escaped`).
  * Generate and enforce compressed `<= 100 KiB` (`PROOF_PNG_HARD_CAP = 102_400`, `Target`) PNG proofs inside `crates/pn-site/src/prangri/proofs.rs` (which links `pn-shell` and `flate2`).

---

## Alternatives Considered

### Alternative A: Add `crates/pn-kit` (11th Workspace Crate) Now
* **Trade-off:** Adds an opaque handle registry and backend switching before Sharbh Track B exists. `pn_ffi::rollback::RuntimeBackend` already owns `SRX_GUI_BACKEND`. Deferring `pn-kit` keeps `[workspace.members]` at 10 crates until `e-pn09` M4 finishes.

### Alternative B: Freeze Six-Surface C11 Host ABI (`OsSurfaceLeafV1` / `abi/pn_host.h`) Now
* **Trade-off:** `e-pn11` (`ADR-0013`) already ships the opt-in `desktop-host` leaf spike. Freezing C11 vtables for unbuilt mobile and TV surfaces forces speculative callback machinery. Deferring them until Phase S2 lets real hosts shape the ABI.

### Alternative C: Ship `#[repr(C)]` `ThemePackV1` Binary Envelope and `cargo xtask theme compile`
* **Trade-off:** Prangri owns two static themes (`prangri-dark` and `prangri-light`), and Track A forbids Cargo coupling. A binary wire envelope and second flat TOML parser duplicate `crates/pn-site/src/core/theme_toml.rs` with zero current consumers. `pn-site check` verifies pure-Rust `const` tables for Phase-0 needs.

### Alternative D: Build a CPU Shelf-Packed Multi-Page `R8` `GlyphAtlas`
* **Trade-off:** All Phase-S1 text paths use `0 B` (`Target`) of `R8` atlas (`Rom8x16Provider`, SBC ROM, browser `Canvas2D` `fillText`). Building multi-page LRU eviction before linking a native OS font rasterizer adds complexity with no production consumer. Keep `RgbaAtlas` for `AtlasQuad` and defer `R8` pages until `PN-DEF-006`.

### Alternative E: Rewrite APCA-W3 and OKLab Contrast Math as Fixed-Point Integer LUTs Now
* **Trade-off:** Contrast auditing runs cold (once at theme validation or CI gate, not per pixel). Writing custom integer LUT approximations for multiple irrational exponents increases rounding-error risk before Wave 3 `.sn` migrates theme audits. Keep `SRGB_LINEAR_LUT` + `f64` math in Phase 0 and reserve integer fixed-point math for hot per-pixel SDF AA.

### Alternative F: Build a Separate `Canvas2D` Command Encoder in `crates/pn-island`
* **Trade-off:** Duplicating `pn_web::Canvas2dBackend` creates two lowering paths that drift on `DisplayOp` border, radius, and text updates. Reusing `pn_web::Canvas2dBackend` with `DisplayListWireV1` keeps one lowering path and prevents translucent border double-blending.

### Alternative G: Add a 23rd Live Gate Bit (`G-design-system-surfaces`)
* **Trade-off:** Adding one gate bit requires lockstep edits across `.srx/gates.yaml`, `pn-xtask`, `wave3/pn_shell/src/gates.sn`, `sn.lock`, `pn_shell_harness.c`, and soak harnesses. Extending existing `G13` plus running `srx-gui showcase --verify` and `pn-site check` gates every Phase-0/S1 invariant with zero `GateSuiteState` bit cost.

---

## Risks and Mitigations

| Risk | Impact | Mitigation |
| :--- | :--- | :--- |
| **HiDPI integer SDF overflow or clip cost** | Panics or slow frames on `4K` panels and deeply nested rounded clips. | Use `i64`/`u64` half-pixel SDF math, clamp `radius_px <= min(w, h) / 2`, and degrade a 5th+ rounded clip to rect clipping. |
| **Cargo `--no-default-features` unification** | `cargo check --workspace --no-default-features` silently keeps `desktop-vector-tiles` enabled. | Set `default-features = false` on `pn-render` in `pn-diff`, `pn-web`, and `pn-shell` with `default = ["desktop-vector-tiles"]`. |
| **`/play/studio/` WASM or JS budget overrun** | Exceeds `120 KiB` gzip WASM or `4 KiB` gzip `boot.js` (`Target`). | Disable `desktop-vector-tiles` in `pn-island`, skip `SoftwareCompositor`/`SignalGraph` in WASM, and verify with `pn-site check --island-dir`. |
| **Cross-OS `f64::powf` drift in APCA checks** | Borderline colors could pass on macOS and fail on Linux CI. | Use `const SRGB_LINEAR_LUT: [f64; 256]` for WCAG linearization; keep `PRANGRI_DARK`/`PRANGRI_LIGHT` contrast ratios above minimum floors with safety margin. |
| **Overlap with open `t-pn09-m4-verification`** | Concurrent edits on `showcase.rs` or `srx-gui.rs`. | Merge `t-pn09-m4-verification` first, or add presets directly into its `showcase` runner. |
| **`DisplayOp` caller churn across `pn-ffi` / `probes`** | Omitted callers break `cargo test` in excluded crates or fuzz targets. | Stage 1 lists every `DisplayOp::FillRect` / `ShadowRect` caller file found via `git grep` on `8ce83a4`. |

---

## Non-Functional Requirements

### Security and Anti-Spoofing
* `ThemeTrustTier::Untrusted` seals Band 2 fixed risk-tier palette authority, `focus_ring`, `focus_ring_outer`, `reduced_motion`, `cvd_safe`, and `DesignMetrics` safety floors (`border_focus_px >= 2`).
* `DisplayListWireV1` validates header magic, version, `op_count`, and UTF-8 text-slab bounds before any `Canvas2D` call.
* `STUDIO_BOOT_JS` forbids `requestAnimationFrame`, `setInterval`, `innerHTML`, and `eval(`.

### Performance, Memory, and Bundle Budgets
* **SBC tile cache:** `0 B` (`Target`) when the build disables `desktop-vector-tiles`.
* **Desktop tile cache:** `<= 4 MiB` (`Target`) default in `SoftwareCompositor`.
* **Glyph scratch buffer:** `16_384 B` (`128x128` `R8`, `Target`) inside `SoftwareCompositor`.
* **`/play/studio/` WASM:** `<= 120 KiB` gzip (`ISLAND_WASM_GZIP_HARD_CAP = 122_880`, `Target`).
* **`/play/studio/` `boot.js`:** `<= 4 KiB` gzip (`ISLAND_BOOT_JS_GZIP_HARD_CAP = 4_096`, `Target`) and `<= 8 KiB` raw (`Target`).
* **Standard portal routes:** `0 B` JS and `0 B` WASM (`Target`, `PN-AF-009`).
* **Site proof PNGs:** `<= 100 KiB` (`Target`, `PROOF_PNG_HARD_CAP = 102_400`, encoded by `pn-site`).
* **Studio idle rate:** `0 Hz` (`Target`, DOM event driven).

### Rollout, Compatibility, and Rollback
* Execute each stage in a dedicated Git worktree at `<worktree-dir>/prangri-<slug>` with signed atomic commits.
* Revert Stage 2 independently without breaking Stage 1 `DisplayOp` or `pn_core::theme` contracts.
* Existing `#t=18&cvd=&fmt=&risk=&view=` studio links omit `#surf=` and default safely to `SBC` (`surface_idx = 0`).

---

## Additional Resources

* [Brand Design](../brand/DESIGN.md)
* [Brand Tokens](../brand/tokens.toml)
* [Prangri Theme](../brand/themes/prangri.toml)
* [Component Architecture](./component-architecture.md)
* [Morph](./morph.md)
* [Architecture](./architecture.md)
* [Portal](./portal.md)
* [ADR-0003: Shulni Exclusive](../adr/0003-shulni-exclusive.md)
* [ADR-0004: Shulni Evolution](../adr/0004-shulni-evolution.md)
* [ADR-0005: Namespace and Governance](../adr/0005-namespace-and-governance.md)
* [ADR-0006: OS Leaf IME, DPI, and A11y](../adr/0006-os-leaf-ime-dpi-a11y.md)
* [ADR-0007: Air-Gap Proximity](../adr/0007-airgap-proximity.md)
* [ADR-0008: ABI Parity and Snapshot Replay](../adr/0008-abi-parity-and-snapshot-replay.md)
* [ADR-0009: Morph](../adr/0009-morph.md)
* [ADR-0010: Component Architecture](../adr/0010-component-architecture.md)
* [ADR-0011: Adaptive Fidelity Unification](../adr/0011-adaptive-fidelity-unification.md)
* [ADR-0012: Testing](../adr/0012-testing.md)
* [ADR-0013: Desktop Host and Staged Shulni](../adr/0013-desktop-host-and-staged-shulni.md)
* [C11 ABI Spec](../specs/abi.md)
* [Feature Freeze](../features/freeze.md)

---

## Future Improvements

A dedicated follow-on RFC (`design/pn-kit-and-host-abi.md`) covers deferred items once `e-pn09` M4 and `PN-DEF-006` land:

* `crates/pn-kit` export facade using a `#![forbid(unsafe_code)]` `PnBackendDriver` SPI trait, generational handle tables, and capacity caps.
* Six-surface `OsSurfaceLeafV1` host contract extending `e-pn11` `desktop-host` plus native `CoreText` / `Fontconfig` / `DirectWrite` providers.
* `FfiFaultRing` with sticky first-fault slot, saturating fault counter, and per-leaf circuit breakers.
* `#[repr(C)]` `ThemePackV1` binary wire envelope and `cargo xtask theme compile` for external Track B themes.
* Shelf-packed multi-page `R8` `GlyphAtlas` for live native OS font rasterizers.
* Fixed-point integer LUT APCA-W3 and OKLab contrast checks for Wave 3 `.sn` graduation.

---

## Detailed Implementation Plan

Submit two independent atomic PR stages in order. Each stage builds and passes its checkpoint before starting the next.

### Stage 1: Phase-0 Design Tokens, `DisplayOp` SDF AA, and Glyph Consolidation

#### Target Files to Create, Modify, or Delete

1. **Governance and Manifests**
   * `adr/0014-design-system-and-display-op-v2.md` (**Create**): Record the `PN-F-005` amendment (`DisplayOp::FillRect` border fields and `ShadowRect.radius_px`). Shift sequentially if a sibling PR claims `0014` first.
   * `adr/README.md` (**Modify**): Register `ADR-0014`.
   * `README.md` (**Modify**): Run `cargo xtask docs sync` to update `readme_inventory` ADR count.
   * `features/freeze.md` (**Modify**): Record the `PN-F-005` amendment note.
   * `brand/tokens.toml` (**Modify**): Add `[typography.scale]`, `[radii]`, `[borders]`, and flat scalar `[elevation]` keys from Section 2.
   * `brand/themes/prangri.toml` (**Modify**): Add the 5 `chrome` keys and update the 4 `[cvd_overlay.*]` status colors for both themes.

2. **`pn-core` Theme, `DisplayOp`, and Glyph Traits**
   * `crates/pn-core/src/theme.rs` (**Create**): Implement exact types, `SRGB_LINEAR_LUT`, `PRANGRI_DARK`, `PRANGRI_LIGHT`, `PRANGRI_METRICS`, `DesignSystem`, anti-spoofing floors, Machado checks, and `audit_builtin_themes()`.
   * `crates/pn-core/src/glyph.rs` (**Create**): Implement `GlyphKey`, `GlyphMetrics`, `GlyphError`, and `GlyphProvider: core::fmt::Debug` with `rasterize_into` and `clone_box`.
   * `crates/pn-core/src/display_list.rs` (**Modify**): Add `border_width_px: u16` and `border_argb: u32` to `DisplayOp::FillRect`, and `radius_px: u16` to `DisplayOp::ShadowRect`. Assert `size_of::<DisplayOp>() <= 48`.
   * `crates/pn-core/src/lib.rs` (**Modify**): Export `theme` and `glyph` modules.
   * `crates/pn-core/tests/core_contract.rs` (**Modify**): Pass `0` for new `DisplayOp` fields.

3. **`pn-sbc`, `pn-render`, and `pn-platform` Zero-Alloc Glyph & SDF**
   * `crates/pn-sbc/src/font.rs` (**Modify**): Add `pub fn rasterize_8x16_into(ch: char, scale: u8, dst_r8: &mut [u8]) -> Option<(u16, u16)>`.
   * `crates/pn-render/Cargo.toml` (**Modify**): Add `[features]` with `default = ["desktop-vector-tiles"]` and `desktop-vector-tiles = []`.
   * `crates/pn-render/src/sdf.rs` (**Create**): Implement `i64`/`u64` half-pixel SDF AA, inner-radius clamping, single-pass fill+border blending, and rounded `ShadowRect` (`radius_px + spread_px + blur_px`).
   * `crates/pn-render/src/rom_glyph.rs` (**Create**): Implement `Rom8x16Provider` using `pn_sbc::font::rasterize_8x16_into`.
   * `crates/pn-render/src/compositor.rs` (**Modify**): Keep `RgbaAtlas`, `is_char_boundary`, and `shaped_run_index`. Add `sdf_aa: bool` to `new_with_tile_budget`, `set_sdf_aa`, `set_glyph_provider`, `16_384 B` scratch slice, and manual `Clone`. Remove axis-aligned `ShadowRect` interior cutout. Cap rounded `ClipPush` at `4` (degrading 5th+ to rect). Cap `shaped_runs` at `2_048`.
   * `crates/pn-render/src/cell_backend.rs` (**Modify**): Update `DisplayOp::FillRect` and `ShadowRect` matches.
   * `crates/pn-render/src/lib.rs` (**Modify**): Export `sdf` and `rom_glyph` modules.
   * `crates/pn-render/tests/render_contract.rs` (**Modify**): Pass `0` for new `DisplayOp` fields.
   * `crates/pn-platform/src/keymap.rs` (**Modify**): Delegate `Builtin8x16Rasterizer` to `pn_sbc::font::rasterize_8x16_into` and implement `pn_core::glyph::GlyphProvider` adapter compatibility while keeping legacy signatures.

4. **Feature Forwarding and `DisplayOp` Callers**
   * `crates/pn-diff/Cargo.toml` (**Modify**): Set `default-features = false` on `pn-render`; add `default = ["desktop-vector-tiles"]` and `desktop-vector-tiles = ["pn-render/desktop-vector-tiles"]`.
   * `crates/pn-web/Cargo.toml` (**Modify**): Set `default-features = false` on `pn-render`; add `default = ["desktop-vector-tiles"]` and `desktop-vector-tiles = ["pn-render/desktop-vector-tiles"]`.
   * `crates/pn-shell/Cargo.toml` (**Modify**): Set `default-features = false` on `pn-render`; add `default = ["desktop-vector-tiles"]` and `desktop-vector-tiles = ["pn-render/desktop-vector-tiles"]`.
   * `crates/pn-web/src/canvas2d.rs` (**Modify**): Align `Canvas2dOp::FillRect`, `ShadowRect`, and `ClipRect(Rect, u16)`. Keep `set_glyph_buffer`; add `register_shaped_run` (`MAX_SHAPED_RUNS = 2_048`).
   * `crates/pn-web/src/host.rs` (**Modify**): Update `DisplayOp` constructors and pattern matches.
   * `crates/pn-web/tests/web_contract.rs` (**Modify**): Pass `0` for new `DisplayOp` fields.
   * `crates/pn-diff/src/swatch.rs` (**Modify**): Pass `0` for new `DisplayOp` fields.
   * `crates/pn-shell/src/gates.rs` (**Modify**): Pass `0` for new `DisplayOp` fields.
   * `crates/pn-shell/src/snapshot.rs` (**Modify**): Pass `0` for new `DisplayOp` fields and preserve JSON roundtrip compatibility.
   * `crates/pn-shell/src/workbench.rs` (**Modify**): Pass `0` for new `DisplayOp` fields.
   * `crates/pn-widgets/src/composites/split_tab_strip.rs` (**Modify**): Pass `0` for new `DisplayOp` fields.
   * `crates/pn-widgets/src/controls/action_list.rs` (**Modify**): Pass `0` for new `DisplayOp` fields.
   * `crates/pn-widgets/src/controls/text_field.rs` (**Modify**): Pass `0` for new `DisplayOp` fields.
   * `crates/pn-widgets/src/diff.rs` (**Modify**): Pass `0` for new `DisplayOp` fields.
   * `crates/pn-widgets/src/editor.rs` (**Modify**): Pass `0` for new `DisplayOp` fields.
   * `crates/pn-widgets/src/fidelity.rs` (**Modify**): Pass `0` for new `DisplayOp` fields.
   * `crates/pn-widgets/src/palette.rs` (**Modify**): Pass `0` for new `DisplayOp` fields.
   * `crates/pn-widgets/src/plan.rs` (**Modify**): Pass `0` for new `DisplayOp` fields.
   * `crates/pn-widgets/src/primitives/context.rs` (**Modify**): Pass `0` for new `DisplayOp` fields.
   * `crates/pn-widgets/src/primitives/viewport.rs` (**Modify**): Pass `0` for new `DisplayOp` fields.
   * `crates/pn-widgets/src/safety.rs` (**Modify**): Pass `0` for new `DisplayOp` fields.
   * `crates/pn-widgets/src/thread.rs` (**Modify**): Pass `0` for new `DisplayOp` fields.
   * `crates/pn-widgets/src/usage.rs` (**Modify**): Pass `0` for new `DisplayOp` fields.
   * `crates/pn-widgets/tests/core_controls_suite.rs` (**Modify**): Pass `0` for new `DisplayOp` fields.
   * `crates/pn-widgets/tests/primitives_suite.rs` (**Modify**): Pass `0` for new `DisplayOp` fields.
   * `crates/pn-ffi/examples/srx_gui_desktop.rs` (**Modify**): Pass `0` for new `DisplayOp` fields.
   * `crates/pn-ffi/src/desktop_host/window.rs` (**Modify**): Pass `0` for new `DisplayOp` fields.
   * `crates/pn-ffi/tests/desktop_host_contract.rs` (**Modify**): Pass `0` for new `DisplayOp` fields.
   * `crates/pn-ffi/tests/dual_run_parity.rs` (**Modify**): Pass `0` for new `DisplayOp` fields.
   * `crates/pn-ffi/tests/hostile_input_fuzz_smoke.rs` (**Modify**): Pass `0` for new `DisplayOp` fields.
   * `crates/pn-ffi/tests/wave3_dual_run_parity.rs` (**Modify**): Pass `0` for new `DisplayOp` fields.
   * `probes/graduation/src/w1_w5.rs` (**Modify**): Pass `0` for new `DisplayOp` fields.
   * `probes/web/src/lib.rs` (**Modify**): Pass `0` for new `DisplayOp` fields.
   * `fuzz/fuzz_targets/display_list_compositor.rs` (**Modify**): Pass `0` for new `DisplayOp` fields.

---

### Stage 2: Phase-S1 `G13` Wiring, Offline Showcase, `pn-site` Proofs, and `/play/studio/` Playback

#### Target Files to Create, Modify, or Delete

5. **`G13` Integration, Offline Showcase, and `pn-site` PNG Proofs**
   * `crates/pn-shell/src/gates.rs` (**Modify**): Extend `G13` to call `audit_all_quantized_themes_apca()` and `pn_core::theme::audit_builtin_themes()`.
   * `crates/pn-shell/src/lib.rs` (**Modify**): Export `showcase` module (reusing existing `write_json_escaped`).
   * `crates/pn-shell/src/showcase.rs` (**Create**): Add deterministic `sbc` (`640x360`, `1x`), `desktop` (`1280x720`, `2x`), and `web` (`1280x720`, `2x`) presets. Verify `RgbaSurface::fnv1a64()` golden hashes; support `--json` and `--ppm-dir <dir>`.
   * `crates/pn-shell/src/bin/srx-gui.rs` (**Modify**): Register `showcase --verify` (`--json`, `--ppm-dir <dir>`).
   * `crates/pn-site/src/prangri/proofs.rs` (**Modify**): Encode showcase frames with `flate2` and enforce `PROOF_PNG_HARD_CAP = 102_400` (`<= 100 KiB`, `Target`).

6. **Bounded `DisplayListWireV1` and `/play/studio/` Playback**
   * `crates/pn-web/src/wire.rs` (**Create**): Implement `encode_wire_v1` (`PNW1`, tags `0..=9`, `MAX_STUDIO_CMD_BYTES = 65_536`) with pre-inset border lowering and resolved UTF-8 text slab.
   * `crates/pn-web/src/lib.rs` (**Modify**): Export `wire` module.
   * `crates/pn-island/Cargo.toml` (**Modify**): Add `pn-web = { path = "../pn-web", version = "0.0.1", default-features = false }` (`pn-core` is already present).
   * `crates/pn-island/src/lib.rs` (**Modify**): Add `StudioEngine::set_surface(&mut self, surface_idx: u8)` and emit `DisplayListWireV1` for modes `1` and `2`. Keep `0 Hz` idle (`Target`) and enforce `boot.js` raw and gzip caps.
   * `crates/pn-island/src/boot.rs` (**Modify**): Parse `#surf=` (default `0`), resize backing store by DPR, validate `PNW1` bounds, and replay `Canvas2D` ops.
   * `crates/pn-island-sys/src/lib.rs` (**Modify**): Export `studio_set_surface(surface_idx: u32)`, `studio_cmd_ptr() -> *const u8`, and `studio_cmd_len() -> usize`. Keep 5-arg `studio_render`.
   * `crates/pn-site/src/prangri/routes.rs` (**Modify**): Add `<select id="st-surf">` (`0` SBC, `1` Desktop, `2` Web) inside `render_studio_page`.
   * `crates/pn-site/src/core/verify.rs` (**Modify**): Extend `verify_brand_token_parity` (`line 2037`) to verify every field of `PRANGRI_DARK`, `PRANGRI_LIGHT`, and `PRANGRI_METRICS`. Keep `ISLAND_WASM_GZIP_HARD_CAP = 122_880` and `ISLAND_BOOT_JS_GZIP_HARD_CAP = 4_096`.

7. **Plan and Changelog Sync**
   * `plan/epics/e-pn12-design-system-substrate.md` (**Create**): Add epic `e-pn12-design-system-substrate`.
   * `plan/tasks/t-pn12-phase0-tokens-sdf.md` (**Create**): Add Stage 1 task record.
   * `plan/tasks/t-pn12-s1-studio-gates.md` (**Create**): Add Stage 2 task record.
   * `plan/README.md` (**Modify**): Register `e-pn12` and `t-pn12` entries.
   * `CHANGELOG.d/20261227-design-system-substrate.md` (**Create**): Record Stage 1 and Stage 2 changes.

---

### Verification Plan

#### Stage 1 Checkpoint

* `cargo check --workspace --no-default-features` — verifies zero-tile-cache compilation without feature-unification leaks.
* `cargo check -p pn-render --no-default-features` — verifies standalone `pn-render` builds with `0 B` tile cache (`Target`).
* `cargo test --workspace` — runs all workspace unit and integration tests.
* `cargo test --manifest-path crates/pn-site/Cargo.toml` — verifies `pn-site` builds against updated brand manifests and crates.
* `cargo test --manifest-path crates/pn-ffi/Cargo.toml` — verifies excluded `pn-ffi` compiles without errors.
* `cargo test --manifest-path crates/pn-ffi/Cargo.toml --features link-wave3` — runs `wave3_dual_run_parity.rs` when Wave 3 artifacts are present.
* `cargo check --manifest-path probes/graduation/Cargo.toml` — verifies `probes/graduation` compiles with updated `DisplayOp`.
* `cargo check --manifest-path probes/web/Cargo.toml` — verifies `probes/web` compiles with updated `DisplayOp`.
* `cargo xtask docs check` — verifies `ADR-0014`, `README.md` inventory sync, and doc links.
* Required Stage 1 unit tests:
  * `pn_core::theme`: `anti_spoof_rejects_focus_ring_override`, `anti_spoof_rejects_focus_px_zero`, `try_apply_tokens_retains_previous_on_error`, `prangri_dark_light_pass_wcag_apca_machado`, `alpha_precomposited_interactive_states_pass`.
  * `pn_core::display_list`: `display_op_size_within_48_bytes`.
  * `pn_render::sdf`: `sdf_4k_panel_and_192px_radius_do_not_overflow`, `border_width_ge_radius_clamps_inner_radius_zero`, `translucent_fill_with_opaque_border_zero_double_blend`, `rounded_shadow_includes_spread_and_interior`, `rounded_clip_5th_degrades_to_rect`.
  * `pn_render::compositor`: `atlas_quad_uses_rgba_atlas`, `shaped_runs_caps_at_2048`.
  * `pn_platform::keymap`: `legacy_glyph_key_adapter_matches_rom_8x16`.

#### Stage 2 Checkpoint

* `cargo test --workspace` — verifies `G13` and `showcase` modules pass.
* `cargo run -p pn-shell --bin srx-gui -- gates --json` — verifies extended `G13` passes all 24 `pn-sbc` palettes (`48` states) plus `PRANGRI_DARK` and `PRANGRI_LIGHT`.
* `cargo run -p pn-shell --bin srx-gui -- showcase --verify --json` — verifies golden `fnv1a64` hashes across `sbc`, `desktop`, and `web`.
* `cargo test --manifest-path crates/pn-island/Cargo.toml` — verifies `DisplayListWireV1` bounds, `#surf=` default, and `boot.js` safety assertions.
* `cargo build --manifest-path crates/pn-island-sys/Cargo.toml --target wasm32-unknown-unknown --release` — builds `pn_island_sys.wasm`.
* `cargo run --manifest-path crates/pn-island/Cargo.toml --bin pn-island-boot -- --out /tmp/pn-studio-stage/boot.js` — emits `boot.js` to staging dir.
* `cp crates/pn-island-sys/target/wasm32-unknown-unknown/release/pn_island_sys.wasm /tmp/pn-studio-stage/pn_island.wasm` — stages `pn_island.wasm` for portal check.
* `cargo run --manifest-path crates/pn-site/Cargo.toml --release -- check --repo . --island-dir /tmp/pn-studio-stage --target website` — verifies `<= 120 KiB` gzip WASM (`Target`), `<= 4 KiB` gzip `boot.js` (`Target`), and SRI tags.
* `cargo xtask docs check` — verifies document structure and links.
* `cargo xtask plan check` — verifies acyclic `e-pn12` / `t-pn12` DAG.
* `cargo xtask agents check` — verifies Core 7 runtime sync.
* `cargo xtask gates check` — verifies the **22**-gate registry stays unchanged.
* `cargo xtask changelog check` — verifies `CHANGELOG.d/20261227-design-system-substrate.md`.
* `cargo xtask site check` — verifies `website` and `gh-pages` builds (`0 B` JS/WASM on standard routes, `Target`).
* Required Stage 2 unit tests:
  * `pn_web::wire`: `wire_rejects_bad_magic_and_truncated_slab`, `wire_handles_atlas_quad_and_vector_tile_safely`, `wire_pre_insets_translucent_border`, `wire_resolves_shaped_run_text_offset`.
  * `pn_island`: `missing_surf_hash_defaults_to_sbc`, `out_of_range_surface_idx_clamps_to_sbc`, `studio_cmd_stream_respects_64k_cap`.
  * `pn_site::core::verify`: `verify_brand_token_parity_passes_full_tokens`, `verify_brand_token_parity_rejects_drift`.
  * `pn_site::prangri::proofs`: `showcase_proof_pngs_under_100_kib`.
