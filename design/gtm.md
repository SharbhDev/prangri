# Prangri Go-To-Market Strategy and Competitive Positioning

* **Author:** Sarvex Jatasra
* **Version:** `0.0.1`
* **Status:** Active Strategy
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-22
* **References:** [Prangri Vision](./prangri.md) | [Roadmap](./roadmap.md) | [Toolkit Dossiers](../dossiers/README.md) | [Slint Dossier](../dossiers/slint/README.md) | [GPUI Dossier](../dossiers/gpui/README.md)

Prangri does **not** market a pre-`0.1.0` toolkit against mature desktop frameworks with unmeasured promises. It executes a **four-phase proof-wedge GTM strategy** where each adoption tier unlocks only after reproducible artifacts pass public gates.

---

## 1. Four-Phase GTM Wedge Strategy

| Phase | Target Version | Wedge & Primary Audience | Proof Artifact Required Before Launch |
| :--- | :--- | :--- | :--- |
| **Phase 0: Proof Wedge** | `v0.0.x` | Transparent engineering showcase for Rust and Shulni UI engineers on `prangri.dev`. | Live `0 B JS` docs/proofs + scoped WebGL2 Arcade (6 games), `10` Wave 2 `.sn` modules, `10` Wave 3 `.sn` packages, `pn-ffi`, `22/22` automated gate JSON output (Pure-CPU Oracle Verified; Hardware G14 Planned), and build-time `pn-diff` 44-state swatch/heatmap PNGs. Every claim tagged `Target` vs. `Measured`. |
| **Phase 1: Embedded / SBC Wedge** | `v0.1.0` | **Embedded Linux, ARM SBC, and industrial HMI teams** blocked by `Slint` embedded commercial licensing and `Qt` LGPL/GPL compliance. | Measured `G14` run on physical `512 MiB` Raspberry Pi Zero 2 W (`<= 32 MiB` `VmRSS`, `< 0.5%` dormant CPU, `1,000` tear-free KMS/DRM frames) under permissive `Apache-2.0`. |
| **Phase 2: Sharbh Graduation Wedge** | `v0.2.0`–`v0.3.0` | **Agentic ADE and developer-tool builders** wanting zero-Electron, hostile-input-hardened multi-surface UIs. | Reproducible head-to-head `W1`–`W5` benchmark report vs. `gpui 0.3.x` and Electron, verified `< 200 LOC` CJK IME/`1x`-DPI spike, and live `srx-web` `<= 2.0 MiB` gzip demo. |
| **Phase 3: Standalone Ecosystem** | `v0.4.0`–`v1.0.0` | **External Shulni (`.sn`) and Rust application teams** building dashboards, terminals, kiosks, and secure tools. | Self-hosted Shulni (`G8`), `SN-PREREQ-1..3` complete, frozen `1.0` ABI golden tests, starter templates, and package registry releases. |

---

## 2. Competitive Positioning and Total Cost of Ownership (TCO)

| Toolkit | Core License | Embedded / Commercial Trap | Idle Memory Class | Web Bundle Strategy | Primary GTM Gap Prangri Targets |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Prangri (`pn`)** | `Apache-2.0` | **None** (permissive all tiers) | `<= 32 MiB` SBC; `<= 180 MiB` Desktop (`Target`) | Zero-`wgpu` DOM + static WGSL (`<= 2.0 MiB` gzip, `Target`) | Open `Apache-2.0` alternative for `512 MiB` SBC + ADE + Web CSP airlock. |
| **Slint** | GPLv3 / Royalty-free / Commercial | **Mandatory commercial license for all embedded systems** | `< 300 KiB` MCU (`Measured` vendor) | `wasm32` canvas | Prangri removes per-device embedded royalty and legal friction. |
| **Qt / QML** | GPL / LGPL / Commercial | Dynamic-link LGPL burden or high per-seat/royalty fees | Tens of MiB + C++/JS runtime | Heavy Qt WASM payload | Prangri avoids C++/JS bridge, license audits, and heavy footprint. |
| **GPUI (`Zed`)** | `Apache-2.0` | None (`cbindgen` build patch needed for strict allowlists) | `176–234 MiB` Desktop (`Measured` Zed/RSCode) | ~`23 MB` compressed WASM (reported) | Prangri adds SBC/MCU, `<= 2.0 MiB` Web, and hostile-input capsules. |
| **Electron** | `MIT` (large dep tree) | High RAM/disk/battery cost & Chromium CVE surface | `741–2,397 MiB` (`Measured` RSCode comparison) | Native Chromium | Prangri cuts memory footprint by an order of magnitude (`Target`). |
| **LVGL 9** | `MIT` | None (unsafe C memory model) | `64–512 KiB` MCU (`Measured` vendor) | Emscripten demo only | Prangri adds memory safety, ADE widgets, `CVD`/`WCAG`, and Web/Desktop parity. |

---

## 3. Jobs-to-be-Done (JTBD), Personas, and Switching Costs

| Persona | Core Job-to-be-Done | Key Pain Today | Switching Cost & Friction Reducer |
| :--- | :--- | :--- | :--- |
| **Embedded Linux / HMI Engineer** | Ship a crisp `1080p` status/control screen on a `512 MiB` ARM board with zero royalty negotiations. | `Slint` requires commercial embedded contracts; `Qt` demands LGPL compliance or expensive seats; `LVGL` is C with manual memory safety. | **Medium:** Rewrite UI screens against `pn-sbc` / `.sn`. Reduced by clean-room `Apache-2.0`, `C8`/`RGB565` contrast proofs, and `1,000`-frame KMS/DRM harness. |
| **Sharbh ADE Core Engineer** | Evolve Sharbh's six surfaces without blocking Track A releases or inheriting framework lock-in. | `gpui` ships heavy WASM and no SBC path; framework types leak into specs. | **Low:** `StranglerSeam` swaps `ViewModel`/`UiIntent` hosts behind `SRX_GUI_BACKEND` with zero domain rewrite. |
| **Security-Conscious Rust Tool Builder** | Render diffs, logs, and approval prompts without clipboard/SVG/WebView spoofing or `unsafe` sprawl. | Immediate-mode GUIs burn idle CPU and lack sealed Safety Capsules or Web CSP airlocks. | **Low–Medium:** Adopt `pn-core`, `pn-platform`, `pn-diff`, and `pn-widgets` individually (zero external dependencies). |
| **Shulni App Author (Phase 3)** | Write one arena-safe, effect-typed `.sn` UI that runs natively on MCU, SBC, Desktop, and Web. | No native Shulni GUI toolkit exists yet. | **Zero:** Prangri ships as the canonical first-party Shulni GUI toolkit. |

---

## 4. Distribution Channels & Growth Metrics

* **Primary channel (Phases 0–2):** `prangri.dev` (`0 B JS` docs/proofs + scoped WebGL2 Arcade), `SharbhDev/prangri` GitHub releases, and cross-linking from `sharbh.dev` and `shulni.dev`.
* **Evidence-driven engineering content:** Publish falsifiable benchmark posts only when backed by runnable commands and named hardware (`G14` Pi Zero 2 W power/RSS log; `pn-diff` `RGB565`/`CVD` quantization post; `W1`–`W5` vs. `gpui`).
* **Anti-hype rule:** Never publish roadmaps as shipped features, never run paid ad campaigns before `v0.1.0` `Measured` hardware proofs exist, and never hide known gaps (`IME`, `1x`-DPI, `SN-PREREQ-1..3`).
