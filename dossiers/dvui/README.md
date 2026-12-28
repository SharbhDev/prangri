# DVUI (Zig) — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** C — Misery-Floor & Multi-Surface Toolkits
* **Canonical Verdict:** `Supersede`
* **License:** `MIT` (Zig)
* **Upstream:** https://github.com/david-vanderson/dvui

## Overview and Evolutionary Lineage

**DVUI** is a lightweight Zig GUI toolkit that blends an immediate-mode application API with retained-style layout, animation, and widget state caching. It targets small binary size and straightforward integration across SDL, Raylib, software rasterizer, and Web/WASM backends.

Its design proves that a systems language can deliver practical cross-platform controls without heavy runtime frameworks or C++ object hierarchies.

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | None | Graphical UI toolkit only. |
| TUI | None | Pixel and vector backends only. |
| Desktop GUI | Active | Runs over SDL, Raylib, and native window hosts. |
| IDE | Limited | Suitable for tools; lacks full ADE workbench contracts. |
| Web | Active | Compiles to `wasm32` via Web/Emscripten backends. |
| Mobile / Tablet | Limited | Possible through SDL ports without native sheet contracts. |
| TV | None | Lacks `10-foot` overscan and Tarjan SCC focus grid. |
| SBC / MCU | Partial | Small binary footprint; lacks `RGB565`/`C8` KMS/DRM policy. |

## How Prangri Surpasses or Uses This

### 1. What Makes DVUI Effective Today

DVUI keeps widget authoring concise while preserving smooth resize, scrolling, and focus state between frames. Its backend abstraction lets teams swap SDL, Raylib, software, or Web backends with minimal application changes.

### 2. How Prangri Outperforms or Uses It

Prangri keeps low-overhead software rendering and small binary discipline while adding formal multi-surface guarantees. Prangri ships `0 Hz` dormant idle (`PN-AF-007`, `Target`), sealed `44`-state `CVD` Safety Capsules (`INV-GUI-08`), `INV-GUI-02` clipboard quarantine, `K-INV-12` secret scrubbing, and `10-foot` TV Tarjan SCC focus routing (`VER-SURF-50`). Core logic converges to Shulni (`.sn`) across versioned flat-slab C11 ABI seams.

### 3. Structural Weaknesses Prangri Refuses to Inherit

Prangri rejects continuous immediate-mode frame polling where static screens burn CPU or GPU cycles. Prangri also rejects Zig ecosystem lock-in, missing accessibility (`AccessKit`) stream throttling, and unsealed overlay rendering without `Band 2` separation.

## SWOT Analysis

* **Strengths:** `MIT` license, small Zig binaries, clean immediate/retained hybrid API, multiple lightweight backends including software and WASM.
* **Weaknesses:** Zig language ecosystem churn, no formal `0 Hz` dormancy gate, no `Band 2` Safety Capsules, no `10-foot` TV focus solver.
* **Opportunities:** Validates low-ceremony state caching and lean software fallback paths for Misery-Floor tools.
* **Threats:** Rapid Zig adoption for small utilities could attract developers who need simple embedded tools without security capsules.

## STRIDE Threat Model

* **Tampering / Input Injection:** Immediate-mode apps that forward untrusted clipboard or text payloads directly risk injection bugs without `INV-GUI-02` quarantine and control-escape stripping.
* **Information Disclosure:** Debug or telemetry overlays lack a built-in `K-INV-12` pre-write secret scrub gate.
* **Spoofing:** Generic modal dialogs can be covered or visually imitated without `INV-GUI-08` unoccludable `Band 2` enforcement.

## Competitive Positioning and TCO

Zero license fee under `MIT`. Low integration cost for Zig developers building compact desktop utilities and embedded diagnostics. Total ownership cost rises sharply for teams needing `AccessKit`, CJK IME verification (`VER-SURF-36`), `10-foot` TV navigation, or formal `CVD` contrast proofs (`G13`).

## Jobs-to-be-Done, Personas, and Switching Costs

Targets Zig engineers building lightweight desktop tools, game editors, and compact cross-platform utilities. Switching away requires porting UI call sites and replacing SDL/Raylib host glue.

## Failure-Mode and Effects Analysis (FMEA)

* **Idle battery and thermal drain:** Immediate-mode frame loops fail `0 Hz` dormancy (`Target`). Mitigated in Prangri by event-driven invalidation and `FramePacer` dormancy.
* **Incomplete accessibility coverage:** Custom-drawn controls often miss assistive-technology trees. Mitigated in Prangri by throttled `AccessKit` (`VER-SURF-06`) and ARIA shadow mirrors.
* **Unverified post-quantization contrast:** Software `RGB565` outputs can collapse subtle borders. Mitigated in Prangri by `G13` OKLab contrast checks across all `44` states.

## Go-to-Market (GTM) Strategy

* **Rival wedge:** DVUI offers Zig developers a compact, single-language hybrid GUI with fast setup.
* **Prangri counter-wedge:** Win teams requiring `Apache-2.0` licensing, `0 Hz` dormant idle (`Target`), `INV-GUI-02`/`08` security boundaries, and deterministic `pn-diff` CI gates.
* **Adoption hook:** Publish reproducible software compositor benchmarks, `<= 32 MiB` SBC `VmRSS` caps (`Target`), and clean C11 flat-slab ABI headers.
