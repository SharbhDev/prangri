# Ribir — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** A — Language / DSL + GUI Co-Evolution
* **Canonical Verdict:** `Supersede`
* **License:** `MIT` (check transitive `wgpu` and `Unicode-3.0` / `Zlib` deps)
* **Upstream:** https://github.com/RibirX/Ribir

## Overview and Evolutionary Lineage

**Ribir** is a non-intrusive declarative GUI framework for Rust and WebAssembly inspired by Flutter. It uses the `rdl!` procedural macro to separate data structs from UI presentation and renders scenes through `wgpu`.

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | None | Graphical UI toolkit only. |
| TUI | None | Not supported. |
| Desktop GUI | Primary | macOS, Linux, and Windows via `winit` and `wgpu`. |
| IDE | Partial | Generic widgets exist; lacks ADE diff, PTY, and safety capsules. |
| Web | Supported | `wasm32` target via `wgpu`; heavier than thin zero-`wgpu` Canvas2D. |
| Mobile / Tablet | Planned | Cross-platform goal; desktop remains primary. |
| TV | None | Lacks `10-foot` overscan and SCC focus engine. |
| SBC / MCU | None | `wgpu` runtime misses `<= 32 MiB` SBC floor (`Target`). |

## How Prangri Surpasses or Uses This

### 1. What Makes Ribir Effective Today
Ribir cleanly decouples application state objects from view composition through its non-intrusive reactive model. Developers compose styled trees without subclassing widget hierarchies.

### 2. How Prangri Outperforms or Uses It
Prangri studies Ribir's separation of state and presentation as a clean-room reference for `pn-widgets::primitives`. Prangri keeps its ten core workspace crates zero-dependency (`Apache-2.0`), avoids heavy proc-macro compile loops, and targets `<= 32 MiB` SBC `VmRSS` (`Target`), `<= 2.0 MiB` gzip Web (`Target`), `0 Hz` idle dormancy (`Target`), and sealed `SafetyModal` Band 2 protection.

### 3. Structural Weaknesses Prangri Refuses to Inherit
Heavy procedural-macro compile overhead, monolithic `wgpu` dependency coupling, Web payloads driven by `wgpu`/`naga`, and missing hostile-input quarantine or deterministic pixel-diff gates.

## SWOT Analysis

* **Strengths:** Clean `MIT` license, Flutter-like declarative ergonomics, non-intrusive state composition, desktop and WASM reach.
* **Weaknesses:** Slow proc-macro compilation, large `wgpu` dependency graph, no SBC floor, smaller community adoption.
* **Opportunities:** Confirms clean separation between headless state primitives and surface rendering before Shulni `.sn` authoring.
* **Threats:** Future macro improvements could narrow compile overhead for general desktop apps.

## STRIDE Threat Model

* **Supply chain:** Transitive `wgpu`, text shaping, and proc-macro crates pull `Unicode-3.0` and `Zlib`, failing strict core `deny.toml` allowlists.
* **DoS / Build exhaustion:** Deep proc-macro expansion slows incremental CI cycles and increases contributor memory usage.

## Competitive Positioning and TCO

Zero runtime license fee under `MIT`. Higher compile-time CI cost and multi-surface TCO when targeting `512 MiB` SBCs or thin `<= 2.0 MiB` Web payloads (`Target`).

## Jobs-to-be-Done, Personas, and Switching Costs

Targets Flutter-minded Rust developers who want declarative reactive UIs. Prangri isolates domain models behind `StranglerSeam`, keeping host swaps low-cost.

## Failure-Mode and Effects Analysis (FMEA)

* **Macro error opacity:** Procedural-macro diagnostics slow widget debugging. Prangri uses plain Rust structs and integer handle IDs with zero proc-macros in core crates.
* **GPU-only Web bloat:** Shipping `wgpu` to browsers inflates bundles. Prangri's `pn-web` pairs zero-`wgpu` `WGSL` with `Canvas2dBackend` failover.

## Go-to-Market (GTM) Strategy

* **Rival wedge:** Ribir attracts developers seeking familiar Flutter-style macros in Rust.
* **Prangri counter-wedge:** Emphasize fast zero-dependency builds, verified `22` live gates, `<= 32 MiB` SBC support (`Target`), and sealed `44`-state `CVD` Safety Capsules.
* **Adoption hook:** Share clean-room `pn-widgets` state primitives and auditable `pn-site` proof captures.
