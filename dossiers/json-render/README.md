# json-render — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** D — Agentic and Generative UI Protocols / SDUI Runtimes
* **Canonical Verdict:** `Interop`
* **License:** `Apache-2.0`
* **Upstream:** https://github.com/vercel-labs/json-render

## Overview and Evolutionary Lineage

Vercel Labs built **json-render** as an open-source generative UI framework under `vercel-labs/json-render` (`Apache-2.0`). It constrains LLM outputs to a developer-owned catalog of type-safe components and actions instead of raw HTML or JSX.

Its `SpecStream` layer streams line-by-line **RFC 6902 JSON Patch** operations (`add`, `remove`, `replace`, and related ops) for incremental rendering and multi-turn refinements. A `diffToPatches()` helper generates patch arrays from object diffs, primarily targeting React and TypeScript web stacks.

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | None | Web-focused library and patch stream format. |
| TUI | None | Not supported. |
| Desktop GUI | None | No native desktop rendering backend. |
| IDE | Interop | `Sharbh` (`srx`) can translate bounded patch outputs above `StranglerSeam`. |
| Web | Primary | Targets React and TypeScript applications. |
| Mobile / Tablet | Limited | Depends on web wrappers or custom host adapters. |
| TV | None | Lacks `10-foot` overscan and SCC focus engine. |
| SBC / MCU | None | JS runtime and RFC 6902 patching miss `<= 32 MiB` SBC floor (`Target`). |

## How Prangri Surpasses or Uses This

### 1. What Makes json-render Effective Today
It couples strict component catalogs with standard RFC 6902 JSON Patch streaming. Web teams render incremental agent edits cleanly without shipping raw LLM-generated React code.

### 2. How Prangri Outperforms or Uses It
Prangri treats `json-render` strictly as an optional out-of-process `Interop` format parsed and validated in `Sharbh` (`srx`) above `StranglerSeam`. The `pn-*` runtime crates remain parser-free, zero-dependency, and `#![forbid(unsafe_code)]`. Prangri covers six surfaces from one `.sn` core with `<= 2.0 MiB` gzip Web (`Target`), `<= 32 MiB` SBC `VmRSS` (`Target`), and `0 Hz` idle dormancy (`Target`).

### 3. Structural Weaknesses Prangri Refuses to Inherit
RFC 6902 patch parsing inside `pn-core`, `copy`/`move` amplification exposure, React/JavaScript runtime dependency violating zero-JS core (`PN-AF-009`), and single-surface web lock-in.

## SWOT Analysis

* **Strengths:** `Apache-2.0` license, standard RFC 6902 patch semantics, strict catalog validation, smooth incremental web UX.
* **Weaknesses:** Tied to React and TypeScript web runtimes, lacks SBC, desktop, and TV targets, lacks sealed safety surfaces.
* **Opportunities:** Gives `srx` a clean patch-streaming adapter for external Vercel-ecosystem agents without bloating `pn`.
* **Threats:** Spec evolution in `SpecStream` and adversarial patch streams can break naive catalog clients.

## STRIDE Threat Model

* **Denial of Service:** RFC 6902 `copy` and `move` operations can amplify small payloads into massive memory trees. Mitigate by rejecting or bounding them strictly inside `srx`.
* **Tampering:** Mid-stream patches can mutate sibling state or leave invalid component links. Validate complete state snapshots above `StranglerSeam` before emitting `UiIntent`.

## Competitive Positioning and TCO

Zero license fee under `Apache-2.0`. High cross-surface TCO for teams expanding beyond React web apps because desktop, TV, and `512 MiB` SBC targets require separate runtimes.

## Jobs-to-be-Done, Personas, and Switching Costs

Targets web product teams embedding incremental LLM-generated UIs inside Next.js or React apps. Isolating `json-render` translation inside `srx` keeps Prangri switching costs low.

## Failure-Mode and Effects Analysis (FMEA)

* **RFC 6902 memory bomb:** Repeated `copy` ops double tree size on each step. Reject `copy`/`move` ops and enforce node caps inside `srx`.
* **Mid-stream broken catalog:** Partial patches can drop required props or trap keyboard focus. Apply transactions atomically before updating Prangri state.

## Go-to-Market (GTM) Strategy

* **Rival wedge:** Fast developer onboarding for React teams using Vercel AI workflows and RFC 6902 streaming.
* **Prangri counter-wedge:** Translate validated `json-render` catalogs inside `srx` while delivering zero-JS primary pages (`PN-AF-009`), `<= 2.0 MiB` Web (`Target`), and native SBC/TV parity.
* **Adoption hook:** Demonstrate bounded patch rejection tests alongside `22/22` live `srx-gui` security and contrast gates.
