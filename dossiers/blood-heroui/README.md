# BloodHeroUI (Blood) — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** A — Language / DSL + GUI Co-Evolution
* **Canonical Verdict:** `Supersede`
* **License:** `Apache-2.0` (`ISC`/`MIT` Lucide icons; bundles `OFL-1.1` Inter font — excluded)
* **Upstream:** https://github.com/Porabuild/BloodHeroUI

## Overview and Evolutionary Lineage

**BloodHeroUI** (v0.1.3) is a component suite built on `anomalyco/blood` (`pkg/ui` v0.0.23). It provides `74` HeroUI v3.2.9 controls and `245` Lucide icons (`ISC`/`MIT`).

Its upstream tree bundles `assets/inter/inter-latin.woff2` under `OFL-1.1`. Prangri excludes that font (`bundled_ofl_bytes = 0`) and copies zero BloodHeroUI code, shaders, or SVG assets.

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | Tooling only | Blood build and replay scripts. |
| TUI | None | GPU canvas UI only. |
| Desktop GUI | Active | Native windowing via Blood `pkg/ui`. |
| IDE | Component showcase | Demo gallery only; no ADE workbench. |
| Web | None | No `wasm32` `Canvas2D` or DOM mirror. |
| Mobile / Tablet | None | No touch-sheet or soft-keyboard contract. |
| TV | None | No overscan or D-pad SCC focus grid. |
| SBC / MCU | None | No `RGB565`/`C8` KMS path or `0 B` tile cap. |

### Confirmed `Blood` 0.0.23 Engine Limits (`U1`–`U6`)

| ID | Upstream Defect | Prangri Design Lesson |
| :--- | :--- | :--- |
| `U1` | `cmds.focus` clears `pointer_focus`, flashing rings after clicks. | Track `FocusModality` explicitly in `FocusScope` and overlays. |
| `U2` | Editable fields always show GPU focus rings on click. | Render caret and border only on `Pointer` input. |
| `U3` | Focus outset (`3.5 pt`), width (`1.5`), and ink are hardcoded. | Read focus geometry and ink from theme tokens (`C8Palette`). |
| `U4` | Scalar `border_w` only; no per-side borders or `text_decoration`. | Keep per-side border and decoration hooks in `M1` tokens. |
| `U5` | RTL `directed_slot` swaps padding but skips `CornerRadii` and alignment. | Mirror padding, radii, alignment, and arrows together later. |
| `U6` | Light switch renders a black thumb on crimson (`1.66:1` Reported). | Audit all `44` post-`RGB565` states with OKLab in `G13`. |

## How Prangri Surpasses or Uses This

### 1. What Makes BloodHeroUI Effective Today

BloodHeroUI demonstrates disciplined collection filtering, overlay generation tracking, replay harnesses, and transparent documentation of upstream engine defects (`U1`–`U6`). Its explicit separation between `Pointer` and `Keyboard` focus intent prevents noisy click rings on desktop controls.

### 2. How Prangri Outperforms or Uses It

Prangri extracts clean-room architecture lessons only (`FocusModality`, `mount_generation >= 1`, `LocalEditGuard`, folded substring search, integer `fg_iou_ppm`, and zero-RAM compositor fast paths). Unlike BloodHeroUI, Prangri serves six surfaces from `512 MiB` SBCs (`<= 32 MiB` `VmRSS` `Target`) to `<= 2.0 MiB` gzip Web (`Target`) with `0 Hz` idle dormancy (`PN-AF-007`, `Target`).

### 3. Structural Weaknesses Prangri Refuses to Inherit

Prangri rejects bundled `OFL-1.1` fonts (`bundled_ofl_bytes = 0`), consumer CRUD bloat (`74` controls), hardcoded focus metrics (`U3`), and single-surface desktop assumptions. Prangri also rejects non-Rust verification scripts (`scripts/`).

## SWOT Analysis

* **Strengths:** Thorough upstream defect log (`U1`–`U6`), `Apache-2.0` core, large HeroUI-aligned control catalog, replay testing mindset.
* **Weaknesses:** Bundled `OFL-1.1` Inter font, desktop-only Blood runtime, no SBC/TV/Web targets, no OKLab post-`RGB565` contrast gate (`U6`).
* **Opportunities:** Validates explicit `FocusModality`, mount-scoped accessibility guards, and foreground-mask IoU checks for Prangri.
* **Threats:** Rapid visual demos in new DSL ecosystems can attract UI authors who overlook accessibility or multi-surface limits.

## STRIDE Threat Model

* **License drift:** Bundled `OFL-1.1` font files (`inter-latin.woff2`) break strict `Apache-2.0`/`MIT` SPDX audits.
* **Stale accessibility spoofing:** Re-mounted overlays reusing widget keys can accept stale accessibility edits without monotonic `mount_generation >= 1` guards.
* **Focus-ring concealment:** Suppressing focus rings on `Pointer` input without high-contrast or TV overrides hides keyboard focus from users.

## Competitive Positioning and TCO

Zero license fee, but high porting and compliance cost for teams that need `Web`, `Mobile / Tablet`, `TV 10-foot`, or `512 MiB` SBC targets. Removing bundled `OFL-1.1` assets and rebuilding missing `AccessKit` or IME contracts raises total ownership cost.

## Jobs-to-be-Done, Personas, and Switching Costs

Targets developers already writing `Blood` applications who want HeroUI-styled desktop controls. Switching away requires replacing `74` consumer widgets and the Blood event loop; Prangri overlaps only on ADE and multi-surface core controls.

## Failure-Mode and Effects Analysis (FMEA)

* **Contrast regression on light-mode controls (`U6`):** Mitigated in Prangri by `G13` auditing all `44` quantized states with OKLab `Delta E OK >= 0.12`.
* **Pointer focus ring flash (`U1`/`U2`):** Mitigated in Prangri by explicit `FocusModality` policy in `pn-widgets` with `HcDark`, `HcLight`, and `TV 10-foot` overrides.
* **Partial RTL mirror bug (`U5`):** Deferred until RTL enters scope with one unified mirror policy for padding, radii, alignment, and arrows.

## Go-to-Market (GTM) Strategy

* **Rival wedge:** BloodHeroUI offers a familiar HeroUI v3 visual catalog to early `Blood` adopters.
* **Prangri counter-wedge:** Win teams that require six-surface reach, `bundled_ofl_bytes = 0` SPDX hygiene, `44`-state `G13` contrast proofs, and `0 Hz` dormant idle (`Target`).
* **Adoption hook:** Publish verifiable pure-Rust `pn-diff` foreground IoU checks, zero-allocation steady-state tests, and clean-room `Apache-2.0` packaging.
