# Prangri Research Sources and Upstream Watchlist

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Ledger
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-22
* **References:** [Dossiers Index](./README.md) | [Legacy GUI Audit](../design/gui.md)

This ledger tracks upstream URLs, license classifications, and verification dates for Prangri's 18 dossier toolkits plus watched adjacent projects.

## 1. Core Eighteen Dossier Sources (Verified 2026-12)

| Slug | Upstream Repository / Docs | License |
| :--- | :--- | :--- |
| `flutter` | https://github.com/flutter/flutter | `BSD-3-Clause` |
| `swiftui` | https://developer.apple.com/xcode/swiftui/ | Proprietary |
| `compose-multiplatform` | https://github.com/JetBrains/compose-multiplatform | `Apache-2.0` |
| `slint` | https://github.com/slint-ui/slint | GPLv3 / Royalty-free / Commercial (embedded) |
| `qt-qml` | https://github.com/qt/qtbase | GPL / LGPL / Commercial |
| `makepad` | https://github.com/makepad/makepad | `MIT OR Apache-2.0` (bundled `OFL-1.1` fonts) |
| `gpui` | https://github.com/zed-industries/zed (`crates/gpui`) | `Apache-2.0` (`cbindgen` build dep) |
| `gpui-kit` | https://github.com/longbridge/gpui-kit | `Apache-2.0` code (`CC BY 4.0` docs) |
| `xilem-masonry` | https://github.com/linebender/xilem | `Apache-2.0` |
| `iced` | https://github.com/iced-rs/iced | `MIT` |
| `floem` | https://github.com/lapce/floem | `MIT` |
| `rune` | https://github.com/anomalyco/rune | `MIT` |
| `lvgl` | https://github.com/lvgl/lvgl | `MIT` |
| `clay` | https://github.com/nicbarker/clay | `Zlib` |
| `dear-imgui` | https://github.com/ocornut/imgui | `MIT` |
| `egui` | https://github.com/emilk/egui | `MIT OR Apache-2.0` |
| `dioxus-blitz` | https://github.com/DioxusLabs/blitz | `MIT OR Apache-2.0` (`Stylo` `MPL-2.0` dep) |
| `libghostty` | https://github.com/ghostty-org/ghostty | `MIT` C ABI (proprietary icons excluded) |

## 2. Adjacent Watchlist (Not Yet Full Dossiers)

| Project | URL | Note |
| :--- | :--- | :--- |
| **Lynx (`ByteDance`)** | https://github.com/lynx-family/lynx | `Apache-2.0` dual-thread UI/logic runtime with Rust components; validates thread isolation, JS engine adds bloat. |
| **DVUI** | https://github.com/david-vanderson/dvui | `MIT` Zig immediate/retained hybrid GUI; useful low-footprint comparison. |
| **Vizia** | https://github.com/vizia/vizia | `MIT` Rust CSS-like GUI (`morphorm`, Skia / `skia-safe` renderer). |
| **Ribir** | https://github.com/RibirX/Ribir | `MIT` Rust reactive macro UI; heavy compile overhead. |
| **KAS** | https://github.com/kas-gui/kas | `Apache-2.0` Rust widget toolkit; small contributor base. |
| **Freya** | https://github.com/freya-rs/freya | `MIT` Dioxus + Skia desktop GUI; pulls C++ Skia binary weight. |
| **Ratatui** | https://github.com/ratatui/ratatui | `MIT` terminal UI used by Sharbh `srx-tui` (separate from Prangri graphical surfaces). |
