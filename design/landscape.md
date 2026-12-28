# Prangri Competitive Landscape Matrix

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Synthesis
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-28
* **References:** [Dossiers Index](../dossiers/README.md) | [Sources & Watchlist](../dossiers/sources.md) | [GTM Strategy](./gtm.md) | [Prangri Vision](./prangri.md)

This matrix synthesizes all **33 contemporary GUI toolkit and agentic UI dossiers** (zero pending watchlist projects) into one six-surface comparison for **Prangri (`pn`)**.

## 1. Verdict Breakdown

| Verdict | Count | Cohort |
| :--- | ---: | :--- |
| **`Foundation`** | 5 | `gpui`, `gpui-kit`, `xilem-masonry`, `rune`, `libghostty` |
| **`Supersede`** | 20 | `flutter`, `compose-multiplatform`, `makepad`, `ribir`, `waterui`, `blood-heroui`, `lynx`, `iced`, `floem`, `vizia`, `freya`, `kas`, `lvgl`, `clay`, `dear-imgui`, `egui`, `dioxus-blitz`, `dvui`, `hashbrown`, `divkit` |
| **`Disqualified`** | 3 | `swiftui`, `slint`, `qt-qml` |
| **`Interop`** | 5 | `a2ui`, `json-render`, `mcp-apps`, `webmcp`, `ratatui` (invoked out-of-process only inside `srx`) |

## 2. Six-Surface Capability Matrix

Cells show where each rival fits or breaks down against Prangri's six-surface baseline (`Desktop`, `Web`, `Mobile`, `Tablet`, `TV`, `512 MiB SBC`).

| Toolkit | Verdict | License | Desktop | Web (`<= 2 MiB`) | Mobile / Tablet | TV (`10-foot`) | `512 MiB` SBC |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| [Flutter](../dossiers/flutter/README.md) | `Supersede` | `BSD-3-Clause` | Heavy runtime | Large WASM | Strong | Supported | Too heavy |
| [SwiftUI](../dossiers/swiftui/README.md) | `Disqualified` | Proprietary | Apple only | None | Apple only | Apple TV | Unsupported |
| [Compose MP](../dossiers/compose-multiplatform/README.md) | `Supersede` | `Apache-2.0` | JVM / Skia | Heavy WASM | Strong | Limited | Too heavy |
| [Slint](../dossiers/slint/README.md) | `Disqualified` | GPLv3 / Comm. | Good | WASM canvas | Partial | Possible | Fee trap |
| [Qt / QML](../dossiers/qt-qml/README.md) | `Disqualified` | GPL / LGPL / Comm. | Heavy C++ | Large WASM | Supported | Supported | License risk |
| [Makepad](../dossiers/makepad/README.md) | `Supersede` | `MIT OR Apache-2.0` | Fast GPU | WebGL/WASM | Experimental | Limited | GPU required |
| [Ribir](../dossiers/ribir/README.md) | `Supersede` | `MIT` | Heavy proc-macro | `wasm32` / `wgpu` | Limited | No | Heavy `wgpu` |
| [WaterUI](../dossiers/waterui/README.md) | `Supersede` | `Apache-2.0 OR MIT` | Early reactive | Early / planned | Planned | No | Unproven |
| [BloodHeroUI](../dossiers/blood-heroui/README.md) | `Supersede` | `Apache-2.0` (`OFL-1.1` excl.) | Blood `pkg/ui` | None | None | None | None |
| [Lynx](../dossiers/lynx/README.md) | `Supersede` | `Apache-2.0` (JS VM) | Limited | Shadow DOM | Strong | None | JS VM bloat |
| [GPUI](../dossiers/gpui/README.md) | `Foundation` | `Apache-2.0` | `176–234 MiB` | `~23 MB` WASM | No | No | No |
| [GPUI Kit](../dossiers/gpui-kit/README.md) | `Foundation` | `Apache-2.0` | `gpui` layer | `~23 MB` WASM | No | No | No |
| [Xilem / Masonry](../dossiers/xilem-masonry/README.md) | `Foundation` | `Apache-2.0` | Pre-1.0 | WebGL2 | Planned | Limited | Pre-1.0 |
| [Iced](../dossiers/iced/README.md) | `Supersede` | `MIT` | Good | `wgpu`/CPU | Limited | Limited | Heavy deps |
| [Floem](../dossiers/floem/README.md) | `Supersede` | `MIT` | Reactive | Partial | Limited | No | Heavy deps |
| [Rune](../dossiers/rune/README.md) | `Foundation` | `MIT` | ADE focus | WASM | No | No | Heavy LTO |
| [Vizia](../dossiers/vizia/README.md) | `Supersede` | `MIT` | Skia / `femtovg` | Limited | No | No | Heavy deps |
| [Freya](../dossiers/freya/README.md) | `Supersede` | `MIT` | C++ `skia-safe` | Limited | No | No | Too heavy |
| [KAS](../dossiers/kas/README.md) | `Supersede` | `Apache-2.0` | `wgpu` widgets | None | No | No | `wgpu` dep |
| [LVGL 9](../dossiers/lvgl/README.md) | `Supersede` | `MIT` (C) | Rare | Emscripten | Rare | Possible | Strong MCU |
| [Clay](../dossiers/clay/README.md) | `Supersede` | `Zlib` (C99) | Layout only | Tiny | Layout only | Layout only | Tiny arenas |
| [Dear ImGui](../dossiers/dear-imgui/README.md) | `Supersede` | `MIT` (C++) | Tooling | Emscripten | Rare | No | Continuous draw |
| [egui](../dossiers/egui/README.md) | `Supersede` | `MIT OR Apache-2.0` | Tooling | `wgpu` WASM | Rare | No | Fails `0 Hz` |
| [Dioxus / Blitz](../dossiers/dioxus-blitz/README.md) | `Supersede` | `MIT OR Apache-2.0` | HTML/CSS | Native DOM | Supported | Limited | `Stylo` `MPL-2.0` |
| [libghostty](../dossiers/libghostty/README.md) | `Foundation` | `MIT` (no icons) | Native VT | Zig WASM core | No | No | VT core only |
| [DVUI](../dossiers/dvui/README.md) | `Supersede` | `MIT` (Zig) | Hybrid SDL/SW | `wasm32` | Limited | No | No KMS policy |
| [Ratatui](../dossiers/ratatui/README.md) | `Interop` | `MIT` (Rust) | TTY (`srx-tui`) | External TTY | SSH only | No | TTY / serial |
| [A2UI](../dossiers/a2ui/README.md) | `Interop` | `Apache-2.0` | External host | React / Lit | External host | No | Parser churn |
| [json-render](../dossiers/json-render/README.md) | `Interop` | `Apache-2.0` | No native host | React / TS | Web wrapper | No | RFC 6902 DoS |
| [Hashbrown](../dossiers/hashbrown/README.md) | `Supersede` | `MIT` (QuickJS) | Browser only | QuickJS WASM | Browser only | No | JS VM too heavy |
| [DivKit](../dossiers/divkit/README.md) | `Supersede` | `Apache-2.0` | No native host | Native Web SDK | Strong | Limited | Expr + timers |
| [MCP Apps](../dossiers/mcp-apps/README.md) | `Interop` | `Apache-2.0` / `MIT` | WebView only | `ui://` iframe | WebView only | No | WebView bloat |
| [W3C WebMCP](../dossiers/webmcp/README.md) | `Interop` | W3C / `MIT` | Browser only | `modelContext` | Planned | No | Browser only |

## 3. Strategic Positioning Map

```mermaid
flowchart LR
    A["Desktop IDE Heavyweights"] --> D["Prangri (Apache-2.0, 0 Hz)"]
    B["Embedded Fee / LGPL Traps"] --> D
    C["Tiny C99 Arena Layouts"] --> D
    F["Agentic Protocols (srx)"] --> D
    D --> E["6 Surfaces: Desktop to SBC"]
```

## 4. Adjacent Watchlist Summary

All four prior watchlist projects (`Lynx`, `DVUI`, `KAS`, `Ratatui`) graduated to full six-framework dossiers on 2026-12-28 (see [dossiers/sources.md](../dossiers/sources.md)). Zero pending watchlist entries remain.

## 5. Key Takeaways for Prangri

1. No single toolkit satisfies `Apache-2.0` zero-fee licensing, `0 Hz` dormant idle, `512 MiB` SBC KMS/DRM, and `<= 2.0 MiB` Web bundles together.
2. `GPUI` validates Rust `120 Hz` ADE viability and serves as Sharbh's Track A interim host and `W1`–`W4` benchmark floor.
3. `Clay` and `LVGL 9` validate flat arena layout and dirty-span `RGB565` rendering without dynamic heap churn.
4. `Slint` and `Qt/QML` expose the embedded commercial royalty and copyleft friction that Prangri avoids permanently (`P-01`).
5. External agentic wire protocols (`A2UI`, `json-render`, `MCP Apps`, `W3C WebMCP`) stay out-of-process in `srx` (`Interop`), while embedded JS and expression runtimes (`Hashbrown`, `DivKit`) are superseded to keep `PN-AF-009` zero-JS core and `0 Hz` idle (`PN-AF-007`).
