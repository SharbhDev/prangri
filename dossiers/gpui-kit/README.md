# GPUI Kit — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** B — Flagship IDE / Editor / Desktop-Driven Rust Toolkits
* **Canonical Verdict:** `Foundation`
* **License:** `Apache-2.0` code (`CC BY 4.0` docs/illustrations; inherits `gpui` `cbindgen` build-dep patch rule)
* **Upstream:** https://github.com/longbridge/gpui-kit

## Overview and Evolutionary Lineage

Longbridge built **GPUI Kit** (formerly `gpui-component`) as a desktop UI component library on top of Zed's `gpui` framework. It provides docking layouts, virtualized tables, forms, modals, theming, and markdown or code viewers for Rust desktop tools.

Software code ships under `Apache-2.0`, while documentation prose and illustrations use `CC BY 4.0`. Default themes rely on host system fonts through `gpui_platform` with `font-kit` enabled. Reclassify this dossier to `Disqualified` if a transitive `cargo deny` SPDX audit detects copyleft code or bundled `OFL-1.1` font binaries.

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | None | Desktop widget library only. |
| TUI | None | Not supported. |
| Desktop GUI | Primary | Targets macOS, Windows, and Linux via `gpui`. |
| IDE | Strong | Ships docking panels, virtual tables, modals, and code viewers. |
| Web | Heavy | Inherits the `gpui` WASM footprint (~`23 MB` *Reported*). |
| Mobile / Tablet | None | Desktop-first pointer and window model. |
| TV | None | Lacks `10-foot` overscan and SCC focus engine. |
| SBC / MCU | None | Requires `gpui` GPU stack; misses `<= 32 MiB` SBC floor (`Target`). |

## How Prangri Surpasses or Uses This

### 1. What Makes GPUI Kit Effective Today
It proves reusable `Apache-2.0` docking, virtual table, and form patterns on top of `gpui`. Teams build desktop developer tools faster than starting from raw `gpui` primitives.

### 2. How Prangri Outperforms or Uses It
Prangri uses `gpui-kit` as a clean-room Track A architectural reference for docking and virtual-table ergonomics. Prangri ships ten zero-dependency pure-Rust crates (`Apache-2.0`) evolving into Shulni (`.sn`) behind `StranglerSeam`. Prangri covers gaps `gpui-kit` omits: `<= 32 MiB` SBC `VmRSS` (`Target`), `<= 2.0 MiB` gzip Web (`Target`), `0 Hz` idle dormancy (`Target`), and sealed `44`-state `CVD` Safety Capsules.

### 3. Structural Weaknesses Prangri Refuses to Inherit
Dependency coupling to `gpui` and `font-kit`, `cbindgen` build-dep hygiene inherited from upstream `gpui`, heavy WASM output, and no built-in `INV-GUI-08` modal occlusion or `K-INV-12` scrubbing.

## SWOT Analysis

* **Strengths:** `Apache-2.0` code license, desktop docking widgets, virtual tables, active `gpui` ecosystem alignment.
* **Weaknesses:** Inherits `gpui` Web and SBC limits, requires host font fallback, lacks sealed Safety Capsules and zero-JS Web mode.
* **Opportunities:** Gives Sharbh Track A a clear widget reference while Prangri proves its own zero-dependency core.
* **Threats:** Tight upstream coupling to `gpui` internal APIs can raise upgrade churn across releases.

## STRIDE Threat Model

* **Supply chain:** Inherits `gpui_platform_apple` `cbindgen` (`MPL-2.0`) risk unless patched; future releases must pass transitive `cargo deny` audits for copyleft or `OFL-1.1` fonts.
* **Spoofing / Tampering:** Applications must add clipboard quarantine (`INV-GUI-02`), Lane B sanitization, and protected `SafetyModal` focus traps outside widget defaults.

## Competitive Positioning and TCO

Zero runtime license fee for desktop Rust apps built on `gpui`. Higher cross-surface TCO if teams also need `512 MiB` SBCs, `<= 2.0 MiB` Web apps (`Target`), or headless deterministic CI gates.

## Jobs-to-be-Done, Personas, and Switching Costs

Targets Rust teams building desktop financial, data, or ADE tools on `gpui`. Keeping domain logic above `StranglerSeam` keeps switching costs low when moving from Track A `gpui` hosts to Prangri.

## Failure-Mode and Effects Analysis (FMEA)

* **Missing Linux fallback fonts:** Host font lookup can drop glyphs on minimal Linux images. Prangri embeds a clean-room `8x16` monochrome font ROM (`PN-F-021`).
* **Transitive license drift:** Bundled icons, docs, or fonts could introduce `OFL-1.1` or copyleft terms. Mitigate via `cargo deny` gates and immediate reclassification to `Disqualified`.

## Go-to-Market (GTM) Strategy

* **Rival wedge:** Longbridge drives adoption with turnkey desktop widgets for fast `gpui` application delivery.
* **Prangri counter-wedge:** Offer clean-room `StranglerSeam` widgets that span desktop, `<= 2.0 MiB` zero-`wgpu` Web (`Target`), and `<= 32 MiB` SBCs (`Target`) with zero extra license risk.
* **Adoption hook:** Publish deterministic `pn-diff` and `srx-gui` gate proofs so teams verify cross-surface parity before switching from Track A widgets.
