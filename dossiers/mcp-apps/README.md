# MCP Apps — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** D — Agentic and Generative UI Protocols / SDUI Runtimes
* **Canonical Verdict:** `Interop`
* **License:** `Apache-2.0` (new code/specs), `MIT` (legacy pre-relicensing), `CC-BY-4.0` (docs)
* **Upstream:** https://github.com/modelcontextprotocol/ext-apps

## Overview and Evolutionary Lineage

**MCP Apps** (`modelcontextprotocol/ext-apps`) is the official Model Context Protocol extension (`io.modelcontextprotocol/ui`) for delivering interactive tool UIs inside AI hosts. Servers declare HTML, JavaScript, and CSS bundles under `ui://` (`text/html;profile=mcp-app`) linked from tool metadata (`_meta.ui.resourceUri`).

Compatible hosts fetch the bundle and mount it inside a **sandboxed iframe** protected by Content Security Policies (CSP). Bidirectional communication uses JSON-RPC over `postMessage`. Unsupported hosts degrade to text or structured tool output.

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | Fallback | Degrades to plain text or structured JSON output. |
| TUI | Fallback | Degrades to text output inside terminal hosts. |
| Desktop GUI | Host-only | Requires embedded WebView or browser-based host shell. |
| IDE | Interop | Supported in WebView IDEs; `srx` keeps it out-of-process. |
| Web | Primary | Sandboxed iframe with CSP and `postMessage` JSON-RPC bridge. |
| Mobile / Tablet | Limited | Depends on mobile host WebView sandboxing support. |
| TV | None | Lacks `10-foot` overscan and SCC focus engine. |
| SBC / MCU | None | Embedded WebView plus JS bundles miss `<= 32 MiB` SBC floor (`Target`). |

## How Prangri Surpasses or Uses This

### 1. What Makes MCP Apps Effective Today
It connects existing MCP tool ecosystems directly to rich third-party widgets with graceful text fallback. Iframe sandboxing and CSP reduce direct parent-page cookie and DOM exposure.

### 2. How Prangri Outperforms or Uses It
Prangri marks MCP Apps strictly as out-of-process `Interop` managed by `Sharbh` (`srx`), never hosted inside `pn-web`. `pn-web` enforces `X-Frame-Options: DENY`, `<= 2.0 MiB` gzip Web (`Target`, `PN-AF-002`), and zero-JS core (`PN-AF-009`). On Prangri surfaces, MCP tools degrade cleanly to structured text or native `.sn` widgets with `INV-GUI-08` occlusion and sealed Safety Capsules.

### 3. Structural Weaknesses Prangri Refuses to Inherit
Third-party HTML/JS/CSS iframe hosting inside `pn-web`, `postMessage` JSON-RPC parsing in `pn-core`, WebView memory overhead on `512 MiB` SBCs, and visual inconsistency across untrusted server bundles.

## SWOT Analysis

* **Strengths:** Official MCP ecosystem alignment, graceful text fallback, CSP-scoped iframe isolation, bidirectional JSON-RPC.
* **Weaknesses:** Requires full browser or WebView engine, breaks zero-JS core (`PN-AF-009`), adds bundle weight and uneven styling.
* **Opportunities:** Gives `Sharbh` an interoperability bridge while letting Prangri render safe native fallback widgets everywhere.
* **Threats:** Mixed `Apache-2.0` / legacy `MIT` license tracking and `postMessage` origin-check bugs in third-party hosts.

## STRIDE Threat Model

* **Spoofing / Clickjacking:** Framed third-party HTML can mimic host approval dialogs. Prangri blocks framing (`X-Frame-Options: DENY`) and enforces `INV-GUI-08` modal occlusion above all external views.
* **Information Disclosure:** Misconfigured CSP or overly permissive `postMessage` wildcards leak host tokens or session data. Keep all MCP App transport out-of-process inside `srx`.

## Competitive Positioning and TCO

Open specification under `Apache-2.0` / legacy `MIT` (`CC-BY-4.0` docs). Hosting arbitrary WebView bundles carries high RAM, CSP auditing, and multi-surface TCO compared to bounded native Prangri widgets.

## Jobs-to-be-Done, Personas, and Switching Costs

Targets MCP server authors shipping interactive charts, forms, or dashboards inside chat clients. Supporting text fallback lets teams adopt Prangri hosts without rewriting every existing MCP server.

## Failure-Mode and Effects Analysis (FMEA)

* **Origin bypass on `postMessage`:** Loose target-origin checks allow hostile iframes to forge RPC calls. Mitigate by isolating MCP Apps in `srx` and rejecting iframes in `pn-web`.
* **WebView bloat on SBC:** Embedded browser processes exhaust `512 MiB` RAM budgets. Degrade to text or native `pn-widgets` on constrained devices.

## Go-to-Market (GTM) Strategy

* **Rival wedge:** Instant reuse of rich HTML/JS widgets published by any MCP server inside supporting AI clients.
* **Prangri counter-wedge:** Preserve `X-Frame-Options: DENY`, zero-JS core (`PN-AF-009`), and `<= 32 MiB` SBC parity (`Target`) by keeping MCP Apps strictly out-of-process in `srx`.
* **Adoption hook:** Showcase `VER-SURF-67-web-csp-isolation` gate proofs demonstrating strict Document/Worker CSP splits and zero framing exposure.
