# Prangri — Shulni-Evolved Multi-Surface GUI Toolkit Vision

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Vision
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-22
* **References:** [Core Principles](../principles/README.md) | [Architecture](./architecture.md) | [Roadmap](./roadmap.md) | [GTM Strategy](./gtm.md) | [Workflows](./workflows.md) | [Journeys](./journeys.md) | [Toolkit Dossiers](../dossiers/README.md) | [ADR-0003](../adr/0003-shulni-exclusive.md) | [ADR-0004](../adr/0004-shulni-evolution.md)

---

## 1. Overview and Mission

**Prangri (`pn`)** is the Left Wing GUI toolkit of the Sharbh Trinity (`Sharbh` center ADE, `Shulni` Right Wing language, `Prangri` Left Wing GUI toolkit). Its mission is simple: **render secure, calm, accessible developer interfaces on every screen from `512 MiB` ARM SBCs to `120 Hz` desktops, with zero Electron bloat and zero copyleft or embedded royalty traps.**

Prangri ships today as `10` Wave 2 Shulni (`.sn`) modules, `10` Wave 3 multi-module `.sn` packages (`pn_seam`, `pn_core`, `pn_widgets`, `pn_layout`, `pn_render`, `pn_platform`, `pn_diff`, `pn_web`, `pn_sbc`, `pn_shell`), the `120 Hz` `pn-ffi` leaf, and `10` pure-Rust differential verification oracle crates (`#![forbid(unsafe_code)]`, `22` automated verification gates, live `pn-site` proof renders) under `Apache-2.0`. Across gated waves, pure toolkit logic (scene IR, layout, reactive signals, widgets, Safety Capsules, software/SBC blitter) converges into **Shulni (`.sn`)** behind versioned flat-slab C11 ABI seams, while thin OS, GPU, IME, `AccessKit`, and Web DOM/WebGPU leaves remain in Rust or C.

Prangri evolves **non-blocking** to Sharbh Track A (`gpui 0.3.x`). It graduates behind `StranglerSeam` to power Sharbh only after beating `gpui` on `W1`–`W5`, CJK IME, `1x`-DPI legibility, and `AccessKit`.

---

## 2. Namespace Boundary (`pn-*` vs. `srx-*`)

| Prefix | Owner / Scope | Examples | External Reuse |
| :--- | :--- | :--- | :--- |
| **`pn-*`** | Portable Prangri toolkit crates, types, and standalone site generator | `pn-core`, `pn-layout`, `pn-render`, `pn-widgets`, `pn-seam`, `pn-diff`, `pn-web`, `pn-platform`, `pn-sbc`, `pn-shell`, `pn-site` | Safe for standalone Rust or Shulni apps |
| **`srx-*`** | Sharbh host binaries, Sharbh `StranglerSeam` adapters, and Sharbh-coupled ABI headers | `srx-gui`, `srx-sbc`, `srx-kit`, `srxd`, `SRX_ABI_VERSION` | Coupled to Sharbh workspace contracts |
| **`sn` / `.sn`** | Shulni programming language compiler and modules (`Tantrh/shulni`) | `probes/sbc/main.sn`, `wave2/sbc/sbc.sn` | External sibling repository |

---

## 3. Honesty Contract: `Target` vs. `Measured`

Every numeric claim across Prangri documents and `prangri.dev` carries one explicit label:

* **`Target`:** A design budget ceiling enforced by logic tests or pending physical hardware verification (for example, `<= 32 MiB` idle `VmRSS` on a `512 MiB` Pi Zero 2 W, or `<= 2.0 MiB` gzip `srx-web` bundle).
* **`Measured (<hardware>, <command>)`:** A reproducible timing, memory, or binary-size reading captured on named hardware with an exact command.

Today, CI executes pure-CPU logic, pixel-diff, contrast, and UBSan ABI checks. Hardware GPU and physical Pi Zero 2 W timing runs remain `Target` until device runners attach.

---

## 4. Thirty-Three-Toolkit Evolutionary Lineage Summary

Prangri studies 33 contemporary GUI toolkits and agentic UI protocols across four evolutionary lineages ([dossiers/README.md](../dossiers/README.md)):

1. **Lineage A — Language / DSL + GUI Co-Evolution (10):** `Flutter`, `SwiftUI`, `Compose Multiplatform`, `Slint`, `Qt/QML`, `Makepad`, `Ribir`, `WaterUI`, `BloodHeroUI`, `Lynx`. Key lesson: co-designing layout/state semantics with a language removes runtime diff bloat, but commercial embedded royalties (`Slint`), LGPL/GPL friction (`Qt`), proprietary lock-in (`SwiftUI`), or embedded JS VMs (`Lynx`) block clean-room `Apache-2.0` adoption.
2. **Lineage B — IDE / Editor / Desktop-Driven Rust Toolkits (9):** `GPUI`, `GPUI Kit`, `Xilem/Masonry`, `Iced`, `Floem`, `Rune`, `Vizia`, `Freya`, `KAS`. Key lesson: flagship editors prove `120 Hz` Rust GUI speed (`GPUI`), reactive signals (`Floem`), and Sparse Strips CPU/GPU decomposition (`Xilem/Masonry`), yet none targets `512 MiB` SBCs alongside `<= 2.0 MiB` zero-`wgpu` Web and `Apache-2.0` clean-room security capsules.
3. **Lineage C — Misery-Floor & Multi-Surface Toolkits (8):** `LVGL`, `Clay`, `Dear ImGui`, `egui`, `Dioxus/Blitz`, `libghostty`, `DVUI`, `Ratatui`. Key lesson: arena-based zero-alloc layout (`Clay`) and `RGB565` dirty-span rendering (`LVGL`) prove Misery-Floor feasibility, `Ratatui` covers separate `srx-tui` SSH sessions (`Interop`), while immediate-mode redraws (`egui`, `Dear ImGui`, `DVUI`) fail `0 Hz` dormancy and `Stylo` (`MPL-2.0`) blocks `Blitz`.
4. **Lineage D — Agentic & Generative UI Protocols / SDUI Runtimes (6):** `A2UI`, `json-render`, `Hashbrown`, `DivKit`, `MCP Apps`, `W3C WebMCP`. Key lesson: external wire protocols stay out-of-process in `srx` (`Interop`), while embedded JS/expression runtimes are superseded to protect zero-JS core (`PN-AF-009`) and `0 Hz` idle (`PN-AF-007`).

---

## 5. SWOT Analysis

| Quadrant | Concrete Factors |
| :--- | :--- |
| **Strengths** | Clean-room `Apache-2.0` license with zero embedded royalties; `10` Wave 2 `.sn` modules, `10` Wave 3 `.sn` packages, `pn-ffi` leaf, and `10` zero-dependency pure-Rust oracle crates (`#![forbid(unsafe_code)]`); `22` live verification gates and deterministic `pn-diff` proof PNGs; built-in hostile-input quarantine (`INV-GUI-02`) and 48-state unoccludable `Safety Capsules` (`INV-GUI-08`); guaranteed flagship host (`Sharbh`). |
| **Weaknesses** | Pre-`0.1.0` scaffold with software compositor only today; no live OS window/GPU/CJK-IME/hardware-timing harness yet; `SN-PREREQ-1..3` are closed for `SBC_SLAB` v1, while desktop `.sn` scale-up awaits `DESKTOP_ARENA` v2; solo-maintainer bandwidth. |
| **Opportunities** | Embedded Linux / ARM SBC / industrial HMI teams blocked by `Slint` mandatory embedded commercial licensing or `Qt` LGPL/GPL compliance; Rust and Shulni tool authors seeking `Apache-2.0` zero-Electron surfaces; deterministic visual-diff regression pipelines for AI-assisted UI coding. |
| **Threats** | Standalone `gpui` (`Apache-2.0`) + `Delta` WASM gaining ecosystem gravity; Linebender `vello_hybrid`/`vello_cpu` + `masonry` maturing first; `2–4` person-year OS IME / `1x`-DPI / `AccessKit` engineering cost; upstream Shulni compiler hitting `G0`/`G2`/`G14` stop-loss gates. |

---

## 6. STRIDE Threat Model (Toolkit Surface Level)

| Threat | Example Attack | Prangri Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Hostile repo theme disguises a `Safety Capsule` or approval modal as harmless info. | `P-03` seals Band 2 capsules with `[LOW]`/`[MED]`/`[HIGH]`/`[BLKD]` sigils; untrusted configs cannot mutate chrome tokens. |
| **Tampering** | Malicious ANSI/osc escape or bracketed-paste sequence alters terminal/editor state. | `INV-GUI-02` strips control escapes and rejects `> 64 KiB` SBC payloads; `PROT_READ` seqlock prevents torn reads. |
| **Repudiation** | Silent GPU fallback or ABI drift drops visual evidence of an approval dialog. | `RingTelemetrySink` pins startup/fallback events with `K-INV-12` scrub; `G16` enforces byte-exact `sbc.h` ABI headers. |
| **Information Disclosure** | Secret leaks through telemetry rings or cross-origin Web scripts. | `K-INV-12` pre-write secret scrub; `VER-SURF-67` strict Document/Worker CSP (`script-src 'none'` on static portals). |
| **Denial of Service** | `100,000`-line PTY flood or cyclic reactive signals freeze the UI thread. | `G11` non-reentrant `IntentQueue`; `SignalGraph` cycle breaker; `AccessKit` `10–15 Hz` stream coalescing; `FramePacer` `0 Hz` idle. |
| **Elevation of Privilege** | Global shortcut bypasses a blocking `SafetyModal` or malformed `SVG` triggers script execution. | `KeybindingResolver` traps focus inside Band 2 modals; clipboard quarantine blocks `SVG` and validates raster magic bytes. |

---

## 7. Failure-Mode and Effects Analysis (FMEA) Summary

| Failure Mode | Impact | Mitigation / Exit Gate |
| :--- | :--- | :--- |
| `srx-sn` stalls before `SN-PREREQ-1..3` | High | Keep 10-crate pure-Rust Prangri oracle shipping cleanly; `.sn` remains isolated to `wave2/sbc/` until prerequisites pass. |
| C11 FFI marshaling blows `120 Hz` budget | High | Benchmark handle-indexed flat-slab ABI against `W1`–`W5` before migrating non-POD modules beyond `pn-sbc`. |
| `winit` CJK IME fails `VER-SURF-36` | High | Run `< 200 LOC` IME + `1x`-DPI spike first; keep Sharbh on patched `gpui 0.3.x` if spike fails. |
| Physical Pi Zero 2 W exceeds `32 MiB` `VmRSS` | Medium–High | `G14` stop-loss archives `srx-sbc` or trims buffer format (`C8` vs. `RGB565`) without affecting desktop/web tracks. |
| Dual Rust/`.sn` divergence during migration | Medium | Delete duplicate Rust module logic immediately after bit-exact dual-run parity + rollback soak pass (`P-06`). |
