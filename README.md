<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./brand/assets/lockup-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="./brand/assets/lockup-light.svg" />
    <img src="./brand/assets/lockup-dark.svg" width="460" alt="Prangri horizontal wordmark lockup: geometric crest with PRAHN-gree UI toolkit wordmark" />
  </picture>
</p>

<p align="center">
  <strong>Render <code>.sn</code> UI on desktop, web, TV, and ARM.</strong><br />
  <code>512 MiB</code> ARM boards, mobile, tablet, <code>120 Hz</code> desktops, thin Web (<code>&lt;= 2.0 MiB</code> gzip), and <code>10-foot</code> TV &mdash; zero Electron bloat, zero embedded royalties.<br />
  Pronounced <strong><code>PRAHN-gree</code></strong> (<code>/ˈprɑːŋɡriː/</code>) · <a href="./brand/VOICE.md">Verbal Identity Kit</a>.<br />
  Built as the <strong>gated Act-2 UI toolkit (<code>pn</code>)</strong> of the Sharbh Trika under <a href="./adr/0003-shulni-exclusive.md"><strong>ADR-0003</strong></a> and <a href="./adr/0004-shulni-evolution.md"><strong>ADR-0004</strong></a>.
</p>

<p align="center">
  <a href="./LICENSE"><img src="https://img.shields.io/badge/License-Apache--2.0-1D4ED8?style=flat-square" alt="License: Apache-2.0" /></a>
  <a href="./adr/0003-shulni-exclusive.md"><img src="https://img.shields.io/badge/Runtime-Shulni_(.sn)_%C2%B7_ADR--0003%2F0004-030F17?style=flat-square" alt="Runtime: Shulni (.sn), ADR-0003 and ADR-0004" /></a>
  <a href="./crates/pn-shell/src/gates.rs"><img src="https://img.shields.io/badge/Gates-20_Verified-047857?style=flat-square" alt="20 verified gates" /></a>
  <a href="#architecture"><img src="https://img.shields.io/badge/Targets-SBC_%C2%B7_Mobile_%C2%B7_Tablet_%C2%B7_Desktop_%C2%B7_Web_%C2%B7_TV-0B2435?style=flat-square" alt="Targets: SBC, Mobile, Tablet, Desktop, Web, and TV" /></a>
  <a href="https://github.com/SharbhDev/prangri/actions/workflows/ci.yml"><img src="https://github.com/SharbhDev/prangri/actions/workflows/ci.yml/badge.svg" alt="CI status" /></a>
</p>

<p align="center">
  <a href="https://prangri.dev/"><strong>Website</strong></a> &nbsp;·&nbsp;
  <a href="https://prangri.dev/play/studio/">Live Studio</a> &nbsp;·&nbsp;
  <a href="https://prangri.dev/showcase/">Morph Showcase</a> &nbsp;·&nbsp;
  <a href="#architecture">Architecture</a> &nbsp;·&nbsp;
  <a href="#problem-statement">Problem</a> &nbsp;·&nbsp;
  <a href="#crate-architecture">Crates</a> &nbsp;·&nbsp;
  <a href="#performance-and-gate-budgets">Budgets &amp; Gates</a> &nbsp;·&nbsp;
  <a href="#security-model">Security</a> &nbsp;·&nbsp;
  <a href="#quick-start">Quick Start</a> &nbsp;·&nbsp;
  <a href="#roadmap">Roadmap</a>
</p>

<p align="center">
  <img src="./brand/assets/demo.gif" alt="Animated Prangri demo showing real srx-gui workbench, Safety Capsule modal, CVD-safe palette, 512 MiB SBC framebuffer renders, and 20 passing verification gates" width="100%" />
</p>
<p align="center"><sub>Live <code>srx-gui</code> and <code>srx-sbc</code> framebuffer captures with all <code>20/20</code> automated verification gates passing.</sub></p>

> **In one line:** Security-hardened `Apache-2.0` UI toolkit in **Shulni (`.sn`)** for every screen — from `512 MiB` ARM boards to mobile, tablet, `120 Hz` desktops, browsers (`<= 2.0 MiB` gzip), and TV — with zero Electron bloat, zero embedded royalties, and unspoofable Safety Capsules.

**Prangri (`pn`, pronounced `PRAHN-gree`)** is the gated Act-2 UI toolkit in the **Sharbh Trika**, paired with [**Sharbh**](https://sharbh.dev/) (`sr` / `srx`) and [**Shulni**](https://shulni.dev/) (`sn` / `.sn`).

* **Any-screen footprint & zero royalties (`Apache-2.0`):** Targets `512 MiB` SBCs (`<= 32 MiB` RSS, `Target`), mobile (`>= 44 pt`), tablet, `120 Hz` desktops (`<= 180 MiB` PSS, `Target`), thin Web (`<= 2.0 MiB` gzip, `Target`), and `10-foot` TV (`>= 64 pt`).
* **Shulni (`.sn`) core + thin native leaves (`ADR-0003` / `ADR-0004`):** `10` Wave 2 `.sn` modules, `10` Wave 3 multi-module `.sn` packages (`pn_seam`, `pn_core`, `pn_widgets`, `pn_layout`, `pn_render`, `pn_platform`, `pn_diff`, `pn_web`, `pn_sbc`, `pn_shell`), and the `120 Hz` `pn-ffi` dual-run leaf ship today; OS, GPU, IME, and ARIA leaves stay native.
* **Hostile-boundary defense & `20` live gates:** Sanitizes clipboard bytes, rejects malformed fonts, enforces `PROT_READ` SHM seqlocks, and verifies `44`-state `WCAG 2.1` + `CVD` unspoofable Safety Capsules against `10` zero-dependency Rust differential oracle crates.

> [!NOTE]
> **Release status (`VERSION 0.0.1`):** Per [ADR-0003](./adr/0003-shulni-exclusive.md) and [ADR-0004](./adr/0004-shulni-evolution.md), pure **Prangri (`pn`)** UI logic compiles from **Shulni (`.sn`)** behind flat-slab C11 ABI seams (`pn-ffi`), while thin OS, GPU, IME, and ARIA leaves remain native. Today this repository ships `10` Wave 2 `.sn` modules, `10` Wave 3 multi-module `.sn` packages (`pn_seam`, `pn_core`, `pn_widgets`, `pn_layout`, `pn_render`, `pn_platform`, `pn_diff`, `pn_web`, `pn_sbc`, `pn_shell`), `pn-ffi`, `10` zero-dependency Rust differential verification oracle crates (`20/20` gates), and the dedicated website ([prangri.dev](https://prangri.dev/)). The Shulni compiler (`srx-sn`) lives in [SharbhDev/shulni](https://github.com/SharbhDev/shulni). The host ADE lives in [SharbhDev/sharbh](https://github.com/SharbhDev/sharbh).

<!-- srx:sync:start:readme_inventory -->
**Verified repository inventory (`cargo xtask docs sync`):** `10` Wave 2 `.sn` modules, `10` Wave 3 multi-module `.sn` packages (`pn_core`, `pn_diff`, `pn_layout`, `pn_platform`, `pn_render`, `pn_sbc`, `pn_seam`, `pn_shell`, `pn_web`, `pn_widgets`), `20` total Shulni UI modules/packages, `10` zero-dependency Rust differential oracle crates, `20/20` live verification gates (`.srx/gates.yaml`), and `7` ADRs (`0001`–`0007`).
<!-- srx:sync:end:readme_inventory -->

---

## Architecture

Prangri separates a pure Shulni (`.sn`) core (`wave2/` + `wave3/`) behind versioned flat-slab C11 ABI seams (`pn-ffi`) from thin native OS, GPU, IME, `AccessKit`, and Web DOM/WebGPU leaves. Ten zero-dependency Rust oracle crates verify every gate until `.sn` parity completes, and Prangri graduates behind `StranglerSeam` without blocking Sharbh Track A:

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./brand/assets/architecture-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="./brand/assets/architecture-light.svg" />
    <img alt="Prangri StranglerSeam and any-screen topology diagram showing pn-seam, core/layout/platform/widgets/diff crates, render/web/sbc backends, and pn-shell 20-gate runner" src="./brand/assets/architecture-dark.svg" width="100%" />
  </picture>
</p>

```mermaid
flowchart TD
    Host["srxd Daemon and srx-kit (ViewModel / UiIntent)"] --> Seam["pn-seam (StranglerSeam, Retained Arenas, AtlasSlab)"]
    Seam --> Core["pn-core (SrxDisplayList, Overlays, TV Grid, AccessKit)"]
    Seam --> Layout["pn-layout (Integer Flex/Split, SignalGraph, HeightIndex)"]
    Seam --> Platform["pn-platform (Clipboard Quarantine, SHM Seqlock, GPU Recovery)"]
    Core --> Render["pn-render (3-Band Compositor, LRU Tiles, WebGPU Failover)"]
    Layout --> Render
    Platform --> Render
    Core --> Sbc["pn-sbc (KMS/DRM Blitter, 8x16 Font ROM, RGB565/C8 LUTs)"]
    Layout --> Sbc
    Platform --> Sbc
    Core --> Web["pn-web (Zero-wgpu GlyphGrid WGSL, Canvas2D, DOM Bridge)"]
    Render --> Web
    Core --> Widgets["pn-widgets (Editor, Diff, Palette, SafetyCapsule, TV Grid)"]
    Layout --> Widgets
    Sbc --> Widgets
    Core --> Diff["pn-diff (P6 PPM Decoder, Pixeldiff, 44-State Swatch Sheets)"]
    Render --> Diff
    Sbc --> Diff
    Sn["wave2/sbc/sbc.sn (Shulni C11 ModuleSeam)"] --> Abi["wave2/sbc/abi/sbc.h (SRX_ABI_VERSION = 1)"]
    Abi --> Sbc
    Render --> Shell["pn-shell (PrangriWorkbench, 20-Gate Suite, srx-gui CLI)"]
    Diff --> Shell
    Sbc --> Shell
    Web --> Shell
    Widgets --> Shell
```

---

## Crate Architecture

Ten temporary Rust bootstrap oracle crates share one workspace (`#![forbid(unsafe_code)]`) until Shulni (`.sn`) ports pass all `20` gates per [ADR-0003](./adr/0003-shulni-exclusive.md), plus excluded tooling and support crates:

| Crate | Binary | Purpose |
| :--- | :--- | :--- |
| `crates/pn-core` | — | Display list IR (`SrxDisplayList`), overlay stack, TV tile focus grid, `AccessKit` coalescer, and telemetry sink. |
| `crates/pn-diff` | — | Binary `P6` PPM decoder, `pixeldiff` regression comparator, heatmap renderer, and `44`-state theme swatch sheets. |
| `crates/pn-layout` | — | Integer Flex/Split `LayoutTree`, reactive `SignalGraph` with cycle breaker, typed text offsets, and `HeightIndex`. |
| `crates/pn-platform` | — | Clipboard quarantine, SHM seqlock, `UiStateStore`, CUJ 2 GPU recovery, `KeybindingResolver`, and `GlyphRasterizer`. |
| `crates/pn-render` | — | 3-band software compositor, LRU vector tile cache, frame pacer, and `WebGPU` failover state machine. |
| `crates/pn-sbc` | `srx-sbc` | Blitter, clean-room `8x16` font ROM, dirty-row grid, `W2` 4-pane scene, `G13` 44-state theme audit, `DisplaySurface`, hostile input sanitizer, `FocusRing`, `SbcHost`, PPM export, and Wave 2 ABI parity. |
| `crates/pn-seam` | — | `StranglerSeam` trait contracts, retained arenas, `AtlasSlab`, and `SeamHost`. |
| `crates/pn-web` | — | Zero-`wgpu` `GLYPH_GRID_WGSL` packer, `Canvas2dBackend`, DOM IME/ARIA/search bridge, and `VER-SURF-67` CSP guards. |
| `crates/pn-widgets` | — | Pull-based virtual viewport, code editor, unified diff, command palette, sealed `SafetyCapsuleCard`, and TV tile wallboard. |
| `crates/pn-shell` | `srx-gui` | Integrated `PrangriWorkbench`, `20`-gate verification suite, and `diff-ppm` / `swatch-sheet` CLI. |
| `crates/pn-site` | *(excluded)* | Pure-Rust zero-JS static site generator for `prangri.dev`. |
| `crates/pn-xtask` | *(excluded)* | Pure-Rust repository checks, docs sync, plan DAG, ABI, SBOM, and site CLI. |
| `crates/pn-arcade` | *(excluded)* | Interactive browser arcade game core compiled to WASM for `/play/`. |
| `crates/pn-arcade-sys` | *(excluded)* | Thin `wasm32` bindings and WebGL2 host bridge for `pn-arcade`. |
| `crates/pn-island` | *(excluded)* | Event-driven Rust-WASM SBC studio core for `/play/studio/` (`44` CVD theme states, RGB565/C8, pixeldiff heatmap). |
| `crates/pn-island-sys` | *(excluded)* | Thin `wasm32` bindings and SRI boot loader for `pn-island` (`<= 120 KiB` gzip cap). |
| `crates/pn-ffi` | *(excluded)* | C-ABI facade and header contract for external host embedding. |

Core routes on [prangri.dev](https://prangri.dev/) and `gh-pages` ship `0 B` JavaScript and `0 B` WebAssembly (`script-src 'none'`). Opt-in `/play/studio/` and `/play/<game>/` islands on `prangri.dev` run behind SHA-256 SRI and scoped CSP headers (`script-src 'self' 'wasm-unsafe-eval'`, `connect-src 'self'`, `worker-src 'none'`).

---

## Problem Statement

Current GUI stacks for developer tools and code agents create five failures across desktop, web, and low-memory hardware:

1. **Electron memory bloat:** Chromium and Node shells consume `741`-`2,397 MiB` idle RAM. That footprint fails on `512 MiB` ARM single-board computers without GPU drivers or Mesa `Lavapipe`.
2. **Framework lock-in in specs:** Direct references to one UI toolkit's internal state types leak into domain specifications and block clean renderer swaps.
3. **Oversized browser GPU bundles:** Compiling full GPU shader stacks to `wasm32` yields roughly `23 MB` compressed payloads and breaks native `Cmd+F`, IME, clipboard, and ARIA support.
4. **Hostile OS input surfaces:** Unfiltered clipboard bytes, malformed font tables, untrusted control sequences, and occluded risk badges expose security boundaries to spoofing and crashes.
5. **Incompatible transitive licenses:** Copyleft and excluded dependencies (`MPL-2.0`, `LGPL`, and bundled `OFL-1.1` fonts) violate the clean-room `Apache-2.0` license boundary.

### How Prangri Compares

| Toolkit | Core License | Embedded / Commercial Trap | Idle Memory Class | Web Bundle Strategy | Hostile-Input Defense |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Prangri (`pn`)** | `Apache-2.0` | **None** (permissive all tiers) | `<= 32 MiB` SBC; `<= 180 MiB` Desktop (`Target`) | Zero-`wgpu` WGSL + Canvas2D (`<= 2.0 MiB` gzip, `Target`) | Clipboard quarantine and unspoofable Safety Capsules |
| **Electron** | `MIT` (large dep tree) | High RAM/battery & Chromium CVE surface | `741–2,397 MiB` (`Measured`) | Native Chromium | Shared DOM/WebView surface |
| **Slint** | GPLv3 / Royalty-free / Commercial | **Mandatory commercial license for embedded systems** | `< 300 KiB` MCU (`Measured` vendor) | `wasm32` canvas | App-level responsibility |
| **Qt / QML** | GPL / LGPL / Commercial | Dynamic-link LGPL burden or per-seat royalties | Tens of MiB + C++/JS runtime | Heavy Qt WASM payload | App-level responsibility |
| **GPUI (`Zed`)** | `Apache-2.0` | None (`cbindgen` patch for strict allowlists) | `176–234 MiB` Desktop (`Measured`) | ~`23 MB` compressed WASM (reported) | App-level responsibility |
| **LVGL 9** | `MIT` | None (unsafe C memory model) | `64–512 KiB` MCU (`Measured` vendor) | Emscripten demo only | Manual C bounds and safety |

---

## Performance and Gate Budgets

All `20` automated gates run via `cargo run --bin srx-gui -- gates --json`, and SBC workloads run via `cargo run --bin srx-sbc -- workloads --json`:

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./brand/assets/budgets-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="./brand/assets/budgets-light.svg" />
    <img alt="Prangri any-screen memory and bundle budgets chart comparing desktop PSS, SBC VmRSS, and pn-web gzip payload against Electron and full wgpu stacks" src="./brand/assets/budgets-dark.svg" width="100%" />
  </picture>
</p>

| Surface | Gate / Metric | Target | Hard Fail Limit |
| :--- | :--- | :--- | :--- |
| **Desktop** | `W1` idle memory (`1440p`, `t=90 s`) | `<= 180 MiB` PSS | `> 250 MiB` `VmRSS` |
| **Desktop** | `W1` dormant rate (`VER-SURF-28`) | `0 Hz`, `< 0.5%` CPU | `> 0 Hz` or `>= 1.0%` CPU |
| **Desktop** | `W2` keystroke isolation | Untouched panes never repaint | Any spurious repaint |
| **Desktop** | `W3` typing latency (`120 Hz`) | `p50 <= 8 ms`, `p99 <= 12 ms` | `p99 > 16.67 ms` |
| **Desktop** | `W4` observer leaks (`VER-SURF-26`) | `0` leaked observers (`50` morphs) | `> 0` leaks |
| **Web** | `W5` `srx-web` gzip payload | `<= 1.5 MiB` | `> 2.0 MiB` (`2,097,152 B`) |
| **Web** | `W5` `GPUDevice.lost` x2 failover | `<= 1.0 s` | `> 1.5 s` or dropped session |
| **Web** | `VER-SURF-67` DOM bridge and CSP | Strict CSP, zero `wgpu` link | Any CSP bypass |
| **SBC** | `G14` idle `VmRSS` (`512 MiB` ARM SBC) | `<= 32 MiB` (`<= 24 MiB` probe) | `> 32 MiB` |
| **SBC** | `G14` probe C11 source budget | `<= 300 LOC` | `> 300 LOC` |
| **SBC** | `G13` blitter cap and swapchain | `1080p` max, `1,000` tear-free frames | Any busy-slot write |
| **SBC** | `G13` palette and accessibility parity | `44` theme/`CVD` states pass `WCAG 2.1` | Any contrast or `CVD` failure |

---

## Security Model

Prangri treats every OS event, clipboard byte, font table, and embedded view as untrusted input:

1. **Hostile OS input quarantine (`INV-GUI-02`):** `pn-platform` and `pn-sbc` sanitize clipboard payloads, reject malformed fonts, and strip untrusted control sequences.
2. **Unoccludable Safety Capsules (`INV-GUI-08`):** `pn-sbc` enforces non-occlusion and locks `44` theme and `CVD` states to `WCAG 2.1` contrast rules.
3. **Web CSP airlock (`VER-SURF-67`):** `pn-web` enforces strict CSP isolation and links zero `wgpu` or `naga` code.
4. **Read-only shared memory framing:** `pn-platform` maps viewport frames read-only (`PROT_READ`) with bounded seqlock retries.
5. **Zero-unsafe bootstrap boundary:** All `10` Rust bootstrap oracle crates enforce `#![forbid(unsafe_code)]`, `unwrap_used = "deny"`, and `expect_used = "deny"`.

### Verified Toolkit Capabilities

* **Four `SafetyModal` posture views ([ADR-0007](./adr/0007-airgap-proximity.md)):** `AirgapViewModel` with `AirgapReceiptPrompt`, `ProximityPairingSheet` with `DtnSpoolHudView` (`crates/pn-seam/src/posture.rs`), optical `SyncFrontier` QR summary sheet (`crates/pn-shell/src/workbench.rs`) with `CameraGuard32` teardown (`crates/pn-web/src/security.rs` and `wave3/pn_web/`), and `LaneBQuarantineView` with `LaneBDecision` approval/rejection gate (`crates/pn-shell/src/workbench.rs`).
* **C11 ABI golden lock and SPDX 2.3 SBOM:** `cargo xtask abi check` verifies `.srx/abi-golden.yaml` against all Wave 2 and Wave 3 C11 headers. `cargo xtask sbom --check` verifies permissive license compliance and emits a deterministic `SPDX 2.3` JSON SBOM.
* **Live WASM Studio and Morph Showcase:** [`/play/studio/`](https://prangri.dev/play/studio/) runs `pn-island` (`<= 120 KiB` gzip WASM, `0 Hz` idle), and [`/showcase/`](https://prangri.dev/showcase/) presents zero-JS adaptive screen tiers across all six surfaces.

---

## Quick Start

Run the workspace checks, SBC workload gates, 20-gate suite, and static site verification locally:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Run SBC workload gates and the 20-gate Prangri suite
cargo run --bin srx-sbc -- workloads --json
cargo run --bin srx-gui -- gates --json

# Render a deterministic proof frame to PPM
cargo run --bin srx-gui -- preview-ppm --out target/prangri-preview.ppm

# Verify docs sync, C11 ABI lock, SPDX 2.3 SBOM, and dual-target static site (website + gh-pages)
cargo xtask docs check
cargo xtask abi check
cargo xtask sbom --check
cargo xtask site check
```

---

## Roadmap

| Stage | Scope | Status |
| :--- | :--- | :--- |
| **Wave 0 (`probes/sbc`)** | Throwaway KMS/DRM probe (`main.sn` and `main.c`, `<= 300 LOC`) under `G14`. | Active Scaffold |
| **Wave 2 (`srx-sbc` + `pn-sbc`)** | Tracked `wave2/sbc/abi/sbc.h` (`SRX_ABI_VERSION = 1`), UBSan harness, and `pn-sbc` ABI parity. | Active |
| **Phase B1 (`gpui`)** | Track A `srx-ui` on patched `gpui 0.3.x` behind `srx-kit` `StranglerSeam`. | Track A |
| **Phase B2 (`srx-gui`, conditional)** | `< 200 LOC` IME/`1x`-DPI spike and 3-crate desktop fallback if Phase B1 hits a Hard Fail. | Contingency Only |
| **Web and TV (`v0.3.0`)** | Single-bundle `srx-web` (`<= 2.0 MiB` gzip) with `WebGPU`-to-`Canvas2D` failover and TV kiosk. | Active Scaffold (`pn-web`) |
| **Telemetry Ring (`v0.4.0`)** | Attach `srx-telemetry` downstream to `UiTelemetrySink` with zero forward coupling. | Planned |

---

## Repository Structure

| Path | Purpose |
| :--- | :--- |
| `brand/assets/` | Official Prangri hero, face card, marks, architecture/budget SVGs, and Trika banners. |
| `brand/social/` | Platform-sized social media kits for X, YouTube, Instagram, Threads, and LinkedIn. |
| `brand/themes/prangri.toml` | Canonical `prangri-dark` and `prangri-light` OKLCH theme definitions. |
| `brand/drafts/` | Archived visual drafts and exploration renders for Prangri. |
| `design/` | Toolkit architecture briefs, layout studies, website design, and competitive audits (`gui.md`, `portal.md`, `renderer.md`, `sbc.md`). |
| `specs/` | Normative scene-graph, GPU compositor, input, accessibility, and SBC specifications (`renderer.md`, `sbc.md`). |
| `adr/` | Architecture Decision Records (`0001-toolkit.md`–`0007-airgap-proximity.md`). |
| `principles/` | Ten normative constitutional principles (`P-01`–`P-10`) with `M-01` precedence. |
| `features/` | Six-surface capability matrix, sensible defaults, freeze ledger (`PN-F-001`–`032`), and YAML ledger. |
| `dossiers/` | Sixteen contemporary GUI toolkit dossiers across language, IDE, and Misery-Floor lineages. |
| `plan/` | Git-native backlog (`8` epics, `18` tasks) with acyclic TOML dependency DAG. |
| `probes/sbc/` | Wave 0 throwaway KMS/DRM probe (`main.sn` and `main.c`, `<= 300 LOC`). |
| `wave2/sbc/` | Wave 2 `srx-sbc` core (`sbc.sn`), tracked ABI header (`abi/sbc.h`), and UBSan harness (`sbc_harness.c`). |
| `wave2/runtime/` | Wave 2 Shulni runtime state machines (`runtime.sn`), tracked ABI header (`abi/runtime.h`), and UBSan parity harness (`runtime_harness.c`). |
| `wave2/layout/` | Wave 2 Shulni layout geometry (`layout.sn`), tracked ABI header (`abi/layout.h`), and UBSan parity harness (`layout_harness.c`). |
| `wave2/seam/` | Wave 2 Shulni `StranglerSeam` state machines (`seam.sn`), tracked ABI header (`abi/seam.h`), and UBSan parity harness (`seam_harness.c`). |
| `wave2/render/` | Wave 2 Shulni display-list and pixel math (`render.sn`), tracked ABI header (`abi/render.h`), and UBSan parity harness (`render_harness.c`). |
| `wave2/web/` | Wave 2 Shulni web isolation, bundle budget, camera guard, IME, and ARIA helpers (`web.sn`), tracked ABI header (`abi/web.h`), and UBSan harness (`web_harness.c`). |
| `wave2/platform/` | Wave 2 Shulni SHM seqlock, clipboard quarantine, keymap isolation, state header, and telemetry rate limits (`platform.sn`), tracked ABI header (`abi/platform.h`), and UBSan harness (`platform_harness.c`). |
| `wave2/widgets/` | Wave 2 Shulni viewport scroll, diff summary, palette selection, fuzzy scoring, safety tags, and TV tile geometry (`widgets.sn`), tracked ABI header (`abi/widgets.h`), and UBSan harness (`widgets_harness.c`). |
| `wave2/text/` | Wave 2 Shulni text classification, cell width, `UTF-8`/`UTF-16` lengths, cell wrap, and height index (`text.sn`), tracked ABI header (`abi/text.h`), and UBSan harness (`text_harness.c`). |
| `wave2/slab/` | Wave 2 `SN-PREREQ-2` handle-indexed flat-slab table, aligned bump arena, and `FNV-1a` frame batch ABI (`slab.sn`), tracked ABI header (`abi/slab.h`), and UBSan harness (`slab_harness.c`). |
| `wave3/pn_seam/` | First Wave 3 multi-module `sn.toml` package (`IntentRing256`, `FrameSlab4096`, `ObserverTable64` with `Handle<U64>`), deterministic `sn.lock`, tracked `abi/pn_seam.h`, and UBSan harness (`pn_seam_harness.c`). |
| `wave3/pn_core/` | Second Wave 3 multi-module `sn.toml` package (`SignalGraph64`, `OverlayStack32`, `TvGrid16` SCC graph), deterministic `sn.lock`, tracked `abi/pn_core.h`, and UBSan harness (`pn_core_harness.c`). |
| `wave3/pn_widgets/` | Third Wave 3 multi-module `sn.toml` package (`VirtualViewport128`, `UnifiedDiff64`, `Palette32`, `SafetyCapsuleState`, `TileWallboard`, `CodeEditor128`), deterministic `sn.lock`, tracked `abi/pn_widgets.h`, and UBSan harness (`pn_widgets_harness.c`). |
| `wave3/pn_layout/` | Fourth Wave 3 multi-module `sn.toml` package (`VER-SURF-36` UTF-8/UTF-16 offsets, cell wrap, `HeightIndex128`, and `G12` `SplitOut8`), deterministic `sn.lock`, tracked `abi/pn_layout.h`, and UBSan harness (`pn_layout_harness.c`). |
| `wave3/pn_render/` | Fifth Wave 3 multi-module `sn.toml` package (`FramePacerState`, `WebGpuFailoverState`, and `TileCache32` LRU cache), deterministic `sn.lock`, tracked `abi/pn_render.h`, and UBSan harness (`pn_render_harness.c`). |
| `wave3/pn_platform/` | Sixth Wave 3 multi-module `sn.toml` package (`GpuRecovery16`, `ShmReaderState`, clipboard quarantine, and `KeymapTable32`), deterministic `sn.lock`, tracked `abi/pn_platform.h`, and UBSan harness (`pn_platform_harness.c`). |
| `wave3/pn_diff/` | Seventh Wave 3 multi-module `sn.toml` package (`PixelDiffAcc`, binary `P6` `PpmBuf256` parser, and `SwatchRectOp` emitter), deterministic `sn.lock`, tracked `abi/pn_diff.h`, and UBSan harness (`pn_diff_harness.c`). |
| `wave3/pn_web/` | Eighth Wave 3 multi-module `sn.toml` package (`CameraGuard32`, `DomBridge256`, and `security.sn` origin/pairing/relay/budget/TV guards), deterministic `sn.lock`, tracked `abi/pn_web.h`, and UBSan harness (`pn_web_harness.c`). |
| `wave3/pn_sbc/` | Ninth Wave 3 multi-module `sn.toml` package (`C8Palette256`, `DirtyGrid64`, `FocusRing8`, `AnsiBuf64`, `G14` evaluator, and `SbcSwapState`), deterministic `sn.lock`, tracked `abi/pn_sbc.h`, and UBSan harness (`pn_sbc_harness.c`). |
| `wave3/pn_shell/` | Tenth Wave 3 multi-module `sn.toml` package (`PostureState`, `ShellModalState`, `WorkbenchState`, and `GateSuiteState`; `10/10` runtime crates hosted), deterministic `sn.lock`, tracked `abi/pn_shell.h`, and UBSan harness (`pn_shell_harness.c`). |
| `crates/pn-ffi/` | Excluded `#![deny(unsafe_code)]` FFI leaf mirroring all ten Wave 2 and ten Wave 3 C11 ABI headers with `size_of`/`offset_of!` parity, `ADR-0006` `os_leaf`, `SRX_GUI_BACKEND` rollback switch, `catch_unwind` guard, opt-in `link-wave2`/`link-wave3` dual-run tests, `pn-wave3-soak`, and `pn-ffi-bench`. |
| `crates/` | Ten temporary Rust bootstrap oracle crates and excluded `pn-site` build tooling (see [Crate Architecture](#crate-architecture) and [ADR-0003](./adr/0003-shulni-exclusive.md)). |

---

## Why the Name Prangri

<p align="center">
  <img src="./brand/assets/foundry-hero.jpg" alt="Prangri Register A precision foundry 3D render in Indranila obsidian glass and machined cobalt metal" width="100%" />
</p>

<p align="center">
  <img src="./brand/assets/hero.jpg" alt="Prangri: Eight-armed luminous fair cosmic sapphire-blue winged guardian swooping downward with hooked raptor wings, viewer-right silver crescent moon, bare-neck hooded cobra, short ivory Mundamala, and four uniform crowned companions" width="100%" />
</p>

<p align="center">
  <img src="./brand/assets/face.jpg" alt="Prangri close-up dark-oil face card portrait in cosmic sapphire-blue living-human realism with viewer-right silver crescent moon and bare-neck cobra" width="360" />
</p>

In classical Indian iconography, **Pratyangira** is a fierce guardian that confronts threats directly. **Prangri** (`PRAHN-gree`) applies that discipline to user interfaces: it isolates untrusted external inputs and keeps every rendered surface strictly contained. See [brand/ICONOGRAPHY.md](./brand/ICONOGRAPHY.md) for artwork and token rules.

<p align="center">
  <img src="./brand/assets/trinity-banner.jpg" alt="Sharbh Trika banner showing luminous fair-emerald Shulni rising inward from the left, harmonized Sharbh atop Mount Mandara (Mandar Parvat) with bipedal winged lion-minotaurs at the center apex, and cosmic sapphire-blue Prangri descending inward from the right" width="100%" />
</p>

<p align="center">
  <img src="./brand/assets/social-preview.png" alt="Prangri (pn) social preview card: Render .sn UI on desktop, web, TV, and ARM. Circular winged sapphire emblem on deep Indranila grid canvas." width="100%" />
</p>

Explore the full Trika: [**Sharbh**](https://sharbh.dev/) (`sr` / `srx`, center ADE kernel), [**Shulni**](https://shulni.dev/) (`sn` / `.sn`, systems and UI language), and [**Prangri**](https://prangri.dev/) (`pn`, Shulni-exclusive UI toolkit).

---

## Documentation

| Doc | Contents |
| :--- | :--- |
| [principles/README.md](./principles/README.md) | Normative constitution (`P-01`–`P-10`) and conflict precedence. |
| [design/README.md](./design/README.md) | Vision (`prangri.md`), architecture, roadmap, GTM, workflows, journeys, and technical designs. |
| [features/README.md](./features/README.md) | Six-surface capability matrix, sensible defaults, and feature freeze ledger. |
| [dossiers/README.md](./dossiers/README.md) | Eighteen contemporary GUI toolkit dossiers and verdict matrix. |
| [plan/README.md](./plan/README.md) | Git-native backlog (`8` epics, `18` tasks) and Mermaid dependency DAG. |
| [brand/DESIGN.md](./brand/DESIGN.md) | Prangri visual design system, quantized palette rules, and iconography. |
| [brand/VOICE.md](./brand/VOICE.md) | Canonical verbal identity kit, locked taglines, phonetics, and copy caps. |
| [specs/README.md](./specs/README.md) | Normative `pn` toolkit specification index. |
| [adr/README.md](./adr/README.md) | Architecture Decision Records (`0001`–`0007`). |
| [AGENTS.md](./AGENTS.md) | Clean-room rules, license allowlist, naming, and ASD-STE100 standard. |
| [CONTRIBUTING.md](./CONTRIBUTING.md) | Worktree workflow, commit signing, hooks, and review rules. |
| [SECURITY.md](./SECURITY.md) | Vulnerability reporting process and security scope. |

---

## License and Author

Apache-2.0 License — Copyright 2026 Sarvex Jatasra (`sarvex.jatasra@gmail.com`). Zero CLA required. Permissive Cargo dependencies only ([LICENSE](./LICENSE)).

* **Community:** [CONDUCT.md](./CONDUCT.md) · [SUPPORT.md](./SUPPORT.md) · [GOVERNANCE.md](./GOVERNANCE.md) · [MAINTAINERS.md](./MAINTAINERS.md) · [CHANGELOG.md](./CHANGELOG.md).
* **Writing standard:** Version `0.0.1` · Active Scaffold · Simplified Technical English (`ASD-STE100 Issue 9`).
* **Presentation video, audio, and thesis deck (informational only):** Pre-revenue and pre-incorporation at `0.0.1`. Signed release [`pitch-v0.0.1-r5`](https://github.com/SharbhDev/sharbh/releases/tag/pitch-v0.0.1-r5) · Audio provenance: Kokoro-82M INT8 (Apache-2.0) local neural narration.

https://github.com/user-attachments/assets/2a4a2815-9c7b-4dc9-84e3-d514aa394561

<p align="center">
  <a href="https://sharbh.dev/assets/pitch/media/e6c770862c7c1d597bf72bff3560aee0c7462ed892a448ab8686f4f2d5f50e5d-sharbh-pitch.mp4"><strong>Watch 1080p Video (.mp4)</strong></a> &middot;
  <a href="https://sharbh.dev/assets/pitch/media/e0dff8329416279f8a1897751463cd28f692e37aa78b7cb9ad51c85080869ce1-sharbh-pitch.m4a">Listen Audio (.m4a)</a> &middot;
  <a href="https://sharbh.dev/assets/pitch/media/5b2476879917d1fc8ca918a0b954556b4528fdc51aea4d663723eb21867bcaa9-sharbh-pitch.opus">Listen Audio (.opus)</a> &middot;
  <a href="https://sharbh.dev/assets/pitch/media/a9dce047d506b00d11a0448f23cffbc004b9811a41da9e558de4e7d791436054-captions.vtt">Captions (.vtt)</a> &middot;
  <a href="https://github.com/SharbhDev/sharbh/releases/download/pitch-v0.0.1-r5/sharbh-pitch-0.0.1.pptx">PowerPoint (.pptx)</a> &middot;
  <a href="https://github.com/SharbhDev/sharbh/releases/download/pitch-v0.0.1-r5/sharbh-pitch-0.0.1.pdf">Tagged PDF (.pdf)</a> &middot;
  <a href="https://github.com/SharbhDev/sharbh/releases/download/pitch-v0.0.1-r5/SHA256SUMS">SHA256SUMS</a> &middot;
  <a href="https://sharbh.dev/investors/#labs">Interactive Web Deck</a>
</p>

<details>
<summary><strong>Preview all 10 slides (Register A SVGs)</strong></summary>

<p align="center"><picture><source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/SharbhDev/sharbh/main/pitch/assets/slide-01-light.svg" /><img alt="Slide 01 of 10" src="https://raw.githubusercontent.com/SharbhDev/sharbh/main/pitch/assets/slide-01.svg" width="720" /></picture></p>
<p align="center"><picture><source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/SharbhDev/sharbh/main/pitch/assets/slide-02-light.svg" /><img alt="Slide 02 of 10" src="https://raw.githubusercontent.com/SharbhDev/sharbh/main/pitch/assets/slide-02.svg" width="720" /></picture></p>
<p align="center"><picture><source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/SharbhDev/sharbh/main/pitch/assets/slide-03-light.svg" /><img alt="Slide 03 of 10" src="https://raw.githubusercontent.com/SharbhDev/sharbh/main/pitch/assets/slide-03.svg" width="720" /></picture></p>
<p align="center"><picture><source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/SharbhDev/sharbh/main/pitch/assets/slide-04-light.svg" /><img alt="Slide 04 of 10" src="https://raw.githubusercontent.com/SharbhDev/sharbh/main/pitch/assets/slide-04.svg" width="720" /></picture></p>
<p align="center"><picture><source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/SharbhDev/sharbh/main/pitch/assets/slide-05-light.svg" /><img alt="Slide 05 of 10" src="https://raw.githubusercontent.com/SharbhDev/sharbh/main/pitch/assets/slide-05.svg" width="720" /></picture></p>
<p align="center"><picture><source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/SharbhDev/sharbh/main/pitch/assets/slide-06-light.svg" /><img alt="Slide 06 of 10" src="https://raw.githubusercontent.com/SharbhDev/sharbh/main/pitch/assets/slide-06.svg" width="720" /></picture></p>
<p align="center"><picture><source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/SharbhDev/sharbh/main/pitch/assets/slide-07-light.svg" /><img alt="Slide 07 of 10" src="https://raw.githubusercontent.com/SharbhDev/sharbh/main/pitch/assets/slide-07.svg" width="720" /></picture></p>
<p align="center"><picture><source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/SharbhDev/sharbh/main/pitch/assets/slide-08-light.svg" /><img alt="Slide 08 of 10" src="https://raw.githubusercontent.com/SharbhDev/sharbh/main/pitch/assets/slide-08.svg" width="720" /></picture></p>
<p align="center"><picture><source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/SharbhDev/sharbh/main/pitch/assets/slide-09-light.svg" /><img alt="Slide 09 of 10" src="https://raw.githubusercontent.com/SharbhDev/sharbh/main/pitch/assets/slide-09.svg" width="720" /></picture></p>
<p align="center"><picture><source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/SharbhDev/sharbh/main/pitch/assets/slide-10-light.svg" /><img alt="Slide 10 of 10" src="https://raw.githubusercontent.com/SharbhDev/sharbh/main/pitch/assets/slide-10.svg" width="720" /></picture></p>

</details>
