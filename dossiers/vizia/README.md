# Vizia — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** B — Flagship IDE / Editor / Desktop-Driven Rust Toolkits
* **Canonical Verdict:** `Supersede`
* **License:** `MIT` (check transitive Skia/`femtovg` and `Unicode-3.0` deps)
* **Upstream:** https://github.com/vizia/vizia

## Overview and Evolutionary Lineage

**Vizia** is a declarative, reactive desktop GUI framework written in Rust. It pairs `morphorm` layout with reactive lens bindings, CSS-subset styling, and Skia or `femtovg` rendering backends. Audio plugins and desktop developer tools adopt Vizia for styled native interfaces without Chromium.

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | None | Graphical UI toolkit only. |
| TUI | None | Not supported. |
| Desktop GUI | Primary | macOS, Linux, and Windows via `winit` or `baseview`. |
| IDE | Partial | Suited to inspector panels; lacks editor-grade diff and PTY cores. |
| Web | Limited | Secondary target; carries heavy graphics backend weight. |
| Mobile / Tablet | None | Desktop-first pointer and window model. |
| TV | None | Lacks `10-foot` overscan and SCC focus engine. |
| SBC / MCU | None | Skia/`femtovg` stack misses `<= 32 MiB` SBC floor (`Target`). |

## How Prangri Surpasses or Uses This

### 1. What Makes Vizia Effective Today
Vizia demonstrates clean reactive lens bindings and a concise CSS-subset token cascade in pure Rust. Audio and desktop developers style custom widgets predictably without embedding a browser engine.

### 2. How Prangri Outperforms or Uses It
Prangri studies Vizia's reactive lens propagation and semantic token cascade as clean-room references for `brand/tokens.toml` and `ComponentTokens`. Prangri ships ten zero-dependency pure-Rust oracle crates (`Apache-2.0`) evolving into Shulni (`.sn`) behind `StranglerSeam`. It targets `<= 32 MiB` SBC `VmRSS` (`Target`), `<= 2.0 MiB` gzip Web (`Target`), `0 Hz` idle dormancy (`Target`), and sealed `44`-state `CVD` Safety Capsules.

### 3. Structural Weaknesses Prangri Refuses to Inherit
Heavy Skia or OpenGL (`femtovg`) backend coupling, CSS-parser overhead inside the runtime core, missing `512 MiB` SBC support, and absent `INV-GUI-08` modal occlusion or `INV-GUI-02` clipboard quarantine.

## SWOT Analysis

* **Strengths:** Clean `MIT` license, reactive lens state model, readable CSS-subset styling, `baseview` plugin embedding.
* **Weaknesses:** Heavy rendering backends, no SBC or TV floor, limited Web bundle optimization, smaller ecosystem than `gpui` or `iced`.
* **Opportunities:** Validates token-driven theming and targeted state invalidation for `pn-layout` and `ComponentTokens`.
* **Threats:** Audio and plugin niches may standardize on Vizia even if broader ADE tools stay on `gpui`.

## STRIDE Threat Model

* **Supply chain:** Optional Skia (`skia-safe`) and transitive text crates introduce C++ build risk and `Unicode-3.0` allowlist conflicts.
* **Spoofing / Tampering:** Applications must enforce clipboard quarantine (`INV-GUI-02`), Lane B text sanitization, and unoccludable `SafetyModal` focus traps themselves.

## Competitive Positioning and TCO

Zero runtime license fee under `MIT`. Higher multi-surface TCO when teams also need `512 MiB` SBCs, `<= 2.0 MiB` Web apps (`Target`), or deterministic pixel-diff CI gates.

## Jobs-to-be-Done, Personas, and Switching Costs

Targets Rust desktop and audio-plugin authors who want CSS-like theming without Electron. Prangri keeps domain logic behind `StranglerSeam`, so teams adopt `pn-sbc` and `pn-web` without rewriting app models.

## Failure-Mode and Effects Analysis (FMEA)

* **CSS cascade drift on constrained displays:** Dynamic runtime stylesheets degrade predictably on SBCs. Prangri quantizes `ComponentTokens` directly into `C8Palette` slots verified by `G13`.
* **Backend bloat:** C++ Skia breaks small embedded images. Prangri isolates desktop leaves behind `pn-ffi` opt-in `desktop-host`.

## Go-to-Market (GTM) Strategy

* **Rival wedge:** Vizia appeals to Rust desktop and plugin developers seeking lightweight declarative styling.
* **Prangri counter-wedge:** Deliver zero-dependency pure-Rust and Shulni (`.sn`) widgets spanning SBC, Web, TV, and desktop with automated `G13`/`G14` proofs.
* **Adoption hook:** Publish deterministic `pn-diff` swatch sheets and `srx-gui` gate proofs across all `44` theme/`CVD` states.
