# Freya — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** B — Flagship IDE / Editor / Desktop-Driven Rust Toolkits
* **Canonical Verdict:** `Supersede`
* **License:** `MIT` (check transitive C++ Skia `skia-safe` and `zbus` deps)
* **Upstream:** https://github.com/freya-rs/freya

## Overview and Evolutionary Lineage

**Freya** is a cross-platform native GUI library for Rust built on Dioxus-style component hooks and rendered through Google's C++ Skia engine (`skia-safe`). It integrates `AccessKit` for native screen-reader support across desktop platforms.

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | None | Graphical UI toolkit only. |
| TUI | None | Not supported. |
| Desktop GUI | Primary | macOS, Linux, and Windows via `winit` and `skia-safe`. |
| IDE | Partial | Component hooks simplify panels; lacks sealed ADE safety capsules. |
| Web | None / Limited | C++ Skia desktop target; omits thin zero-`wgpu` Web mode. |
| Mobile / Tablet | Experimental | Desktop remains the primary supported target. |
| TV | None | Lacks `10-foot` overscan and SCC focus engine. |
| SBC / MCU | None | C++ Skia binary and RAM footprint miss `<= 32 MiB` SBC floor (`Target`). |

## How Prangri Surpasses or Uses This

### 1. What Makes Freya Effective Today
Freya combines approachable React-style component hooks with mature Skia vector rendering and structured `AccessKit` accessibility integration. Developers with web backgrounds become productive quickly on desktop targets.

### 2. How Prangri Outperforms or Uses It
Prangri studies Freya's hook-to-`AccessKit` tree emission as a clean-room reference for `pn-core::a11y` `AriaMirrorNode` (`16` roles). Prangri refuses C++ Skia linkage, keeps ten core crates zero-dependency (`Apache-2.0`), and evolves pure logic into Shulni (`.sn`) targeting `<= 32 MiB` SBC `VmRSS` (`Target`), `<= 2.0 MiB` gzip Web (`Target`), and `0 Hz` idle dormancy (`Target`).

### 3. Structural Weaknesses Prangri Refuses to Inherit
Prebuilt or compiled C++ Skia (`skia-safe`) supply-chain and binary weight, memory-safety risk inside C++ graphics parsers, absent SBC/Web parity, and missing Band 2 `SafetyModal` sealing.

## SWOT Analysis

* **Strengths:** Clean `MIT` license, familiar component hook ergonomics, mature Skia rendering quality, built-in `AccessKit` support.
* **Weaknesses:** Heavy C++ Skia build and binary footprint, no thin Web or SBC path, smaller maintainer base than major toolkits.
* **Opportunities:** Validates pairing declarative widget state with structured `AccessKit` tree updates from day one.
* **Threats:** Prebuilt Skia binaries reduce initial friction for teams that ignore embedded and Web budgets.

## STRIDE Threat Model

* **Supply chain:** Prebuilt C++ Skia downloads introduce opaque binary provenance risks; hostile font or SVG inputs hit C++ parser code.
* **Linux IPC / `deny.toml`:** `accesskit_unix` pulls `zbus`, which Prangri's strict core `deny.toml` currently blocks under `ADR-0007`.

## Competitive Positioning and TCO

Zero runtime license fee under `MIT`. Higher binary-size, cross-compilation, and C++ CVE maintenance TCO than pure-Rust or Shulni toolkits.

## Jobs-to-be-Done, Personas, and Switching Costs

Targets web-background Rust developers building desktop apps with Skia fidelity. Prangri keeps domain state above `StranglerSeam` to reduce switching costs across surfaces.

## Failure-Mode and Effects Analysis (FMEA)

* **Cross-compile breakage:** C++ Skia toolchains break ARM SBC and minimal CI images. Prangri keeps all core crates zero-dependency pure Rust with deterministic `pn-sbc` software blitting.
* **Untrusted input crashes:** Malformed font or clipboard bytes risk memory corruption in C++ renderers. Prangri enforces `INV-GUI-02` sanitization in `#![forbid(unsafe_code)]` Rust.

## Go-to-Market (GTM) Strategy

* **Rival wedge:** Freya targets Dioxus developers seeking native Skia desktop output without webviews.
* **Prangri counter-wedge:** Offer zero-C++ permissive builds covering `512 MiB` SBCs (`Target`), `<= 2.0 MiB` Web (`Target`), and `120 Hz` desktops (`Target`) with verified gates.
* **Adoption hook:** Publish deterministic `pn-site` proofs and zero-unsafe core oracle crates with reproducible SPDX `2.3` SBOMs.
