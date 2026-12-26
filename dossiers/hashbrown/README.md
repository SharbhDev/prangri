# Hashbrown — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** D — Agentic and Generative UI Protocols / SDUI Runtimes
* **Canonical Verdict:** `Supersede`
* **License:** `MIT` (bundles `quickjs-emscripten`, Zod, `partial-json-parser-js`)
* **Upstream:** https://github.com/liveloveapp/hashbrown

## Overview and Evolutionary Lineage

LiveLoveApp created **Hashbrown** (`liveloveapp/hashbrown`) as a headless TypeScript framework for AI chat interfaces in React and Angular. The repository ships under the `MIT` license and includes dependencies such as Zod, `partial-json-parser-js`, and **`quickjs-emscripten`**.

Agents stream partial JSON payloads into pre-registered component kits before responses finish. Hashbrown also embeds **QuickJS** compiled to WASM so the browser executes model-generated JavaScript inside a guest runtime sandbox.

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | None | Browser-oriented React and Angular framework. |
| TUI | None | Not supported. |
| Desktop GUI | None | Requires browser or WebView host. |
| IDE | Limited | Web-based chat kits only; no editor primitives. |
| Web | Primary | Headless React and Angular packages plus QuickJS WASM. |
| Mobile / Tablet | Limited | Depends on mobile browser performance for WASM JS execution. |
| TV | None | Lacks `10-foot` overscan and SCC focus engine. |
| SBC / MCU | None | Embedded QuickJS VM misses `<= 32 MiB` SBC floor (`Target`). |

## How Prangri Surpasses or Uses This

### 1. What Makes Hashbrown Effective Today
It offers ergonomic React and Angular hooks, progressive partial-JSON rendering, and a sandboxed runtime for model-generated scripts in browser chat apps.

### 2. How Prangri Outperforms or Uses It
Prangri supersedes Hashbrown with compiled Shulni (`.sn`) widgets and deterministic `StranglerSeam` state transitions. Prangri ships zero-dependency pure-Rust crates (`Apache-2.0`) with `#![forbid(unsafe_code)]`, `0 Hz` idle dormancy (`Target`), `<= 2.0 MiB` gzip Web (`Target`), and `<= 32 MiB` SBC `VmRSS` (`Target`) without embedding any JS interpreter.

### 3. Structural Weaknesses Prangri Refuses to Inherit
Embedded QuickJS execution violates zero-JS core (`PN-AF-009`) and deterministic state rules (`P-05`). C-derived WASM VM execution breaks pure-Rust `#![forbid(unsafe_code)]` boundaries and inflates Web bundles.

## SWOT Analysis

* **Strengths:** `MIT` license, React and Angular integration, progressive JSON streaming, sandboxed browser script runner.
* **Weaknesses:** Bundles `quickjs-emscripten` WASM, tied to browser JS frameworks, lacks SBC, desktop, and TV targets.
* **Opportunities:** Demonstrates user demand for progressive streaming UX that Prangri can satisfy with safe, precompiled `.sn` components.
* **Threats:** Model-generated script execution expands attack surface whenever sandbox bindings expose host capabilities.

## STRIDE Threat Model

* **Elevation of Privilege / Code Execution:** Bugs in guest QuickJS bindings or host bridges risk escaping the sandbox. Prangri eliminates this class by shipping zero runtime JS engines.
* **Denial of Service:** Unbounded loops or allocations in model-written scripts freeze browser tabs and defeat `0 Hz` idle (`PN-AF-007`).

## Competitive Positioning and TCO

Zero license fee under `MIT`. Teams pay ongoing security audit and bundle-size TCO to maintain an embedded QuickJS WASM runtime and defend host-to-guest script bindings across React and Angular upgrades.

## Jobs-to-be-Done, Personas, and Switching Costs

Targets TypeScript teams building interactive AI chat copilots in React or Angular. Replacing runtime script generation with declarative `StranglerSeam` intents lowers long-term audit costs when moving to Prangri.

## Failure-Mode and Effects Analysis (FMEA)

* **Guest script runaway:** Model-generated loops starve the UI thread and drain battery. Prangri enforces bounded integer state steps with zero dynamic interpreters.
* **Partial-JSON flicker:** Incomplete streams can flash invalid intermediate props. Prangri validates complete bounded state updates before emitting `DisplayOp` frames.

## Go-to-Market (GTM) Strategy

* **Rival wedge:** Lets web teams run LLM-authored JavaScript safely inside React and Angular chat UIs via QuickJS.
* **Prangri counter-wedge:** Deliver deterministic, interpreter-free `.sn` UIs with zero JS core (`PN-AF-009`), `<= 2.0 MiB` Web (`Target`), and sealed `44`-state `CVD` Safety Capsules.
* **Adoption hook:** Contrast embedded JS VM bundle size and attack surface against Prangri's `0 B JS` primary site and `22/22` gate proofs.
