# W3C WebMCP — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** D — Agentic and Generative UI Protocols / SDUI Runtimes
* **Canonical Verdict:** `Interop`
* **License:** `W3C Software and Document License` (W3C Community CLA for spec; `MIT` community polyfills/types)
* **Upstream:** https://github.com/webmachinelearning/webmcp

## Overview and Evolutionary Lineage

**WebMCP** (Web Model Context Protocol) is a draft specification incubated by the W3C Web Machine Learning Community Group under `webmachinelearning/webmcp`. It lets web pages register client-side actions as structured tools for browser agents instead of relying on fragile DOM scraping.

Pages expose tools through JavaScript (`navigator.modelContext.registerTool()`) or declarative HTML `<form>` elements inside the user's active browser session. The W3C repository uses the **W3C Software and Document License** with a W3C Community CLA for contributions, while separate community polyfills commonly ship under `MIT`.

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | None | Browser-native API proposal only. |
| TUI | None | Not supported. |
| Desktop GUI | None | Requires a supporting web browser engine. |
| IDE | Interop | `Sharbh` (`srx`) browser bridges can consume external tool schemas. |
| Web | Primary | Draft `navigator.modelContext` and declarative `<form>` hooks. |
| Mobile / Tablet | Planned | Depends on future mobile browser implementation. |
| TV | None | Lacks `10-foot` overscan and SCC focus engine. |
| SBC / MCU | None | Browser-session model misses `<= 32 MiB` SBC floor (`Target`). |

## How Prangri Surpasses or Uses This

### 1. What Makes W3C WebMCP Effective Today
It replaces brittle CSS-selector scraping with explicit, typed tool schemas directly on live web pages. Agents execute authorized client-side forms inside existing user sessions with fewer tokens and fewer broken clicks.

### 2. How Prangri Outperforms or Uses It
Prangri treats WebMCP strictly as out-of-process `Interop` handled by `Sharbh` (`srx`) browser bridges. `pn-web` never ships `navigator.modelContext` JS shims or polyfills (`PN-AF-009`). Native Prangri apps expose deterministic `UiIntent` actions and offline `dump-state`/`replay` snapshots across desktop, Web, TV, and `512 MiB` SBCs (`<= 32 MiB` `Target`).

### 3. Structural Weaknesses Prangri Refuses to Inherit
Ambient browser-session privilege confusion, required JavaScript registration shims (`PN-AF-009`), W3C Community CLA governance mismatch with Prangri's zero-CLA DCO posture, and draft-standard churn.

## SWOT Analysis

* **Strengths:** Standards-track W3C Community Group incubation, eliminates brittle DOM scraping, uses declarative HTML `<form>` patterns.
* **Weaknesses:** Early draft status, browser-only scope, ambient session-cookie risk, requires JS APIs absent from zero-JS targets.
* **Opportunities:** Reinforces explicit typed action contracts while keeping Prangri's zero-JS `pn-web` primary pages isolated.
* **Threats:** Prompt injection against live authenticated browser tabs can trigger privileged actions through registered tools.

## STRIDE Threat Model

* **Elevation of Privilege (Confused Deputy):** Untrusted page content can steer an agent into calling registered tools with the user's ambient session cookies. Isolate agent confirmation behind sealed `SafetyModal` prompts.
* **Repudiation / Tampering:** Direct tool calls inside browser scripts lack deterministic offline replay unless explicitly logged and scrubbed (`K-INV-12`).

## Competitive Positioning and TCO

Zero runtime license fee under W3C Software and Document terms. Adopting draft polyfills raises security review and maintenance TCO because browsers have not finalized APIs or consent UX.

## Jobs-to-be-Done, Personas, and Switching Costs

Targets web application authors exposing structured workflows to browser-hosted AI assistants. Keeping WebMCP adapters outside `pn-web` lets teams adopt finalized standards later with minimal refactoring.

## Failure-Mode and Effects Analysis (FMEA)

* **Prompt-injected form submission:** Adversarial page text triggers destructive `registerTool()` callbacks without human review. Require explicit `SafetyModal` confirmation outside page JS.
* **Draft API churn:** Early `navigator.modelContext` signature changes break bundled polyfills. Keep WebMCP out-of-process in `srx` adapters only.

## Go-to-Market (GTM) Strategy

* **Rival wedge:** Native browser-agent interoperability backed by W3C Community Group incubation and declarative HTML forms.
* **Prangri counter-wedge:** Offer deterministic, typed, replayable `UiIntent` surfaces with zero JS shims (`PN-AF-009`), zero ambient cookie exposure, and six-surface coverage.
* **Adoption hook:** Highlight `PN-F-033` offline `dump-state`/`replay` and sealed `SafetyModal` proofs for high-consequence agent actions.
