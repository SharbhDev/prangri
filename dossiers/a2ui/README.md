# A2UI — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** D — Agentic and Generative UI Protocols / SDUI Runtimes
* **Canonical Verdict:** `Interop`
* **License:** `Apache-2.0`
* **Upstream:** https://github.com/a2ui-project/a2ui

## Overview and Evolutionary Lineage

Google initiated **A2UI** (Agent-to-User Interface) as an open-source protocol that lets AI agents stream declarative user interfaces instead of raw HTML or executable code. The protocol runs under `a2ui-project/a2ui` using the `Apache-2.0` license.

Agents transmit JSONL or Server-Sent Event messages (`createSurface`, `updateComponents`, `updateDataModel`, `deleteSurface`, and bidirectional RPC calls) bound to a client-approved component catalog. The protocol separates UI layout structure from reactive data values. Native renderers exist for React, Angular, Lit, Flutter, SwiftUI, and Jetpack Compose.

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | None | Wire protocol only; requires a host renderer. |
| TUI | None | No built-in terminal renderer. |
| Desktop GUI | External | Requires Flutter, SwiftUI, or Jetpack Compose hosts. |
| IDE | Interop | `Sharbh` (`srx`) can translate approved cards above `StranglerSeam`. |
| Web | Primary | Targets React, Angular, and Lit client renderers. |
| Mobile / Tablet | Strong | Supported via SwiftUI, Jetpack Compose, and Flutter renderers. |
| TV | None | Lacks `10-foot` overscan and SCC focus engine. |
| SBC / MCU | None | Streaming JSONL parsers miss `<= 32 MiB` SBC floor (`Target`). |

## How Prangri Surpasses or Uses This

### 1. What Makes A2UI Effective Today
A2UI blocks arbitrary script execution by restricting agents to a client-owned catalog. Its structure-and-data split enables progressive streaming across web and mobile hosts with one payload schema.

### 2. How Prangri Outperforms or Uses It
Prangri treats A2UI strictly as an out-of-process `Interop` wire format parsed by `Sharbh` (`srx`) above `StranglerSeam`. The `pn-*` runtime crates stay parser-free and zero-dependency (`Apache-2.0`), evolving into Shulni (`.sn`). Prangri adds guarantees A2UI omits: `<= 32 MiB` SBC `VmRSS` (`Target`), `<= 2.0 MiB` gzip Web (`Target`), `0 Hz` idle dormancy (`Target`), and sealed `44`-state `CVD` Safety Capsules.

### 3. Structural Weaknesses Prangri Refuses to Inherit
Unbounded JSONL decoding inside the renderer, partial-stream catalog drift, external JS or mobile framework coupling, and missing `INV-GUI-02`, `INV-GUI-08`, and `K-INV-12` boundary rules.

## SWOT Analysis

* **Strengths:** `Apache-2.0` license, declarative catalog security, structure-and-data split, multi-renderer web and mobile adoption.
* **Weaknesses:** Requires JSONL streaming parser in clients, lacks SBC and TV surfaces, inherits security limits of each host renderer.
* **Opportunities:** Gives `Sharbh` an industry-standard external agent wire target translated cleanly into bounded `pn` widgets.
* **Threats:** Protocol churn across v1.x revisions and uneven catalog support across third-party renderers.

## STRIDE Threat Model

* **Tampering / DoS:** Unbounded JSONL streams or deep component graphs can exhaust memory on `512 MiB` SBCs (`<= 32 MiB` `Target`). Mitigate by parsing and capping strictly in `srx`.
* **Spoofing:** Agent-supplied text or badges cannot override sealed Safety Capsules. Enforce `INV-GUI-02` clipboard quarantine, `INV-GUI-08` modal occlusion, and `K-INV-12` scrubbing at the seam.

## Competitive Positioning and TCO

Zero license fee under `Apache-2.0`. Multi-renderer teams pay higher integration TCO because each target (React, SwiftUI, Compose, Flutter) maintains a separate catalog renderer and security posture.

## Jobs-to-be-Done, Personas, and Switching Costs

Targets AI platform teams streaming structured agent forms and cards across existing web and mobile apps. Keeping A2UI translation inside `srx` keeps Prangri switching costs low when swapping protocols.

## Failure-Mode and Effects Analysis (FMEA)

* **Partial-stream invariant break:** Interrupted `updateComponents` frames can leave broken references or dead controls. Mitigate by buffering and validating full catalog graphs inside `srx` before calling `pn`.
* **Parser allocation churn:** Streaming text allocation breaks deterministic frame budgets on `512 MiB` boards. Mitigate by keeping `pn-core` parser-free behind flat-slab ABI boundaries.

## Go-to-Market (GTM) Strategy

* **Rival wedge:** Google-backed multi-platform agent UI protocol lowers adoption friction for web and mobile AI apps.
* **Prangri counter-wedge:** Accept validated A2UI cards out-of-process in `srx` while rendering through one deterministic `.sn` toolkit across SBC, Web, TV, and desktop.
* **Adoption hook:** Publish deterministic `pn-diff` and `srx-gui` gate proofs showing sealed Safety Capsules unaffected by untrusted streamed payloads.
