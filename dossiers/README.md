# Prangri Contemporary GUI Toolkit Dossiers

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Research Index
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-28
* **References:** [Sources & Watchlist](./sources.md) | [Prangri Vision](../design/prangri.md) | [GTM Strategy](../design/gtm.md) | [Legacy GUI Audit](../design/gui.md)

This directory catalogs **33 contemporary GUI toolkits and agentic UI protocols** that evolved through the same architectural patterns as **Prangri (`pn`)**: language/DSL co-evolution, flagship IDE/editor extraction, Misery-Floor embedded rendering, and agentic/SDUI protocols.

---

## 1. Canonical Verdict Summary

| Verdict | Count | Meaning for Prangri |
| :--- | ---: | :--- |
| **`Foundation`** | 5 | Selective permissive reuse, interim host, or clean-room architectural baseline (`gpui`, `gpui-kit`, `xilem-masonry`, `rune`, `libghostty`). |
| **`Supersede`** | 20 | Build clean-room pure-Rust / Shulni (`.sn`) replacement with lower footprint or stronger security boundaries. |
| **`Disqualified`** | 3 | Exclude from code, schema, or runtime linkage due to proprietary, GPL/LGPL, or mandatory embedded commercial terms (`swiftui`, `slint`, `qt-qml`). |
| **`Interop`** | 5 | Optional external targets invoked out-of-process only inside `srx` (`a2ui`, `json-render`, `mcp-apps`, `webmcp`, `ratatui` for `srx-tui`). |

---

## 2. Master Thirty-Three-Toolkit Comparison Matrix

| Toolkit | Lineage | License | Memory / Bundle Profile | Web Strategy | Canonical Verdict |
| :--- | :--- | :--- | :--- | :--- | :--- |
| [Flutter](./flutter/README.md) | A: Language+GUI | `BSD-3-Clause` | Heavy Dart + Impeller runtime | Large WASM / CanvasKit | `Supersede` |
| [SwiftUI](./swiftui/README.md) | A: Language+GUI | Proprietary (Apple) | OS-resident Apple framework | None (official) | `Disqualified` |
| [Compose Multiplatform](./compose-multiplatform/README.md) | A: Language+GUI | `Apache-2.0` | JVM / Skiko / Skia footprint | Kotlin/WASM + Skia | `Supersede` |
| [Slint](./slint/README.md) | A: Language+GUI | GPLv3 / Commercial (embedded) | `< 300 KiB` MCU *(Vendor measured)* | `wasm32` canvas | `Disqualified` |
| [Qt / QML](./qt-qml/README.md) | A: Language+GUI | GPL / LGPL / Commercial | Heavy C++ + JS engine | Large Qt WASM | `Disqualified` |
| [Makepad](./makepad/README.md) | A: Language+GUI | `MIT OR Apache-2.0` (`OFL-1.1` fonts) | GPU SDF shader stack | WebGL / WASM | `Supersede` |
| [Ribir](./ribir/README.md) | A: Language+GUI | `MIT` (`wgpu` / proc-macros) | Heavy proc-macro + `wgpu` | `wasm32` / `wgpu` | `Supersede` |
| [WaterUI](./waterui/README.md) | A: Language+GUI | `Apache-2.0 OR MIT` | Early lightweight reactive | Early / Planned | `Supersede` |
| [BloodHeroUI](./blood-heroui/README.md) | A: Language+GUI | `Apache-2.0` (`OFL-1.1` excluded) | Desktop Blood `pkg/ui` (`74` controls) | None | `Supersede` |
| [Lynx](./lynx/README.md) | A: Language+GUI | `Apache-2.0` (`PrimJS`/`QuickJS` JS VM) | Dual-thread UI + JS runtime | Custom elements / Shadow DOM | `Supersede` |
| [GPUI](./gpui/README.md) | B: IDE-Driven | `Apache-2.0` (`cbindgen` build dep) | `176–234 MiB` desktop *(Measured)* | ~`23 MB` WASM *(Reported)* | `Foundation` |
| [GPUI Kit](./gpui-kit/README.md) | B: IDE-Driven | `Apache-2.0` code (`CC BY 4.0` docs) | `gpui` desktop widget layer | Inherits `gpui` WASM | `Foundation` |
| [Xilem / Masonry](./xilem-masonry/README.md) | B: IDE-Driven | `Apache-2.0` (`Unicode-3.0` ICU4X) | Pre-1.0 modular Sparse Strips | `wasm32` / WebGL2 | `Foundation` |
| [Iced](./iced/README.md) | B: IDE-Driven | `MIT` (`Unicode-3.0` text) | Moderate Elm clone + `wgpu` | `wasm32` / `tiny-skia` | `Supersede` |
| [Floem](./floem/README.md) | B: IDE-Driven | `MIT` (`Unicode-3.0` text) | Reactive signals + `taffy` | Partial | `Supersede` |
| [Rune](./rune/README.md) | B: IDE-Driven | `MIT` (git-pinned) | ADE `cpu-boot`, heavy LTO | `wasm32` | `Foundation` |
| [Vizia](./vizia/README.md) | B: IDE-Driven | `MIT` (Skia / `femtovg`) | Reactive lenses + CSS subset | Limited | `Supersede` |
| [Freya](./freya/README.md) | B: IDE-Driven | `MIT` (C++ `skia-safe`) | Dioxus hooks + Skia | None / Limited | `Supersede` |
| [KAS](./kas/README.md) | B: IDE-Driven | `Apache-2.0` (Rust) | Stateful `wgpu` + `kas-text` | None | `Supersede` |
| [LVGL 9](./lvgl/README.md) | C: Misery-Floor | `MIT` (C) | `64–512 KiB` MCU *(Vendor measured)* | Emscripten demo | `Supersede` |
| [Clay](./clay/README.md) | C: Misery-Floor | `Zlib` (C99) | Zero-alloc arena layout | `wasm32` tiny | `Supersede` |
| [Dear ImGui](./dear-imgui/README.md) | C: Misery-Floor | `MIT` (C++) | Lean immediate-mode vertex buffer | Emscripten WebGL | `Supersede` |
| [egui](./egui/README.md) | C: Misery-Floor | `MIT OR Apache-2.0` | Per-frame redraw fails `0 Hz` | `wasm32` / `wgpu` | `Supersede` |
| [Dioxus / Blitz](./dioxus-blitz/README.md) | C: Misery-Floor | `MIT OR Apache-2.0` (`MPL-2.0` Stylo) | Native HTML/CSS + `taffy` | Native DOM | `Supersede` |
| [libghostty](./libghostty/README.md) | C: Misery-Floor | `MIT` (icons excluded) | Zero-libc VT C ABI core | Zig WASM core only | `Foundation` |
| [DVUI](./dvui/README.md) | C: Misery-Floor | `MIT` (Zig) | Hybrid immediate/retained binary | `wasm32` / Emscripten | `Supersede` |
| [Ratatui](./ratatui/README.md) | C: Misery-Floor | `MIT` (Rust) | Cell-grid `srx-tui` (`< 30 MiB` `Target`) | External WASM TTY | `Interop` |
| [A2UI](./a2ui/README.md) | D: Agentic / SDUI | `Apache-2.0` | JSONL stream protocol (no core parser) | React / Angular / Lit | `Interop` |
| [json-render](./json-render/README.md) | D: Agentic / SDUI | `Apache-2.0` | RFC 6902 patch stream (out-of-process) | React / TypeScript | `Interop` |
| [Hashbrown](./hashbrown/README.md) | D: Agentic / SDUI | `MIT` (`quickjs-emscripten`) | Embedded QuickJS WASM VM | React / Angular + WASM | `Supersede` |
| [DivKit](./divkit/README.md) | D: Agentic / SDUI | `Apache-2.0` | SDUI JSON + expr engine + timers | Native Web SDK | `Supersede` |
| [MCP Apps](./mcp-apps/README.md) | D: Agentic / SDUI | `Apache-2.0` / legacy `MIT` | Sandboxed iframe + WebView | `ui://` iframe + CSP | `Interop` |
| [W3C WebMCP](./webmcp/README.md) | D: Agentic / SDUI | W3C Software & Doc / `MIT` | Draft browser session API | `navigator.modelContext` | `Interop` |

---

## 3. Evolutionary Lineages

* **Lineage A — Language / DSL + GUI Co-Evolution (10):** Shows how pairing state, layout, and compiler IR beats bolted-on frameworks, and exposes licensing and JS-VM traps Prangri avoids.
* **Lineage B — Flagship IDE / Desktop-Driven Rust Toolkits (9):** Grounds Prangri's `120 Hz` desktop targets, reusable docking/table widgets, reactive signal graphs, Sparse Strips fallback, and `StranglerSeam` graduation benchmark against `gpui`.
* **Lineage C — Misery-Floor & Multi-Surface Toolkits (8):** Validates zero-alloc arena layout (`Clay`), `RGB565` dirty-span rendering (`LVGL`), zero-libc C ABI VT isolation (`libghostty`), and separate TTY fallback (`Ratatui`), while cautioning against immediate-mode redraw waste (`egui`, `Dear ImGui`, `DVUI`) or `MPL-2.0` CSS engines (`Blitz`).
* **Lineage D — Agentic & Generative UI Protocols / SDUI Runtimes (6):** Keeps external wire protocols (`A2UI`, `json-render`, `MCP Apps`, `W3C WebMCP`) out-of-process in `srx` and rejects embedded JS/expression runtimes (`Hashbrown`, `DivKit`) inside `pn-core`.

Every dossier follows the same template: surface audit, `## How Prangri Surpasses or Uses This`, and all six analytical frameworks (`SWOT Analysis`, `STRIDE Threat Model`, `Competitive Positioning and TCO`, `Jobs-to-be-Done, Personas, and Switching Costs`, `Failure-Mode and Effects Analysis (FMEA)`, and `Go-to-Market (GTM) Strategy`).
