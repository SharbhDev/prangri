# Sharbh GUI Engine and Rust Stack Audit

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.0.1`
* **Status:** Superseded by [renderer.md](./renderer.md)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [ADR-0001 UI Framework](https://github.com/SharbhDev/sharbh/blob/main/adr/0001-ui.md) | [Master Architecture](https://github.com/SharbhDev/sharbh/blob/main/design/architecture.md) | [Release Roadmap](https://github.com/SharbhDev/sharbh/blob/main/design/roadmap.md) | [Design Index](https://github.com/SharbhDev/sharbh/blob/main/dossiers/README.md) | [Iconography Standard](https://github.com/SharbhDev/sharbh/blob/main/brand/ICONOGRAPHY.md) | [Surfaces Feature Spec](https://github.com/SharbhDev/sharbh/blob/main/features/surfaces.md) | [Surfaces Crate Spec](https://github.com/SharbhDev/sharbh/blob/main/specs/surfaces.md) | [Workspace Rules](https://github.com/SharbhDev/sharbh/blob/main/AGENTS.md)

---

## Reviewer Status

Seven fresh-context Goldfish reviewers audited the anchored hypothesis in parallel. The `egm-synthesizer` sandbox lacked subagent-spawn tools, so the parent session dispatched all seven reviewers directly.

| Reviewer Lens | Scope | Status | Primary Finding |
| :--- | :--- | :--- | :--- |
| `egm-zoom-out` | YAGNI and build-vs-buy discipline | Complete | Reject upfront `srx-gui` build; keep `ADR-0001` until Checkpoint `0D` proves a blocker. |
| `egm-design` | Architecture, memory, VRAM, and economics | Complete | An ADE is mostly quads and text; compute-shader `vello` strains unified memory and `srx-web`. |
| `egm-comprehension` | UX, text, IME, accessibility, and TV ergonomics | Complete | Define `srx-gui` vs `srx-kit` boundaries, 1x-DPI legibility, CJK IME, and Web ARIA. |
| `egm-implementation-readiness` | Build times, telemetry, fallback, and benchmarks | Complete | Isolate benchmark workspaces, add `cpu-boot` tier, and track `W1`–`W5` pass gates. |
| `egm-inventive-catalyst` | TRIZ contradictions and inventive transforms | Complete | Use closed `SrxDisplayList`, pull-based viewport, Strangler Seam, and two-module Web split. |
| `egm-structural` | STE-100, verdicts, Mermaid, and `srx-docgen` | Complete | Split verdict columns, retire `sharbh-gpu`, avoid unknown sync markers, and guard Mermaid. |
| `egm-codebase-details` | Exact file contradictions and license traps | Complete | Document 5 transitive traps, `deny.toml` drift, `parley` drift, and `44`-crate accounting. |

---

## 1. Scope, Surfaces, and Terminology

### 1.1 In-Scope and Out-of-Scope Surfaces

This brainstorm audits 29 Rust GUI libraries and modular foundation stacks. It tests whether Sharbh should adopt an existing crate or evolve a clean-room `srx-gui` engine.

* **In-scope surfaces:**
  * Desktop (`srx-ui`): macOS (Metal), Linux (Vulkan and CPU fallback), and Windows (DirectX).
  * Web (`srx-web`): `wasm32` thin browser client with `<= 2.0 MiB` gzip initial core.
  * TV Kiosk (`srx-kit::tv`): Read-only 10-foot wallboard (`1080p`/`4K`, `<= 2 Hz`, `5%` overscan).
* **Out-of-scope surfaces (kept separate):**
  * Native mobile and tablet shells (`srx-mobile`, `libsrx_mobile.{a,so}` with C-ABI shims).
  * Terminal client (`srx-tui`, `ratatui 0.30.x`, `< 30 MB` RSS for SSH and headless hosts).

### 1.2 GUI Technical Names (TN) and Glossary

The terms below are declared Technical Names (`TN`) for ASD-STE100 Issue 9 compliance in this document. Mirror approved entries into `.srx/ste-glossary.toml` (and Section 20 of [landscape.md](https://github.com/SharbhDev/sharbh/blob/main/design/landscape.md)) during the next glossary sync.

| Technical Name (`TN`) | Definition |
| :--- | :--- |
| `ADE` | Agentic Development Environment: local-first editor, terminal, orchestrator, and verification workbench. |
| `SceneIR` | Backend-neutral intermediate representation of layout boxes, layers, and draw primitives. |
| `SrxDisplayList` | Closed set of 8–12 flat ADE draw primitives (glyph slab, SDF rect, border, clip, run, atlas quad). |
| `GlyphGrid` | Instanced cell-grid renderer for monospace PTY and code editor viewports. |
| `RenderBackend` | Internal trait that lowers `SrxDisplayList` to Metal, DirectX, Vulkan, WebGPU, Canvas2D, or CPU. |
| `SrxHostBackend` | Thin OS host trait for windowing, IME, clipboard, `AccessKit`, and frame presentation. |
| `DamageRect` | Axis-aligned viewport region marked dirty for partial-damage redraw. |
| `AccessKit` | Cross-platform Rust accessibility tree bridging to `NSAccessibility`, `AT-SPI`, and Windows `UIA`. |
| `WebGPU` | Browser GPU API targeted by optional lazy-loaded `srx-web-gpu.wasm` islands. |
| `Canvas2D` | Browser 2D canvas API used by `srx-web-core.wasm` for PTY and editor fallback. |
| `Lavapipe` | Mesa CPU-emulated Vulkan software driver used on headless Linux hosts. |
| `SparseStrips` | Linebender CPU/GPU 2D rasterizer design shared by `vello_hybrid` and `vello_cpu`. |
| `HeightIndex` | Auxiliary row-height structure in `srx-editor` for folds, wraps, and inline diff widgets. |
| `PackedViewportFrameV1` | Zero-copy `#[repr(C)]` shared-memory PTY viewport frame mapped `PROT_READ`. |
| `RenderGuard` | `srx-kit` regression guard that asserts dirty-pane counts and zero dormant redraws. |
| `OverlayDispatcher` | `srx-kit` modal focus stack with LIFO `Esc` handling and WebView occlusion tracking. |
| `UiStateStore` | Persisted logical layout store (`ui-state.v1.json`) decoupled from engine widget IDs. |
| `StranglerSeam` | Trait boundary that lets Sharbh ship on an interim host while testing a replacement. |

---

## 2. Hard Acceptance Gates and License Boundary

### 2.1 Tier-0 License and Supply-Chain Gates

Every candidate library must pass all Tier-0 rules before benchmark work begins. Rules derive from [AGENTS.md](https://github.com/SharbhDev/sharbh/blob/main/AGENTS.md) Section 1 and `deny.toml`.

* **Allowed SPDX licenses:** `MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Unlicense`, `CC0-1.0`, and `Apache-2.0 WITH LLVM-exception`.
* **Scoped data-table license:** `Unicode-3.0` is allowed only for transitive data-table crates with `NOTICE` attribution.
* **Scoped certificate exception:** `CDLA-Permissive-2.0` is scoped strictly to `webpki-roots >= 0.26.11` via `iroh` or `rustls-platform-verifier`.
* **Banned licenses:** `GPL`, `AGPL`, `LGPL`, `MPL-2.0`, `EPL`, `BSD-4-Clause`, `OFL-1.1` bundled fonts, `Ubuntu-Font-1.0`, `BSL-1.1`, `FSL`, `SUL-1.0`, and non-OSI royalty-free dual licenses.
* **Source and supply-chain rule:** `unknown-git = "deny"` blocks unpinned or git-only primary dependencies unless vendored under an explicit exception.
* **Dynamic-link rule (Linux):** `ldd` must report zero `libwebkit*`, `libgtk*`, or `libssl*` dependencies, with `GLIBC <= 2.35`.
* **Memory-safety rule:** Core IR, signal, layout, and headless model crates enforce Edition 2024 `#![forbid(unsafe_code)]`. Isolate OS windowing, `raw-window-handle`, and `PROT_READ` SHM code inside a dedicated `#![deny(unsafe_code)]` platform leaf.

### 2.2 Desktop, Web, TV, Text, and Build Gates

| Gate Category | Requirement | Anchor |
| :--- | :--- | :--- |
| Desktop idle memory | `<= 180 MiB` PSS (`<= 250 MiB` `VmRSS` at `1440p`; `+60 MiB` at `4K`) | [specs/surfaces.md](https://github.com/SharbhDev/sharbh/blob/main/specs/surfaces.md) |
| Desktop active memory | `<= 320 MiB` PSS during concurrent PTY flood and diff scroll | [specs/surfaces.md](https://github.com/SharbhDev/sharbh/blob/main/specs/surfaces.md) |
| Frame pacing | `120 Hz` interactive (`<= 8.33 ms`), `0 Hz` dormant, `< 0.5%` idle CPU | `VER-SURF-28` |
| Partial damage | Keystroke paints edited pane and status line only; zero untouched repaints | `RenderGuard` |
| Software fallback | Linux headless CPU path with `<= 5 MiB` leak slope per `1,000` frames | `VER-SURF-30` |
| Web bundle size | `<= 2.0 MiB` gzip initial core; `< 8.0 MiB` total CI ceiling with lazy shards | `VER-SURF-42` |
| Web GPU failover | `GPUDevice.lost` twice swaps to `Canvas2D` in `<= 1.5 s` with session intact | `VER-SURF-44` |
| TV kiosk | `<= 2 Hz` redraws, `5%` overscan inset, OLED pixel shift, Tarjan SCC focus, `72 h` soak | `VER-SURF-49`, `50` |
| Text and IME | CJK `preedit` without `BufferRev` mutation, Vim Normal IME off, BiDi, ZWJ, 1x-DPI legibility | `VER-SURF-36` |
| Accessibility | `AccessKit` tree with `0 ms` interactive flush and `10–15 Hz` stream coalescing | `INV-SURF-12` |
| Build performance | `<= 5 s` incremental debug rebuild, `< 10 min` release LTO, `< 6 GB` peak RAM | [adr/0001-ui.md](https://github.com/SharbhDev/sharbh/blob/main/adr/0001-ui.md) |

---

## 3. Exhaustive Audit of 29 Rust GUI Libraries and Foundation Stacks

Each row carries two separate classifications per [AGENTS.md](https://github.com/SharbhDev/sharbh/blob/main/AGENTS.md) Section 2:

* **`Canonical Verdict`:** Exactly one of `Supersede`, `Foundation`, `Interop`, or `Disqualified`.
* **`GUI Disposition`:** Exactly one of `Adopt-Candidate`, `Foundation-Layer`, `Clean-Room-Reference`, or `Rejected`.

### 3.1 Master Comparison Matrix (29 Libraries Across Tiers A–D)

| # | Library / Stack | Tier | License (Direct and Transitive) | Targets (Desktop / Web / CPU / TV) | Layout / Text / A11y | Canonical Verdict | GUI Disposition | Primary Strength or Blocker |
| :-: | :--- | :---: | :--- | :--- | :--- | :--- | :--- | :--- |
| 1 | `gpui` (`0.3.x`, Zed) | A | `Apache-2.0` (`cbindgen` `MPL-2.0` build dep needs patch) | Mac, Lin, Win / ~23 MB WASM / `Lavapipe` only / Kiosk | Custom Flex / OS native + `CosmicText` / Built-in `AccessKit` | `Foundation` | `Adopt-Candidate` | Proven `120 Hz` editor speed (`176–234 MiB`); fails `<= 2 MB` Web and lacks pure-CPU fallback. |
| 2 | `xilem` + `masonry` (`0.5.0`) | A | `Apache-2.0` (`Unicode-3.0` ICU4X via `parley`) | Mac, Lin, Win / `wasm32` / `vello_cpu` / Kiosk | Custom Flex-Grid / `parley` / `AccessKit` | `Foundation` | `Adopt-Candidate` | Aligns with Linebender stack; pre-1.0 churn and no proven instanced PTY `GlyphGrid`. |
| 3 | `iced` (`0.14+`, COSMIC) | A | `MIT` (`Unicode-3.0` via `cosmic-text`) | Mac, Lin, Win / `wasm32` / `tiny-skia` / Kiosk | Flex + tables / `cosmic-text` / Evolving `AccessKit` | `Supersede` | `Clean-Room-Reference` | Mature desktop apps and `tiny-skia` fallback; Elm message clone cost and `wgpu` version skew. |
| 4 | `floem` (`lapce/floem`) | A | `MIT` (`Unicode-3.0` via `cosmic-text`) | Mac, Lin, Win / Partial / `tiny-skia` / Weak | `taffy` / `cosmic-text` / Basic `AccessKit` | `Supersede` | `Clean-Room-Reference` | Clean reactive signals from Lapce; smaller team, Lapce maintenance mode, weak Web/TV parity. |
| 5 | `rune` (`anomalyco/rune`) | A | `MIT` (git-pinned, fails `unknown-git`) | Mac, Lin, Win / `wasm32` / `cpu-boot` / Kiosk | `rune-taffy` / `rune-text` / `a11y-tree` + `rune-drive` | `Foundation` | `Clean-Room-Reference` | Strong ADE features (`cpu-boot`, partial damage); 25–60 min / 10 GB fat-LTO and git-only. |
| 6 | `makepad` | A | `MIT OR Apache-2.0` (bundles `OFL-1.1` fonts) | Mac, Lin, Win / `wasm32` / No / Partial | Custom DSL / Custom SDF / Weak `AccessKit` and IME | `Supersede` | `Rejected` | Fast SDF shaders and live studio; bespoke lock-in, bundled `OFL-1.1` fonts, weak screen readers. |
| 7 | `ribir` | A | `MIT` (`wgpu` + `winit`) | Mac, Lin, Win / Partial / No / No | Custom / `lyon` + custom / Early `AccessKit` | `Supersede` | `Rejected` | Expressive macro widget tree; heavy macro compile cost and unverified 100k-line editor speed. |
| 8 | `vizia` | A | `MIT` | Mac, Lin, Win / Partial / No / No | `morphorm` / `cosmic-text` / `AccessKit` | `Supersede` | `Rejected` | Clean CSS-like rules; slower release pace and `femtovg` OpenGL legacy. |
| 9 | `kas` | A | `Apache-2.0` | Mac, Lin, Win / No / No / No | Trait solver / Custom / Partial `AccessKit` | `Supersede` | `Rejected` | Clean Rust widget separation; small contributor pool and no WebGPU or CPU sparse-strip path. |
| 10 | `cushy` (`kludgine`) | A | `MIT OR Apache-2.0` | Mac, Lin, Win / No / No / No | Custom / `cosmic-text` / Early | `Supersede` | `Rejected` | Pure-Rust reactive `wgpu` API; experimental maturity and no ADE validation. |
| 11 | `egui` / `eframe` | B | `MIT OR Apache-2.0` (`default_fonts` pulls `Ubuntu` + `OFL-1.1`) | Mac, Lin, Win / `wasm32` / Partial / Weak | Immediate / Simple / `AccessKit` | `Supersede` | `Rejected` | Fast dev tools; per-frame retesselation, weak CJK IME and BiDi, canvas-only Web. |
| 12 | `bevy_ui` | B | `MIT OR Apache-2.0` | Mac, Lin, Win / `wasm32` / No / No | `taffy` / `cosmic-text` / `AccessKit` | `Supersede` | `Rejected` | Strong ECS; full 3D engine RSS, compile time, and continuous loop break idle budgets. |
| 13 | `imgui-rs` | B | `MIT OR Apache-2.0` (C++ core `MIT`) | Mac, Lin, Win / No / No / No | Immediate / Basic / None | `Disqualified` | `Rejected` | Debug overlays only; C++ FFI, no `AccessKit`, poor CJK and HiDPI support. |
| 14 | `freya` (`skia-safe`) | C | `MIT` + C++ Skia (`FreeType`, `IJG`, `Zlib`) | Mac, Lin, Win / No / Skia CPU / No | `torin` / Skia / `AccessKit` | `Supersede` | `Rejected` | Rich vector widgets; heavy C++ prebuilt Skia tax, offline build breaks, codec license risk. |
| 15 | `dioxus` + `blitz` | C | `MIT OR Apache-2.0` (`stylo` is `MPL-2.0`) | Mac, Lin, Win / WASM / No / No | `taffy` + `stylo` / `parley` / Partial | `Disqualified` | `Rejected` | Clean `rsx!`; `blitz` pulls banned `MPL-2.0` `stylo`, desktop WebView breaks `INV-GUI-05`. |
| 16 | `slint` | C | `GPL-3.0-only` / Royalty-Free / Commercial | Mac, Lin, Win / `wasm32` / SW / Embedded | DSL / Skia + SW / `AccessKit` | `Disqualified` | `Rejected` | Polished embedded DSL; fails allowlist (`GPL` / attribution / paid kiosk license). |
| 17 | `waterui` | C | `MIT` | Mac, Lin, Win / Partial / N/A / No | Native OS controls / OS native / OS native | `Supersede` | `Rejected` | Native look; early maturity, weak fit for `120 Hz` GPU PTY, diff, and Mermaid panes. |
| 18 | `warpui` / `warpui_core` | C | `MIT` split inside `AGPL-3.0` monorepo | Mac, Lin, Win / Partial / No / No | Custom / Custom / Partial | `Supersede` | `Clean-Room-Reference` | Proves Rust GPU terminal UI ideas; `AGPL-3.0` repo proximity and `unknown-git` block reuse. |
| 19 | `tauri` (`wry` + `tao`) | D | `MIT OR Apache-2.0` + `LGPL-2.1` `WebKitGTK` | Mac, Lin, Win / N/A / No / No | HTML/CSS / Browser / Browser | `Disqualified` | `Rejected` | Banned in `srx-ui` by [specs/surfaces.md](https://github.com/SharbhDev/sharbh/blob/main/specs/surfaces.md); Wayland issues and `LGPL` link. |
| 20 | `gtk4-rs` + `relm4` | D | `MIT OR Apache-2.0` + `LGPL-2.1+` `GTK4` | Lin-first / No / Cairo / Yes | GTK / Pango / AT-SPI | `Disqualified` | `Rejected` | Fails `ldd` zero `libgtk*` check and `AGENTS.md` `LGPL` ban; weak Mac/Win UX. |
| 21 | `fltk-rs` | D | `MIT` + `LGPL-2.0` (FLTK static exception) | Mac, Lin, Win / No / CPU / No | Basic / Basic / Weak | `Disqualified` | `Rejected` | `LGPL`-family C++ toolkit; non-GPU, weak HiDPI, CJK IME, and `AccessKit`. |
| 22 | `cxx-qt` / `qmetaobject` | D | `MIT OR Apache-2.0` + `LGPL-3.0`/`GPL-3.0` Qt | Mac, Lin, Win / Partial / SW / Yes | QML / Qt / Qt A11y | `Disqualified` | `Rejected` | Fails `LGPL`/`GPL`/commercial Qt dependency rule and C++ build complexity. |
| 23 | `azul` / `webrender` | D | `MIT` + `MPL-2.0` `webrender` | Mac, Lin, Win / No / No / No | CSS / WebRender / Weak | `Disqualified` | `Rejected` | `webrender` pulls banned `MPL-2.0`; stalled maintenance momentum. |
| 24 | `leptos` | D | `MIT` | Web (`wasm32`) only | Browser DOM/CSS / Browser / Native ARIA | `Foundation` | `Adopt-Candidate` | Fine-grained signals, tiny DOM core (`< 300 KiB` gzip); top choice for `srx-web` chrome. |
| 25 | `sycamore` | D | `MIT` | Web (`wasm32`) only | Browser DOM/CSS / Browser / Native ARIA | `Foundation` | `Clean-Room-Reference` | Lightweight reactive WASM DOM signals; smaller ecosystem than `leptos`. |
| 26 | `yew` | D | `MIT OR Apache-2.0` | Web (`wasm32`) only | VDOM / Browser / Native ARIA | `Supersede` | `Rejected` | Mature Web crate; VDOM diff overhead and larger WASM footprint than `leptos`. |
| 27 | `druid` | D | `Apache-2.0` | Archived | Old Data lens / Piet / Partial | `Disqualified` | `Rejected` | Archived upstream; superseded by Linebender `xilem` and `masonry`. |
| 28 | `orbtk` / `conrod` | D | `MIT OR Apache-2.0` | Archived | Legacy / Legacy / None | `Disqualified` | `Rejected` | Archived or unmaintained upstream per [AGENTS.md](https://github.com/SharbhDev/sharbh/blob/main/AGENTS.md) Section 2. |
| 29 | `ratatui` (`0.30.x`) | D | `MIT` | Mac, Lin, Win TTY / SSH | Cell Grid / Terminal / Terminal | `Foundation` | `Foundation-Layer` | Out of GUI scope; retained as Sharbh `< 30 MB` RSS `srx-tui` baseline. |

### 3.2 License and Transitive Dependency Trap Audit

Top-level crate licenses hide build-time, font, and transitive violations. Audit every finalist with `cargo deny check licenses bans sources` and Linux `ldd`.

#### Direct Disqualifiers and Patch Boundaries

| Crate / Stack | Apparent License | Hidden Trap | Required Action |
| :--- | :--- | :--- | :--- |
| `slint` | Dual / Royalty-Free | `GPL-3.0-only`, non-OSI attribution clause, paid kiosk/embedded | Disqualify completely. |
| `dioxus-native` / `blitz` | `MIT OR Apache-2.0` | Pulls Servo `stylo`, `selectors`, and `cssparser` (`MPL-2.0`) | Disqualify unless `stylo` is replaced. |
| `tauri` / `wry` / `dioxus-desktop` | `MIT OR Apache-2.0` | Linux links `webkit2gtk`, `gtk3` (`LGPL-2.1`), and `openssl` | Ban from `srx-ui`; allow out-of-process `srx-webview` only. |
| `gtk4-rs` / `relm4` / `fltk-rs` / `cxx-qt` | `MIT` / `Apache-2.0` | Runtime C/C++ linkage to `LGPL`/`GPL` toolkits | Disqualify; violates `ldd` and allowlist rules. |
| `azul` | `MIT` | Depends on `webrender` (`MPL-2.0`) | Disqualify. |
| `freya` (`skia-safe`) | `MIT` | Downloads C++ Skia binary (`GLIBC` risk) with `FreeType`/`IJG`/`Zlib` | Disqualify Skia backend. |
| `gpui` (`zed-industries/gpui`) | `Apache-2.0` | `gpui_platform_apple` pulls `cbindgen` (`MPL-2.0`); `gpui-fast` bundles `OFL-1.1` fonts | Patch `build.rs` with checked-in `scene.h` and ban `gpui-fast` fonts. |
| `rune` (`anomalyco/rune`) | `MIT` | Git-`rev`-pinned (fails `unknown-git = "deny"`); 25–60 min fat-LTO | Hold until `crates.io` semver and `< 10 min` LTO. |
| `warpui` / `warpui_core` | `MIT` split | Lives in `AGPL-3.0` monorepo; fails `unknown-git` | Clean-room concept study only. |
| `egui` | `MIT OR Apache-2.0` | `default_fonts` embeds `Ubuntu-Light.ttf` and `NotoEmoji` (`OFL-1.1`) | Disable `default_fonts` if tested. |
| `makepad` | `MIT OR Apache-2.0` | Bundles `OFL-1.1` fonts (`IBMPlexSans`, `LiberationMono`) | Disqualify. |

#### Five Transitive Traps Inside Permissive Foundations

Even a clean-room `srx-gui` built on `winit`, `wgpu`, `vello`, `taffy`, `parley`, and `accesskit` trips `deny.toml` without these checks:

1. **`Zlib`-only compression crates:** `flate2` and `png` can pull `zlib-rs` (`Zlib`-only), which is absent from `deny.toml`. Force `miniz_oxide` (`MIT OR Zlib OR Apache-2.0`) or update the allowlist explicitly.
2. **`Unicode-3.0` ICU4X expansion via `parley`:** `parley` pulls `icu_properties`, `icu_segmenter`, `icu_normalizer`, `icu_collections`, `icu_provider`, `icu_locale_core`, `*_data`, `litemap`, `zerovec`, `zerotrie`, `tinystr`, `potential_utf`, `writeable`, and `yoke`. Add crate-scoped `[[licenses.exceptions]]` and `NOTICE` lines for each verified data-table crate.
3. **Hidden `MPL-2.0` via `option-ext` and `colored`:** Helpers pulling `dirs` or `directories` pull `dirs-sys` and `option-ext` (`MPL-2.0`). Inspect `cargo tree` across `fontdb`, `fontique`, `rfd`, `arboard`, and `winit`.
4. **`0BSD`, `MIT-0`, and `BSL-1.0` gaps:** `deny.toml` omits `0BSD`, `MIT-0`, and Boost `BSL-1.0` (distinct from banned Business Source License `BSL-1.1`). Audit transitive deps of `wgpu`, `ash`, `naga`, `vello`, and `fontations`.
5. **Linux C-library leaks:** Force `rfd` feature `xdg-portal` (`zbus`) instead of default `gtk3` to avoid `libgtk-3`. Prefer pure-Rust `fontconfig-parser` over `yeslogic-fontconfig-sys` to protect `GLIBC <= 2.35`.

### 3.3 Tier-2 Deep Comparison of Viable Finalists

| Dimension | `gpui` (`0.3.x`, patched) | `xilem` + `masonry` (`0.5.0`) | `iced` (`0.14+`) | `floem` | `rune` (future gate) | `leptos` (`srx-web`) |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| Programming model | Hybrid `Entity<T>` + `cx.spawn` | Declarative view diff to retained tree | Elm TEA (`Model`/`Update`/`View`) | Fine-grained reactive signals | Declarative + `Tracked<T>` cells | Fine-grained DOM signals |
| Render pipeline | Native Metal/DX/Vulkan instanced quads + atlas | `wgpu` + `vello` (`vello_cpu` alt) | `wgpu` + `tiny-skia` CPU | `wgpu` + `vello` / `tiny-skia` | Metal/`wgpu` SDF uber-quad + `cpu-boot` | Browser DOM/CSS + Canvas2D |
| Text stack | CoreText / DirectWrite / `CosmicText` + `swash` | `parley` + `fontique` + `harfrust` | `cosmic-text` + `swash` | `cosmic-text` | `rune-text` + `rune-justify` | Browser native shaper |
| `AccessKit` | Built-in (`macos`, `unix`, `windows`) | Native first-class integration | Partial / evolving | Basic | `a11y-tree` (custom) | Browser native ARIA |
| CPU fallback | `Lavapipe` only | `vello_cpu` (`SparseStrips`) | `tiny-skia` | `tiny-skia` | `cpu-boot` 2D CPU | N/A (browser) |
| Web `wasm32` | ~23 MB compressed (`gpui_web`) | Exceeds `2 MB` with `wgpu`+`vello` | Heavy with `wgpu` | Weak Web parity | `wasm32` WebGPU | `< 300 KiB` gzip core |
| Proven ADE load | Zed + RSCode (`176–234 MiB`, `0.65 s` window) | Pre-1.0, active architecture | COSMIC desktop, Halloy | Lapce (now maintenance mode) | OpenCode desktop | Web apps |
| Build risk | Low-medium (`cbindgen` patch) | Medium (`wgpu` / `vello` churn) | Medium (`wgpu 27` vs `31` skew) | Low-medium (small team) | High (25–60 min fat-LTO) | Low |

### 3.4 Tier E Composable Pure-Rust Foundation Stack Audit

| Layer | Candidate Crates | License | Role in `srx-gui` | Key Caveat |
| :--- | :--- | :--- | :--- | :--- |
| Windowing and CPU surface | `winit`, `raw-window-handle`, `softbuffer` | `Apache-2.0` / `MIT OR Apache-2.0` | OS window, event loop, HiDPI, CPU present | `winit` Wayland `text-input-v3` and macOS IME edge cases need verification. |
| GPU and 2D vector | `wgpu`, `vello_hybrid`, `vello_cpu`, `tiny-skia`, `femtovg` | `MIT OR Apache-2.0` | Shared Metal/DX/Vulkan device plus `SparseStrips` vector tiles | Avoid compute-only legacy `vello` on `Lavapipe` and WebGL2; prefer `vello_hybrid` + `vello_cpu`. |
| Monospace glyph grid | Custom `srx-grid` (study `sugarloaf` `MIT`, `glyphon` `MIT OR Apache-2.0`) | `MIT` (first-party) | Zero-copy `PROT_READ` `PackedViewportFrameV1` to instanced cell shader | Selectively promote BiDi, CJK, and ligature lines to cached `parley` runs. |
| Layout | `taffy`, `morphorm` | `MIT` | Flexbox, CSS Grid, and Block layout with dirty-subtree caching | Never place 100k editor lines or PTY cells inside `taffy` nodes. |
| Text shaping and fonts | `parley`, `harfrust`, `fontique`, `swash` (alt: `cosmic-text`) | `MIT OR Apache-2.0` (+ `Unicode-3.0` data tables) | BiDi (`UAX #9`), CJK, emoji, font fallback, hinted glyph rasterization | Audit ICU4X `Unicode-3.0` exceptions and avoid `yeslogic-fontconfig-sys`. |
| Accessibility | `accesskit` (`0.25.x`), `accesskit_winit` | `MIT OR Apache-2.0` | Retained OS accessibility tree with `TreeUpdate` deltas | Enforce `0 ms` interactive flush and `10–15 Hz` streaming coalesce (`INV-SURF-12`). |

---

## 4. Evolve-versus-Adopt Verdict and Goldfish Synthesis

### 4.1 Hard-Gate Summary and Steelman Counter-Arguments

No single off-the-shelf Rust GUI framework passes every Sharbh constraint across Desktop, Web (`<= 2.0 MiB` gzip core), and TV Kiosk simultaneously. Three strong counter-arguments oppose building a clean-room `srx-gui` engine before Checkpoint `0D`:

1. **An ADE is mostly quads and text, not arbitrary vector curves:** Compute-shader `vello` optimizes for complex animated Bézier paths while adding VRAM pressure, shader compile latency, and `Lavapipe` slowdowns. Once an engine adds an instanced `GlyphGrid`, SDF rounded rects, and a glyph atlas, it recreates `gpui`'s core renderer minus years of production fixes.
2. **One GPU WASM renderer breaks `srx-web`:** Production `gpui_web` compiles to roughly `23 MB` compressed WASM (over 11× the `<= 2.0 MiB` core budget). Even minimal `wgpu` + `naga` + `vello` + `parley` exceeds `2.0 MiB` gzip and breaks native browser `Cmd+F`, IME, clipboard, and ARIA.
3. **Platform-glue opportunity cost:** Composing `winit` + `wgpu` + `taffy` + `parley` + `accesskit` leaves the hardest 2–4 person-years unbuilt: CJK IME (`NSTextInputClient`, `TSF`, `text-input-v3`), 1x-DPI subpixel hinting, mixed-DPI dragging, clipboard tainting, GPU device-lost recovery, and 3-OS `AccessKit` multi-line synchronization. Sharbh differentiates on `srxd`, `srx-pty`, `Cedar`, worktree DAGs, and verification—not OS window plumbing.

### 4.2 Two-Stage Benchmark-Gated Verdict (Strangler Seam)

Sharbh adopts a **Two-Stage Strangler Seam** instead of an unverified upfront rewrite:

* **Stage 1 (`v0.1.0` Checkpoint `0D` — Keep Interim Host):** Retain patched `gpui 0.3.x` ([adr/0001-ui.md](https://github.com/SharbhDev/sharbh/blob/main/adr/0001-ui.md)) as the interim `SrxHostBackend` while Sharbh finishes Checkpoints `0A`–`0C` (`srxd`, `srx-pty`, `srx-tui`, `srx-agent`, `srx-vcs`). Keep 100% of view-models, `OverlayDispatcher`, `KeybindingResolver`, `RenderGuard`, `UiStateStore`, and `srx-kit::tv` inside `#![forbid(unsafe_code)]`, `wasm32`-clean `srx-kit` with zero `gpui` imports.
* **Stage 2 (`ADR-0001` Revision Gate — Benchmark Shootout):** Run the `W1`–`W5` harness (Section 6) comparing:
  * **Candidate A (Baseline):** Patched `gpui 0.3.x` + custom `srx-grid` paint element.
  * **Candidate B (`srx-gui` Vertical Slice):** `winit` + `wgpu` + `SparseStrips` (`vello_hybrid` / `vello_cpu`) + `taffy` + `parley` + `accesskit` + `srx-grid`.
  * **Candidate C (Optional Check):** `masonry 0.5.0` (or `iced 0.14+` / semver `rune` if released).
* **Promotion Rule:** Flip [adr/0001-ui.md](https://github.com/SharbhDev/sharbh/blob/main/adr/0001-ui.md) to clean-room `srx-gui` only if Candidate A fails a Tier-0 or hard gate **and** Candidate B passes `W1`–`W5` plus `VER-SURF-36` (3-OS CJK IME, 1x-DPI subpixel text, VoiceOver/NVDA/Orca `AccessKit`) within `< 10 min` LTO and `<= 10 s` incremental debug builds.
* **Web Decision (`v0.3.0`):** Lock `srx-web` as a two-module split regardless of Desktop host: thin semantic DOM (`leptos` or minimal `web-sys`) + `Canvas2D` PTY/editor island (`<= 2.0 MiB` gzip core), plus an optional lazy-loaded `srx-web-gpu.wasm` island.

### 4.3 Crate Conservation Accounting

* Retire legacy name `sharbh-gpu` across [adr/0001-ui.md](https://github.com/SharbhDev/sharbh/blob/main/adr/0001-ui.md), [adr/README.md](https://github.com/SharbhDev/sharbh/blob/main/adr/README.md), and [specs/surfaces.md](https://github.com/SharbhDev/sharbh/blob/main/specs/surfaces.md). Use `srx-gui` exclusively.
* Preserve the frozen `38 + 3 + 0 + 3 = 44` crate partition in [roadmap.md](https://github.com/SharbhDev/sharbh/blob/main/design/roadmap.md) while `srx-gui` remains a benchmarked evolution path behind `srx-ui`.
* If an `ADR-0001` revision later promotes `srx-gui` to a standalone workspace crate, update [roadmap.md](https://github.com/SharbhDev/sharbh/blob/main/design/roadmap.md) (`45` crates or internal replacement of `gpui` inside `srx-ui`) and run `cargo xtask docs sync` in one atomic commit.

---

## 5. Clean-Room `srx-gui` Reference Architecture and TRIZ Resolutions

This section defines the target architecture for Candidate B (`srx-gui`) if Checkpoint `0D` triggers an `ADR-0001` revision.

### 5.1 Five TRIZ Contradictions and Unified Ideal Final Result (IFR)

| # | Contradiction | TRIZ Principles | Software Resolution | Secondary Trade-Off |
| :-: | :--- | :--- | :--- | :--- |
| 1 | Unified GPU `vello` engine vs `<= 2.0 MiB` Web core, non-WebGPU browsers, and GPU-less Linux VMs | Segmentation (#1), Extraction (#2), Preliminary Action (#3), Dynamics (#6) | Use closed `SrxDisplayList` (8–12 flat primitives). Cache complex vector rasterization off the hot loop. Split `srx-web-core.wasm` (zero `wgpu`) from lazy `srx-web-gpu.wasm`. | Curved vector charts and tablet ink rasterize to cached tiles. Lazy GPU chunk adds async swap and SRI hashing. |
| 2 | Fine-grained reactive tree + `taffy` + `parley` + `AccessKit` vs `O(visible)` `100k`-line PTY and `120 MB` editor | Inversion (#5), Segmentation (#1), Intermediary (#8), Blessing in Disguise (#7) | Pull only visible rows from `BufferRev` and `PROT_READ` `PackedViewportFrameV1`. Keep ASCII on `GlyphGrid` and sparse inline widgets on `HeightIndex`. Coalesce `AccessKit` streams to `10–15 Hz`. | Scroll and `HeightIndex` updates must lock Layer A glyphs, Layer B widgets, and IME rects in one frame. |
| 3 | Clean-room engine freedom vs Desktop GA speed and hardened 3-OS IME, HiDPI, and `AccessKit` | Extraction (#2), Intermediary (#8), Cheap Dispensables (#10) | Put signals, models, `SrxDisplayList`, and `RenderGuard` in `srx-kit`. Isolate OS window/GPU runner behind `SrxHostBackend` so Sharbh ships on `gpui` first and swaps later. | Adds one coarse-grained boundary hop; forbids `gpui`-only shortcuts in feature views. |
| 4 | Exhaustive 29-library apples-to-apples audit vs driver jitter and rewrite effort | Preliminary Action (#3), Segmentation (#1), Beforehand Cushioning (#4) | Prune via Tier-0 `cargo-deny` + `ldd` + `wasm32` gates first. Run `W1`–`W5` minimal ADE fixture on survivors only. Keep `RenderGuard` counters active in production. | Micro-fixtures miss obscure OS IME and VoiceOver quirks; finalists still require qualitative OS checks. |
| 5 | `120 Hz` interactive desktop vs `0 Hz` laptop idle and `<= 2 Hz` TV kiosk OLED safety | Inversion (#5), Dynamics (#6), Self-Service (#9) | Drive frames via `ControlFlow::Wait` demand clock with adaptive pacing (`120 Hz` active, `15 Hz` stream, `<= 2 Hz` TV, `0 Hz` idle). Derive TV D-pad graph from `taffy` rects with Tarjan SCC check. | Missed dirty flags stay stale until next event; irregular TV tiles need tie-breaking rules. |

**Unified Ideal Final Result (IFR):** One `#![forbid(unsafe_code)]`, `wasm32`-clean `srx-kit` core owns Sharbh's state, layout semantics, accessibility projection, and telemetry. A closed `SrxDisplayList` lowers cleanly to Desktop GPU, pure-CPU `cpu-boot`, TV kiosk, and a `<= 2.0 MiB` DOM + `Canvas2D` Web core (with lazy WebGPU) through a swappable `SrxHostBackend`.

### 5.2 Layered Crate Topology and Dual-Pipeline Compositor

```mermaid
flowchart TD
    Daemon["srxd Daemon (srx-proto RPC, loro CRDT, Cedar)"]
    Kit["srx-kit (forbid unsafe, wasm32-clean, models, RenderGuard, tv)"]
    Editor["srx-editor (ropey, HeightIndex, TokenStore, diff)"]
    Icons["srx-icons (Apache-2.0 packed vector IR, tokens, a11y names)"]
    IR["srx-gui-ir (SrxDisplayList, closed primitives, logical rects)"]
    Host["SrxHostBackend Trait (Strangler Seam)"]

    Daemon -->|"UDS or Named Pipe + SHM"| Kit
    Editor --> Kit
    Icons --> Kit
    Kit --> IR
    IR --> Host

    Host --> DeskGpu["Desktop GPU (wgpu, srx-grid, vello_hybrid cached tiles)"]
    Host --> DeskCpu["Pure-CPU cpu-boot (vello_cpu, CPU glyph blitter, softbuffer)"]
    Host --> Interim["Interim Host (patched gpui 0.3.x during 0D)"]
    Host --> TvKiosk["TV Kiosk (max 2 Hz, 5 pct overscan, OLED shift)"]

    Kit -->|"Semantic View Patch"| WebCore["srx-web-core.wasm (DOM + Canvas2D, max 2 MB gzip)"]
    WebCore -.->|"Async lazy load on WebGPU probe"| WebGpu["srx-web-gpu.wasm (Instanced GlyphGrid island)"]
```

### 5.3 Rendering, Text, and Accessibility Pipeline

Composite both rendering paths inside one `wgpu` command encoder using three strict Z-bands to avoid offscreen texture bloat and clip-rect tearing:

* **Band 0 (Background and Chrome):** Tile-cached `vello_hybrid` / `vello_cpu` vector chrome, pane borders, and pre-rasterized `srx-icons` quads.
* **Band 1 (Scissored Content Grids):** Single-draw-call instanced `GlyphGrid` consuming `PROT_READ` `PackedViewportFrameV1` SHM (staged cleanly as ~100 KB cell buffers without unsafe `wgpu-hal` `IOSurface`/`DMABUF` import) or `ropey` visible slices.
* **Band 2 (Overlays and Focus):** `OverlayDispatcher` modals, `ApprovalCard`, `Zeta2` ghost chips, IME `preedit` underline box, tooltips, and high-contrast focus rings.

```mermaid
flowchart LR
    Input["Input, SHM PTY, and Signals"] --> Split["Scope-Owned Chrome vs Pull Viewport"]
    Split --> Layout["taffy Layout and HeightIndex"]
    Layout --> LayerA["Layer A: GlyphGrid (ASCII fast path)"]
    Layout --> Shape["Per-Line parley Cache (BiDi, CJK, ligatures)"]
    Shape --> Atlas["Hinted 1x-DPI and Subpixel Glyph Atlas"]
    Atlas --> LayerA
    Layout --> LayerB["Layer B: Cached vello_hybrid or vello_cpu Tiles"]
    LayerA --> Bands["3-Band Swapchain (Chrome, Grids, Overlays)"]
    LayerB --> Bands
    Split --> A11y["AccessKit Coalescer (0 ms input, 10-15 Hz stream)"]
    Bands --> Guard["RenderGuard and srxcap Telemetry"]
```

### 5.4 First-Party Trait Seams and Ergonomic Widget Contract

Split `srx-gui` into shallow compilation crates so 1-line UI edits stay under `5 s` in debug mode:

* `srx-gui-ir` (`#![forbid(unsafe_code)]`): `SrxDisplayList`, Z-bands, logical geometry, `DamageRect`, `UiIntent`.
* `srx-gui-signals` (`#![forbid(unsafe_code)]`): Owner-scoped reactive signals with deterministic teardown, cycle breaker, and observer counters.
* `srx-gui-layout` (`#![forbid(unsafe_code)]`): `LayoutEngine` trait wrapping `taffy` with dirty-subtree memoization.
* `srx-gui-text` (`#![forbid(unsafe_code)]`): `TextShaper` trait wrapping `parley`, `fontique`, `harfrust`, and `swash` with `1x`-DPI rasterizer support.
* `srx-gui-gpu` (`#![forbid(unsafe_code)]`): `RenderBackend` for `wgpu`, `srx-grid` cell shader, and cached `vello_hybrid` tiles.
* `srx-gui-cpu` (`#![forbid(unsafe_code)]`): `RenderBackend` for `vello_cpu` (`SparseStrips`) and CPU glyph blitting (`softbuffer` / headless PNG).
* `srx-gui-platform` (`#![deny(unsafe_code)]`): Isolated leaf for `winit`, `raw-window-handle`, `accesskit_winit`, clipboard tainting, and `PROT_READ` SHM.

Restrict reactive signals strictly to coarse UI chrome (`< 10,000` nodes). Use pull-based versioned slices for editor lines, diffs, and PTY grids. Enforce accessibility roles at compile time:

```rust
pub trait A11yNodeSpec {
    fn role(&self) -> A11yRole;
    fn label(&self) -> &str;
}

pub trait SrxHostBackend {
    fn submit_frame(&mut self, list: &SrxDisplayList, damage: &[DamageRect]) -> Result<(), HostError>;
    fn flush_a11y(&mut self, update: A11yTreeDelta, interactive: bool);
    fn set_ime_cursor_area(&mut self, rect: LogicalRect);
    fn drain_intents(&mut self, out: &mut Vec<UiIntent>);
}

// Scoped reactive widget: owner disposal drops observers automatically on pane morph.
pub fn approval_card(cx: &mut Scope, model: Signal<ApprovalModel>) -> impl Widget + A11yNodeSpec {
    let summary = cx.memo(move || model.read().summary_line());
    let risk = cx.memo(move || model.read().risk_badge());
    card(summary, risk).with_a11y(A11yRole::AlertDialog, "Approval request")
}
```

### 5.5 ADE OS Integration Matrix and SRE Telemetry Contract

| Platform | Windowing and IME | Text and DPI | Clipboard, Menus, and Occlusion | Fallback / Kiosk |
| :--- | :--- | :--- | :--- | :--- |
| macOS (Metal) | `NSTextInputClient`, CJK `preedit`, Vim Normal suspend | CoreText fallback, `2x` Retina + `1x` external subpixel test | Quarantined MIME, Dock badge, `srx-webview` occluded by `OverlayDispatcher` | `wgpu` Metal; `cpu-boot` for headless CI |
| Windows (DirectX) | `TSF` IME, dead keys, `ConPTY` attach | DirectWrite fallback, mixed-DPI per-monitor scale | Sanitized clipboard/DnD, native titlebar/menu | `DX12` -> `WARP` / `cpu-boot` |
| Linux (Wayland / X11) | Audit `zwp_text_input_v3` and `XIM` carefully | Pure-Rust `fontconfig-parser`, fractional scale | `xdg-portal` (`zbus`) only; zero `gtk3`, zero `muda` | `Vulkan` -> `cpu-boot` (`vello_cpu`) -> `srx-tui` |
| Web (`wasm32`) | Native browser DOM composition events | Browser shaper for DOM chrome; atlas for `Canvas2D` | Native browser clipboard/ARIA/`Cmd+F` | `Canvas2D` core; lazy `WebGPU` island |
| TV Kiosk (`10-foot`) | Pointerless D-pad (`Up`/`Down`/`Left`/`Right`/`Select`/`Back`) | `>= 24 sp` body, `>= 40 sp` headers, `5%` overscan | Read-only `Cedar` wallboard; phone QR step-up | `<= 2 Hz` cap, OLED pixel shift, `72 h` soak |

Wire structured metadata-only telemetry into `srx-telemetry` (JSONL) and `.srxcap` (`4 MiB` ring, `K-INV-12` scrubbed, `INV-GUI-11`):

* Startup backend record: `GpuBackend`, adapter `vendor_id`/`device_id`/driver, and `is_software_fallback`.
* Recovery tripwire: `device_lost_events` counter switching to software/safe mode after `3` events in `60 s` (`VER-SURF-31`).
* Frame phase histograms: `signal_propagate_us`, `taffy_layout_us`, `parley_shape_us`, `scene_encode_us`, `glyph_grid_upload_us`, `gpu_submit_us`, `present_wait_us`.
* Memory and damage counters: `atlas_pages`, `atlas_occupancy_pct`, `atlas_evictions_total`, `vram_estimated_bytes`, `damaged_rects`, `damaged_area_pct`, `full_repaint_reason`.
* Signal health: `active_signal_count`, `active_observer_count`, cycle/max-depth breaker IDs, and `3.5 s` UI watchdog phase attribution (`VER-SURF-33`).
* Accessibility and Web state: `a11y_commits_per_sec`, `a11y_dropped_stream_deltas`, `a11y_interactive_flush_latency_us`, `web_render_backend`, and `web_gpu_fallback_reason` (`NoNavigatorGpu` | `NoComputeShaders` | `DeviceLostTwice` | `UserForced`).

---

## 6. Reproducible Benchmark and Verification Harness Specification

### 6.1 Isolated Benchmark Workspaces and Statistical Protocol

* **Workspace isolation:** Place each candidate in a standalone `benches/gui/<crate>/Cargo.toml` workspace with a pinned `Cargo.lock`. Do not add 29 GUI crates into root `Cargo.toml`.
* **Harness reuse:** Drive every candidate through `srx-drive` over ephemeral `0600` UDS / Named Pipe (`0x0E00..0x0EFF`, never TCP or WebSocket per `INV-GUI-10`) and ported `rscode/pixeldiff`. Keep external `ADEMark` (`Interop`) separate without trademark misuse ([ademark](https://github.com/SharbhDev/sharbh/blob/main/dossiers/ademark/README.md)).
* **Deterministic fixtures:** Bundle a pinned `MIT`/`Apache-2.0`/`CC0-1.0` test font set (zero `OFL-1.1` fonts) and a virtual clock (`VER-SURF-28`, `VER-SURF-49`).
* **Statistical rigor:** Execute `N >= 5` independent launches per startup run (cold shader cache and warm `PipelineCache` separately). Capture `N >= 1,000` frames for steady-state runs and `10,000` frames for soak runs. Report `median`, `p95`, `p99`, and `IQR`. Discard runs with idle coefficient of variation `> 10%` or thermal throttling.
* **Cross-OS memory accounting:** Record macOS `phys_footprint` (`task_vm_info`), Linux `PSS` (`/proc/<pid>/smaps_rollup`) and `VmRSS`, Windows `PrivateWorkingSet`, and `wgpu::Device::generate_report()` at `t=5 s`, `t=90 s`, and peak load.
* **JSON artifact:** Emit one JSON file per `(candidate, host)` recording `git_rev`, `rustc -vV`, GPU driver, `cargo-deny` status, `ldd`/`otool -L` output, compile times and peak RSS, bundle sizes, workload percentiles, and boolean gate verdicts.

### 6.2 Canonical Five-Workload Suite (`W1`–`W5`)

| ID | Workload | Scenario Definition | Key Measurements |
| :--- | :--- | :--- | :--- |
| `W1` | `W1-ColdIdle` | Launch to first window and first interactive frame (cold and warm cache); settle `90 s` at `1440p` and `4K`; minimize window. | `window_ms`, `ready_ms`, idle `PSS`/`phys_footprint`/`VmRSS`, dormant redraw Hz, idle CPU%. |
| `W2` | `W2-KeystrokeIsolation` | Open 4 panes (`120 MB` Rust fixture + PTY + Diff + SubagentTree); inject `500` keystrokes at `10 Hz`. | Input-to-present `p50`/`p95`/`p99`, `damaged_area_pct`, `RenderGuard` pane repaint count. |
| `W3` | `W3-PtyFloodConcurrent` | Stream `100,000` ANSI + `OSC 133`/`7501` lines into PTY while typing in editor and scrolling 50-file diff with `AccessKit` active. | Editor typing latency under flood, dropped frames, active `PSS`, `AccessKit` commit rate. |
| `W4` | `W4-AtlasChurnAndSoak` | Scroll `10,000` frames of mixed ASCII, CJK, ZWJ emoji, and box drawing; run `50` `ThreadFirst <-> IdeFull` morphs. | Memory leak slope per `1k` frames, atlas eviction rate, leaked signal observer count. |
| `W5` | `W5-WebAndSoftwareFallback` | Build `wasm32-unknown-unknown` (`wasm-opt -Oz`, `gzip -9`), trigger `GPUDevice.lost` twice; run `1,000` headless Linux CPU frames. | Core vs lazy-GPU gzip bytes, Canvas2D failover time, CPU fallback `p95` and leak slope. |

### 6.3 Quantitative Pass/Fail Gate Table and Decision Rule

| Metric | Target | Hard Fail | Spec Anchor |
| :--- | :--- | :--- | :--- |
| Tier-0 `cargo-deny` and `ldd` hygiene | `0` violations, `GLIBC <= 2.35` | Any banned license, `libgtk*`/`libwebkit*`/`libssl*` | [AGENTS.md](https://github.com/SharbhDev/sharbh/blob/main/AGENTS.md), `VER-SURF-34` |
| `W1` warm `ready_ms` | `<= 1,000 ms` | `> 1,500 ms` | `ADEMark` (`1.50 s`), RSCode (`1.79 s`) |
| `W1` idle memory at `1440p` (`t=90 s`) | `<= 180 MiB` PSS / `phys_footprint` | `> 250 MiB` `VmRSS` (`+60 MiB` at `4K`) | `INV-SURF-14`, `VER-SURF-30` |
| `W3` active memory under load | `<= 280 MiB` PSS | `> 320 MiB` PSS | [specs/surfaces.md](https://github.com/SharbhDev/sharbh/blob/main/specs/surfaces.md) |
| `W1` dormant redraw rate and CPU | `0 Hz`, `< 0.5%` CPU | `> 0 Hz` or `>= 1.0%` CPU | `VER-SURF-28` |
| `W2` paint isolation (`RenderGuard`) | `<= 2` panes painted/keystroke | Any untouched pane repainted | `VER-SURF-05` |
| `W3` typing input-to-present latency | `p50 <= 8 ms`, `p99 <= 12 ms` | `p99 > 16.67 ms` | Frame budget |
| `W3` `AccessKit` typing / stream rate | `0 ms` typing; `10–15 Hz` stream | `> 16 ms` typing or `> 15 Hz` flood | `VER-SURF-06`, `VER-SURF-36` |
| `W4` memory leak slope | `<= 1 MiB / 1k` GPU frames | `> 5 MiB / 1k` CPU/SW frames | `VER-SURF-30` |
| `W4` leaked observers (`50` morphs) | `0` | `> 0` | `VER-SURF-26` |
| Build: incremental 1-line UI edit | `<= 5 s` debug | `> 10 s` debug | DX gate |
| Build: clean debug / release LTO | `<= 120 s` / `<= 8 min` (`<= 6 GB`) | `> 240 s` / `>= 10 min` (`> 8 GB`) | [adr/0001-ui.md](https://github.com/SharbhDev/sharbh/blob/main/adr/0001-ui.md) |
| `W5` `srx-web` gzip core / total CI cap | `<= 1.5 MiB` core | `> 2.0 MiB` core (`> 8.0 MiB` total) | `VER-SURF-42` |
| `W5` `GPUDevice.lost` x2 failover | `<= 1.0 s` | `> 1.5 s` or dropped PTY session | `VER-SURF-44` |

**Decision Rule:**

1. Adopt (or apply minimal patches to) an existing permissive crate if it passes all Tier-0 rules and all Desktop + TV hard gates (`srx-web` stays two-module DOM + `Canvas2D`).
2. Promote clean-room `srx-gui` only if zero existing crates pass **and** the Candidate B vertical slice passes `W1`–`W5` and `VER-SURF-36` within the build-time and `<= 2.0 MiB` Web core limits.

---

## 7. `ADR-0001` Revision and Normative Spec Migration Delta

No normative files change during this brainstorm. Carry these exact deltas into a future `/egm-draft` and `ADR-0001` revision:

| File | Current Drift or Coupling | Planned Delta (Deferred to `/egm-draft`) |
| :--- | :--- | :--- |
| [adr/0001-ui.md](https://github.com/SharbhDev/sharbh/blob/main/adr/0001-ui.md) and [adr/README.md](https://github.com/SharbhDev/sharbh/blob/main/adr/README.md) | Uses legacy `sharbh-gpu`; narrow 4-crate list; Exit Trigger covers `AccessKit` and `rune` only. | Retire `sharbh-gpu` to `srx-gui`; link this 29-library audit; expand Exit Trigger to `W1`–`W5`, `VER-SURF-36`, and `vello_cpu`/`cpu-boot`. |
| [specs/surfaces.md](https://github.com/SharbhDev/sharbh/blob/main/specs/surfaces.md) (`L411-417`) | `GpuBackend` lists `{ Metal, DirectX, Vulkan, VulkanLavapipe }` only. | Add `Cpu`, `WebGpu`, and `Canvas2d` variants. |
| [specs/surfaces.md](https://github.com/SharbhDev/sharbh/blob/main/specs/surfaces.md) (`L959`, `L1064-1066`) | Mandates `gpui::Entity<T>`, `cx.spawn`, and `TestAppContext` directly. | Route scheduling and headless tests through `SrxHostBackend` and `srx-drive` without engine-specific types. |
| [specs/surfaces.md](https://github.com/SharbhDev/sharbh/blob/main/specs/surfaces.md) (`L116`) and [landscape.md](https://github.com/SharbhDev/sharbh/blob/main/design/landscape.md) (`L564`) | States `gpui` uses `parley`, contradicting [adr/0001-ui.md](https://github.com/SharbhDev/sharbh/blob/main/adr/0001-ui.md) (`CoreText`/`DirectWrite`/`CosmicText`). | Reconcile text-stack descriptions across all three files. |
| [specs/surfaces.md](https://github.com/SharbhDev/sharbh/blob/main/specs/surfaces.md) (`L10,14,112,941-949,1055`) | Stale `<10 MB` Web budget and crate/binary count drift (`10` vs `12` crates; `13`/`14` vs `16` binaries). | Align to `<= 2.0 MiB` core / `< 8.0 MiB` total and `roadmap.md` counts; keep `ui-state.v1.json` and `TransferManifest` strictly logical (`PaneId`, ratios, `BufferRev`). |
| `deny.toml` (`L16`, `L28-55`) | Global `CDLA-Permissive-2.0` allow violates [AGENTS.md](https://github.com/SharbhDev/sharbh/blob/main/AGENTS.md) §1; incomplete ICU4X exceptions. | Scope `CDLA-Permissive-2.0` to `webpki-roots` exceptions; add verified ICU4X `Unicode-3.0` exceptions and `NOTICE` lines. |
| `scripts/web.sh` (`L65-71`) and `scripts/tv.sh` (`L77-84`) | Single-module build warning at `2.5 MiB`; `tv.sh` omits `wasm-opt -Oz`. | Split core (`<= 2.0 MiB`) and lazy WebGPU checks; add `wasm-opt -Oz` to `tv.sh`. |
| [roadmap.md](https://github.com/SharbhDev/sharbh/blob/main/design/roadmap.md) | Frozen `38 + 3 + 0 + 3 = 44` crate partition. | Keep unchanged until `ADR-0001` promotes `srx-gui` as a standalone crate; sync via `cargo xtask docs sync`. |

---

## 8. Cross-References

* [ADR-0001: GPU UI Framework](https://github.com/SharbhDev/sharbh/blob/main/adr/0001-ui.md)
* [ADR Index](https://github.com/SharbhDev/sharbh/blob/main/adr/README.md)
* [Master Architecture](https://github.com/SharbhDev/sharbh/blob/main/design/architecture.md)
* [Release Roadmap](https://github.com/SharbhDev/sharbh/blob/main/design/roadmap.md)
* [ADE Landscape Matrix](https://github.com/SharbhDev/sharbh/blob/main/design/landscape.md)
* [Design Directory Index](https://github.com/SharbhDev/sharbh/blob/main/dossiers/README.md)
* [Iconography Standard](https://github.com/SharbhDev/sharbh/blob/main/brand/ICONOGRAPHY.md)
* [Surfaces Feature Spec](https://github.com/SharbhDev/sharbh/blob/main/features/surfaces.md)
* [Surfaces Crate Spec](https://github.com/SharbhDev/sharbh/blob/main/specs/surfaces.md)
* [Zed Dossier](https://github.com/SharbhDev/sharbh/blob/main/dossiers/zed/README.md)
* [Rune Dossier](https://github.com/SharbhDev/sharbh/blob/main/dossiers/opencode-rune/README.md)
* [RSCode Dossier](https://github.com/SharbhDev/sharbh/blob/main/dossiers/rscode/README.md)
* [Lapce and Floem Dossier](https://github.com/SharbhDev/sharbh/blob/main/dossiers/lapce-floem/README.md)
* [AccessKit Dossier](https://github.com/SharbhDev/sharbh/blob/main/dossiers/accesskit/README.md)
* [ADEMark Dossier](https://github.com/SharbhDev/sharbh/blob/main/dossiers/ademark/README.md)
* [Workspace Rules](https://github.com/SharbhDev/sharbh/blob/main/AGENTS.md)
