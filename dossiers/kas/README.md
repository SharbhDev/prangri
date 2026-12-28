# KAS (Rust) — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** B — Flagship IDE / Desktop-Driven Rust Toolkits
* **Canonical Verdict:** `Supersede`
* **License:** `Apache-2.0` (Rust)
* **Upstream:** https://github.com/kas-gui/kas

## Overview and Evolutionary Lineage

**KAS** is a stateful, pure-Rust retained widget toolkit built around explicit data-clerk models, procedural macros, and `wgpu` rendering. It integrates `kas-text` for font layout and shaping while emphasizing type-safe widget hierarchies and event-driven redraws.

KAS demonstrates that retained Rust widgets can achieve clean `Apache-2.0` licensing and disciplined state-driven invalidation without borrowing heavyweight C++ browser engines.

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | None | Graphical desktop toolkit only. |
| TUI | None | GPU raster rendering only. |
| Desktop GUI | Primary | Native desktop windows backed by `winit` and `wgpu`. |
| IDE | Limited | General widgets; lacks full ADE docking and PTY architecture. |
| Web | None | No `<= 2.0 MiB` zero-`wgpu` Web host (`Target`). |
| Mobile / Tablet | None | No native touch-sheet or soft-keyboard contract. |
| TV | None | Lacks `10-foot` overscan and Tarjan SCC focus grid. |
| SBC / MCU | None | `wgpu` dependency misses `512 MiB` `RGB565`/`C8` KMS/DRM floor. |

## How Prangri Surpasses or Uses This

### 1. What Makes KAS Effective Today

KAS uses `Apache-2.0` licensing, explicit data-clerk state separation, and retained widget trees that redraw only when state changes. Its `kas-text` layout work validates careful Rust text measurement and line wrapping outside C++ frameworks.

### 2. How Prangri Outperforms or Uses It

Prangri matches KAS's `Apache-2.0` posture and event-driven redraw discipline while eliminating desktop-only `wgpu` coupling. Prangri ships zero-dependency pure-Rust oracle crates that evolve into Shulni (`.sn`) behind flat-slab C11 seams. One architecture serves `512 MiB` SBCs (`<= 32 MiB` `VmRSS` `Target`), `<= 2.0 MiB` gzip Web (`Target`), `10-foot` TVs, and `120 Hz` desktops.

### 3. Structural Weaknesses Prangri Refuses to Inherit

Prangri rejects heavy procedural-macro compile costs, `wgpu`-only rendering paths, and single-maintainer bus-factor exposure. Prangri also refuses to omit sealed Safety Capsules (`INV-GUI-08`), `INV-GUI-02` clipboard quarantine, or deterministic `pn-diff` visual regression gates.

## SWOT Analysis

* **Strengths:** Clean `Apache-2.0` license, stateful retained architecture, explicit data-clerk model, dedicated `kas-text` shaping crate.
* **Weaknesses:** Small contributor base, `wgpu`-coupled renderer, no Web/Mobile/TV/SBC surfaces, slower macro-heavy authoring ergonomics.
* **Opportunities:** Validates retained invalidation and `Apache-2.0` pure-Rust widget separation for desktop applications.
* **Threats:** Ecosystem fragmentation among niche Rust GUI crates splits contributor attention and stalls long-term maintenance.

## STRIDE Threat Model

* **Supply-Chain / Maintenance Risk:** Small contributor bases increase exposure to unpatched transitive dependencies in `winit`, `wgpu`, or text crates. Prangri isolates zero-dependency oracle crates and enforces a closed eight-license SPDX allowlist.
* **Tampering / Spoofing:** Standard retained widgets lack sealed `Band 2` Safety Capsules (`INV-GUI-08`) and `INV-GUI-02` clipboard/control-escape quarantine.
* **Denial of Service:** Unbounded GPU pipeline allocations fail on headless or `512 MiB` boards without CPU/software fallback clamping.

## Competitive Positioning and TCO

Zero license fee under `Apache-2.0`. Adoption risk and maintenance TCO remain high for production teams because of the narrow contributor base and absence of Web, Mobile, TV, and SBC backends.

## Jobs-to-be-Done, Personas, and Switching Costs

Targets Rust developers seeking a traditional stateful desktop widget library with explicit MVC-style data clerks under `Apache-2.0`. Switching costs stay moderate for small desktop apps but climb as custom `#[widget]` macros spread across codebases.

## Failure-Mode and Effects Analysis (FMEA)

* **Ecosystem stagnation / bus factor:** Mitigated in Prangri by anchoring adoption to Sharbh as flagship host and isolating portable `pn-*` crates.
* **GPU backend incompatibility on headless/SBC hosts:** Mitigated in Prangri by CPU-first software rasterization, `RGB565`/`C8` KMS/DRM targets, and automatic fallback clamping.
* **Macro complexity slowing compile-edit cycles:** Mitigated in Prangri by explicit flat Rust and `.sn` builders without heavy proc-macro layers.

## Go-to-Market (GTM) Strategy

* **Rival wedge:** KAS offers pure-Rust stateful desktop widgets with clean `Apache-2.0` licensing.
* **Prangri counter-wedge:** Deliver `Apache-2.0` six-surface reach, zero-dependency core crates, `23` automated verification gates, and active Sharbh ADE backing.
* **Adoption hook:** Publish reproducible `pn-site` static proof galleries, zero-alloc steady-state benchmarks, and C11 ABI parity checks.
