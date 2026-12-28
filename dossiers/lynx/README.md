# Lynx (ByteDance) — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** A — Language / DSL + GUI Co-Evolution
* **Canonical Verdict:** `Supersede`
* **License:** `Apache-2.0` (Rust core components + PrimJS/QuickJS embedded JS engine)
* **Upstream:** https://github.com/lynx-family/lynx

## Overview and Evolutionary Lineage

**Lynx** (open-sourced by ByteDance) is a cross-platform UI runtime that renders native platform views from web-style declarations. It pairs Rust core components with a dual-thread architecture: a main UI thread handles layout and painting while a background JavaScript thread runs application logic.

Developers author interfaces with ReactLynx and CSS-like styling compiled ahead of time for the dual-thread engine. Lynx embeds a JavaScript runtime (`PrimJS`, derived from `QuickJS`) to execute script bundles inside mobile and web hosts.

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | Tooling only | Build and bundler CLI tools (`rspeedy`). |
| TUI | None | Native view and canvas rendering only. |
| Desktop GUI | Limited | Experimental or wrapper-based desktop targets. |
| IDE | None | Not designed as a `120 Hz` ADE workbench. |
| Web | Primary | Web target renders via custom elements and Shadow DOM. |
| Mobile / Tablet | Primary | Production iOS and Android native view hosts. |
| TV | None | Lacks `10-foot` overscan and Tarjan SCC focus grid. |
| SBC / MCU | None | Embedded JS engine misses `<= 32 MiB` SBC floor (`Target`). |

## How Prangri Surpasses or Uses This

### 1. What Makes Lynx Effective Today

Lynx proves that isolating background logic from the main UI thread keeps first-frame rendering responsive under script load. Its CSS-compatible styling and ReactLynx toolchain lower onboarding friction for existing web teams shipping mobile apps.

### 2. How Prangri Outperforms or Uses It

Prangri adopts the architectural lesson of strict main-thread isolation without embedding a JavaScript runtime. Pure logic evolves from zero-dependency Rust oracle crates into Shulni (`.sn`) behind versioned flat-slab C11 ABI seams. Prangri targets six surfaces from `512 MiB` SBCs (`<= 32 MiB` `VmRSS` `Target`) to `<= 2.0 MiB` gzip Web (`Target`) with `0 Hz` idle dormancy (`PN-AF-007`, `Target`).

### 3. Structural Weaknesses Prangri Refuses to Inherit

Prangri rejects embedding `PrimJS` or `QuickJS` inside `pn-core` because JavaScript VMs violate the zero-JS core rule (`PN-AF-009`). Prangri also rejects large mobile host bridges, runtime style parsing bloat, and missing `44`-state `CVD` Safety Capsules (`INV-GUI-08`).

## SWOT Analysis

* **Strengths:** `Apache-2.0` license, proven dual-thread UI/logic isolation, production mobile scale, familiar CSS and ReactLynx authoring model.
* **Weaknesses:** Embedded JavaScript engine (`PrimJS`/`QuickJS`), no `512 MiB` SBC framebuffer path, no `10-foot` TV focus engine, limited desktop IDE maturity.
* **Opportunities:** Validates thread separation patterns between non-blocking policy evaluation and deterministic frame presentation.
* **Threats:** Large corporate backing can attract cross-platform teams who accept JS VM footprint to reuse web developer skills.

## STRIDE Threat Model

* **Tampering / Code Execution:** Embedded JavaScript execution (`PrimJS`/`QuickJS`) expands the untrusted script attack surface inside client apps. Prangri avoids this class of risk by keeping `pn-core` free of JS interpreters (`PN-AF-009`).
* **Denial of Service:** Unbounded background script allocation or bridge message queues can stall UI updates and blow memory budgets. Prangri caps queues deterministically (`IntentQueue`) and enforces `0 Hz` idle dormancy (`PN-AF-007`, `Target`).
* **Spoofing:** Generic native view styling lacks sealed `Band 2` Safety Capsules (`INV-GUI-08`), allowing styled overlays to imitate privileged prompts.

## Competitive Positioning and TCO

Zero license fee under `Apache-2.0`. Teams with large React staffs lower short-term mobile UI authoring costs. Teams targeting `512 MiB` SBCs, `10-foot` TVs, or strict zero-JS security audits pay high replacement costs because the embedded JS engine is structural.

## Jobs-to-be-Done, Personas, and Switching Costs

Targets consumer mobile engineering organizations porting web-style UI teams to iOS and Android with fast first-frame rendering. Switching away requires replacing ReactLynx components, CSS stylesheets, and native bridge modules.

## Failure-Mode and Effects Analysis (FMEA)

* **JS VM memory bloat on constrained devices:** Mitigated in Prangri by omitting JS engines and compiling pure logic to `.sn` behind flat-slab C11 seams.
* **Main-thread/worker bridge desynchronization:** Mitigated in Prangri by deterministic `FramePacer` scheduling and single-owner non-reentrant `IntentQueue` (`G11`).
* **Missing high-contrast and modal occlusion contracts:** Mitigated in Prangri by `G13` OKLab contrast audits across `44` quantized states and `INV-GUI-08` sealed modals.

## Go-to-Market (GTM) Strategy

* **Rival wedge:** Lynx lets web and React teams ship dual-thread native mobile interfaces under `Apache-2.0`.
* **Prangri counter-wedge:** Win systems, embedded, and ADE teams that require zero-JS cores (`PN-AF-009`), `<= 32 MiB` SBC `VmRSS` (`Target`), and sealed Safety Capsules.
* **Adoption hook:** Publish deterministic `pn-diff` golden proofs, zero-allocation steady-state FFI tests, and `<= 2.0 MiB` gzip Web bundles (`Target`).
