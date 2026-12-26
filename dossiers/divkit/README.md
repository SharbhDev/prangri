# DivKit — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** D — Agentic and Generative UI Protocols / SDUI Runtimes
* **Canonical Verdict:** `Supersede`
* **License:** `Apache-2.0`
* **Upstream:** https://github.com/divkit/divkit

## Overview and Evolutionary Lineage

Yandex built **DivKit** (`divkit/divkit`) as an open-source Server-Driven UI (SDUI) framework licensed under `Apache-2.0`. Backend services send JSON layout payloads that native renderers display on Android, iOS, and Web without app-store releases.

DivKit supports reusable template inheritance, visual states, animations, patches, **client-side timers**, and an **embedded expression engine** for reactive variables and triggers. Companion schema DSLs ship in Kotlin, Python, and TypeScript.

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | None | Server-driven UI payload and client SDK stack. |
| TUI | None | Not supported. |
| Desktop GUI | None | No native Linux, macOS, or Windows desktop toolkit. |
| IDE | None | Lacks code editor, virtual viewport, and docking primitives. |
| Web | Strong | Native web renderer with template and expression runtime. |
| Mobile / Tablet | Primary | Mature Android and iOS native SDKs. |
| TV | Limited | Requires custom focus navigation and overscan handling. |
| SBC / MCU | None | Multi-SDK runtime and JSON engine miss `<= 32 MiB` SBC floor (`Target`). |

## How Prangri Surpasses or Uses This

### 1. What Makes DivKit Effective Today
DivKit delivers mature, production-tested SDUI across Android, iOS, and Web under `Apache-2.0`. Template inheritance and typed backend DSLs cut repeated JSON payload bytes for mobile teams.

### 2. How Prangri Outperforms or Uses It
Prangri supersedes DivKit for multi-surface systems UI by compiling layouts once from Shulni (`.sn`) into deterministic integer flex math and `SignalGraph` state. Prangri reaches SBC (`<= 32 MiB` `Target`), Web (`<= 2.0 MiB` gzip `Target`), desktop (`120 Hz` `Target`), and TV (`10-foot` SCC focus) from one codebase with `0 Hz` idle dormancy (`Target`).

### 3. Structural Weaknesses Prangri Refuses to Inherit
Runtime expression interpreters violate zero-JS core (`PN-AF-009`) and determinism (`P-05`). Unscheduled client-side timers violate `0 Hz` idle dormancy (`PN-AF-007`). Template inheritance risks amplification inside JSON decoders.

## SWOT Analysis

* **Strengths:** `Apache-2.0` license, mature mobile SDUI SDKs, compact template reuse, typed Kotlin, Python, and TypeScript DSLs.
* **Weaknesses:** Embedded expression engine, client-side timers, no desktop, IDE, or SBC targets, separate native SDK codebases.
* **Opportunities:** Validates compact typed UI definitions while motivating Prangri's ahead-of-time compiled `.sn` alternative.
* **Threats:** Divergence in expression evaluation or layout rounding across Android, iOS, and Web implementations.

## STRIDE Threat Model

* **Denial of Service:** Deep template inheritance or recursive expressions can stall client threads and spike memory. Prangri rejects runtime expression engines and bounds tree depth at compile time.
* **Tampering:** Unchecked backend patches can inject misleading controls or hide warnings. Prangri seals Safety Capsules and enforces `INV-GUI-08` occlusion regardless of state updates.

## Competitive Positioning and TCO

Zero license fee under `Apache-2.0`. Maintaining three separate native SDKs (Android, iOS, Web) plus backend DSL schemas increases cross-surface TCO compared to one compiled `.sn` core with thin OS leaves.

## Jobs-to-be-Done, Personas, and Switching Costs

Targets consumer mobile teams pushing rapid layout experiments without store delays. Teams wanting deterministic desktop, IDE, TV, and `512 MiB` SBC parity face lower long-term cost moving to Prangri.

## Failure-Mode and Effects Analysis (FMEA)

* **Cross-platform drift:** Subtle expression or rounding differences break visual parity between Android, iOS, and Web. Prangri verifies one `.sn` core with bit-exact `pn-diff` checks.
* **Runaway timers:** Active SDUI timers keep devices awake and break `0 Hz` idle (`PN-AF-007`). Prangri uses tickless frame pacing that emits `0` ops when clean.

## Go-to-Market (GTM) Strategy

* **Rival wedge:** Rapid backend-driven mobile UI updates with zero app-store review cycle under `Apache-2.0`.
* **Prangri counter-wedge:** Replace three divergent SDKs, expression interpreters, and idle-breaking timers with one compiled `.sn` core verified by `22/22` gates.
* **Adoption hook:** Publish `0 Hz` idle (`W1-dormant-0hz`) and cross-surface `pn-diff` proofs comparing ahead-of-time compilation against runtime SDUI.
