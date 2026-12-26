# Sharbh Rust GUI Architecture and `srx-gui` Evolution Design

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-20
* **Version:** `0.0.1`
* **Status:** Approved (Reviewed via EGM Stages 5–9)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [GUI Audit](./gui.md) | [ADR-0001 UI Framework](https://github.com/SharbhDev/sharbh/blob/main/adr/0001-ui.md) | [Master Architecture](https://github.com/SharbhDev/sharbh/blob/main/design/architecture.md) | [Release Roadmap](https://github.com/SharbhDev/sharbh/blob/main/design/roadmap.md) | [Design Index](https://github.com/SharbhDev/sharbh/blob/main/dossiers/README.md) | [Surfaces Spec](https://github.com/SharbhDev/sharbh/blob/main/specs/surfaces.md) | [Workspace Rules](https://github.com/SharbhDev/sharbh/blob/main/AGENTS.md)

---

## Overview

Sharbh is a local-first Agentic Development Environment (`ADE`). This design targets three visual surfaces: Desktop (`macOS` Metal, `Linux` Vulkan and software fallback, `Windows` DirectX), Web (`wasm32`), and TV Kiosk (`10-foot UI`). Native mobile and tablet shells (`srx-mobile`) and the terminal client (`srx-tui`, `ratatui 0.30.x`) stay separate.

[adr/0001-ui.md](https://github.com/SharbhDev/sharbh/blob/main/adr/0001-ui.md) (`ADR-0001`) evaluates four crates (`gpui`, `rune`, `iced`, `floem`). [gui.md](./gui.md) expands that audit to 29 Rust GUI libraries and foundation stacks. This design defines a benchmark-gated plan:

* **Keep patched `gpui 0.3.x` for Checkpoint `0D`** behind a semantic `StranglerSeam`. Through this seam, `srx-kit` sends ViewModels and receives `UiIntent` commands without coupling domain logic to the UI host.
* **Apply two `gpui 0.3.x` hygiene rules:**
  1. Patch `gpui_platform_apple/build.rs` with a checked-in `scene.h` header. Verify layout with `size_of` and `offset_of!` ABI tests per [adr/0001-ui.md](https://github.com/SharbhDev/sharbh/blob/main/adr/0001-ui.md). This removes the excluded `MPL-2.0` `cbindgen` build dependency.
  2. Exclude `rscode/gpui-fast` (`OFL-1.1` fonts) and audit upstream `gpui` font features. Resolve patched `gpui` via vendored `[patch.crates-io]` to satisfy `unknown-git = "deny"`.
* **Build `v0.3.0` `srx-web` as one `<= 2.0 MiB` gzip bundle.** Include semantic DOM chrome, a `Canvas2D` fallback, and a direct `web-sys` WebGPU `GlyphGrid` shader. Exclude `wgpu` and `naga`.
* **Build a conditional 3-crate `srx-gui` contingency only** if Checkpoint `0D` fails a Hard Fail gate on patched `gpui 0.3.x`.

> [!NOTE]
> This document supersedes [gui.md](./gui.md) (`Active Brainstorm`) where they differ. It replaces the legacy dual-WASM Web split, 7-crate `srx-gui`, Stage-1 `cpu-boot`, and unconditional `W5` gate.

## Timeline and Candidate Mapping

| Phase / Stage | Roadmap Milestone | Scope / Candidate | Trigger / Exit |
| :--- | :--- | :--- | :--- |
| **Phase A** | Kickoff (`0A` / pre-`0D`) | Reconcile `adr/0001-ui.md`, `adr/README.md`, `specs/surfaces.md`, `landscape.md`, `architecture.md`, `roadmap.md`, `scripts/README.md`, `gui.md` banner, `INDEX.md` status note, and kickoff files (`deny.toml`, `NOTICE`, `.srx/ste-glossary.toml`). | `cargo xtask docs check` exits `0`. |
| **Phase B1 (Stage 1)** | Checkpoint `0D` (`v0.1.0`) | **Candidate A:** Patched `gpui 0.3.x` plus custom `srx-grid` paint element behind `srx-kit`. | Run `W1`–`W4`, `VER-SURF-06`, and `VER-SURF-36`. Stop if all Phase B1 Hard Fail gates pass. |
| **Phase B2 (Stage 2)** | Conditional contingency | `< 200 LOC` IME/`1x`-DPI spike. If IME passes, evaluate **Candidate B** (3-crate `srx-gui`). If `winit` IME fails, drop both `srx-gui` and `masonry`. | Starts only after a Phase B1 Hard Fail. |
| **Web Milestone** | `v0.3.0` | `srx-web` single bundle, `W5` browser check, and `cargo xtask package --target web|tv`. | `<= 2.0 MiB` gzip and `<= 1.5 s` failover. |
| **Telemetry Ring** | `v0.4.0` | `srx-telemetry` attaches downstream to the `srx-kit::UiTelemetrySink` trait. | Zero forward coupling in `v0.1.0`. |

*Roadmap crate partition (`38 + 3 + 0 + 3 = 44`):* `38` crates in `v0.1.0`, `3` in `v0.2.0`, `0` in `v0.3.0`, and `3` in `v0.4.0`. Under [ADR-0009](https://github.com/SharbhDev/sharbh/blob/main/adr/0009-shulini.md), Wave 2 Track B `srx-sbc` (minimal KMS/DRM `.sn` client) stays separate from the conditional Phase B2 Rust desktop fallback (`srx-gui`). Unregistered `srx:sync` markers are omitted until `srx-docgen` adds a dedicated sync ID (see [gui.md](./gui.md) line 23).

*(Workload, verification ID, and `TN` lookup tables live in [Appendix: Reference Tables](#appendix-reference-tables) at the end of this document.)*

## The Problem

Six verified issues block a GUI decision:

1. **Narrow framework audit and excluded licenses:** `ADR-0001` evaluates four crates and omits excluded transitive licenses. These include `stylo` (`MPL-2.0`), `WebKitGTK`/`GTK4`/`FLTK` (`LGPL`), `OFL-1.1` fonts (not bundled), `zlib-rs` (`Zlib`-only), `ICU4X` (`Unicode-3.0`, needs scoped exception plus `NOTICE`), and `option-ext` (`MPL-2.0`). See [gui.md](./gui.md) Section 3.2.
2. **Engine coupling in normative specifications:** [specs/surfaces.md](https://github.com/SharbhDev/sharbh/blob/main/specs/surfaces.md) (`L972`, `L1011`, `L1078`, `L1080`) cites `gpui` `Entity<T>`, `cx.spawn`, and `TestAppContext` directly instead of backend-neutral behavioral invariants.
3. **Oversized Web bundle:** Reported `gpui_web` builds produce roughly `23 MB` compressed WASM (see [gui.md](./gui.md) Section 4.1). If `srx-web` links `wgpu`, `naga`, `vello`, and `parley`, the bundle exceeds `2.0 MiB` gzip and loses browser `Cmd+F`, IME, clipboard, and ARIA.
4. **Software fallback trade-off:** `ADR-0001` relies on Mesa `Lavapipe` on GPU-less Linux hosts. Compute-shader `vello` adds memory and `Lavapipe` overhead relative to quad-and-text ADE workloads (see [gui.md](./gui.md) Section 4.1).
5. **Premature rewrite risk:** A clean-room GUI engine before Checkpoint `0D` adds an estimated `2–4` person-years of OS integration work (estimate from [gui.md](./gui.md) Section 4.1). That work covers CJK IME, `1x`-DPI legibility, mixed-DPI drag events, and 3-OS `AccessKit` text sync.
6. **Repository and script drift:** Current documents conflict on six items:
   * [adr/0001-ui.md](https://github.com/SharbhDev/sharbh/blob/main/adr/0001-ui.md) (`L43`, `L62`) and [specs/surfaces.md](https://github.com/SharbhDev/sharbh/blob/main/specs/surfaces.md) (`L111`) use legacy `sharbh-gpu` instead of `srx-gui`.
   * [landscape.md](https://github.com/SharbhDev/sharbh/blob/main/design/landscape.md) (`L650`) states that `gpui` uses `parley` and lacks accessibility widgets.
   * Web size limits conflicted across `<10 MB` ([specs/surfaces.md](https://github.com/SharbhDev/sharbh/blob/main/specs/surfaces.md) `L112`), `<8 MB` ([specs/surfaces.md](https://github.com/SharbhDev/sharbh/blob/main/specs/surfaces.md) `L32`, `L957`, `L1094`; [architecture.md](https://github.com/SharbhDev/sharbh/blob/main/design/architecture.md) `L392`; [roadmap.md](https://github.com/SharbhDev/sharbh/blob/main/design/roadmap.md) `L160`; [scripts/README.md](https://github.com/SharbhDev/sharbh/blob/main/scripts/README.md); superseded `scripts/web.sh` `L24`, `L66–71`), and `<= 2.0 MiB` (now enforced in `crates/srx-xtask/src/package/web.rs`).
   * [specs/surfaces.md](https://github.com/SharbhDev/sharbh/blob/main/specs/surfaces.md) `L10` counts `10` crates but lists `12` on `L14` (it omits `srx-webview` and `srx-computer`).
   * [specs/surfaces.md](https://github.com/SharbhDev/sharbh/blob/main/specs/surfaces.md) `L388` omits active Windows `WARP` fallback (and Phase B2 `Cpu` stays deferred until Phase B2 triggers).
   * Superseded `scripts/tv.sh` duplicated `srx-web` build logic and omitted `wasm-opt -Oz` (now unified in `crates/srx-xtask/src/package/tv.rs` calling `web::package_web`).

## Goals

### Target vs. Hard Fail Gate Table

*Authoritative desktop/web targets derive from [specs/surfaces.md](https://github.com/SharbhDev/sharbh/blob/main/specs/surfaces.md) and [gui.md](./gui.md) Section 6.3, where not superseded by this document. `W5` rows apply to `v0.3.0` only and never trigger Phase B2.*

| Metric | Scope | Target | Hard Fail (Triggers Phase B2 / Block) |
| :--- | :---: | :--- | :--- |
| Tier-0 `cargo-deny`, `ldd`, `dlopen()` | B1 / B2 | `0` violations, `GLIBC <= 2.35` | Any excluded license or `libgtk*`/`libwebkit*`/`libssl*` |
| `W1` warm `ready_ms` | B1 / B2 | `<= 1,000 ms` | `> 1,500 ms` |
| `W1` idle memory (`1440p`, `t=90 s`) | B1 / B2 | `<= 180 MiB` (`PSS` / `phys_footprint` / `PrivateWorkingSet`) | `> 250 MiB` `VmRSS` (`+60 MiB` at `4K`) |
| `W3` active memory under load | B1 / B2 | `<= 280 MiB` | `> 320 MiB` |
| `W1` dormant rate (`VER-SURF-28`) | B1 / B2 | `0 Hz`, `< 0.5%` CPU | `> 0 Hz` or `>= 1.0%` CPU |
| `W3` typing latency (`120 Hz` target) | B1 / B2 | `p50 <= 8 ms`, `p99 <= 12 ms` | `p99 > 16.67 ms` |
| `W4` memory leak slope | B1 / B2 | `<= 1 MiB per 1,000 frames` (GPU) | `> 5 MiB per 1,000 frames` (SW / `VER-SURF-30`) |
| `W4` leaked observers (`VER-SURF-26`) | B1 / B2 | `0` | `> 0` |
| `W5` `srx-web` gzip payload | `v0.3.0` only | `<= 1.5 MiB` | `> 2.0 MiB` (`2,097,152 B`) |
| `W5` `GPUDevice.lost` x2 failover | `v0.3.0` only | `<= 1.0 s` | `> 1.5 s` or dropped session |
| Incremental debug edit (`1`-line UI) | B1 / B2 | `<= 5 s` (`5–10 s` amber warning) | `> 10 s` |
| Release LTO build | B1 / B2 | `< 10 min`, `<= 6 GB` peak RAM | `>= 10 min` or `> 8 GB` peak RAM |

* **Crate partition:** Keep the `38 + 3 + 0 + 3 = 44` crate partition in [roadmap.md](https://github.com/SharbhDev/sharbh/blob/main/design/roadmap.md).
* **Fail-fast gate:** Run `Phase B1` on patched `gpui 0.3.x` first. Start `Phase B2` only after a recorded `Phase B1` Hard Fail.

## Non-Goals

This design does not:

* Replace `srx-mobile` native C-ABI shells or `srx-tui` (`ratatui 0.30.x`).
* Write production Rust code or `benches/gui/*` code in this design workflow.
* Build `srx-gui` or `masonry` before `Phase B1` records a Hard Fail.
* Defer `v0.3.0` `srx-web` conditionally on `Phase B1` failure (`v0.3.0` ships independently).
* Place `SrxDisplayList` above Phase B1 `gpui 0.3.x`.
* Couple `v0.1.0` `srx-ui` to `v0.4.0` `srx-telemetry`.
* Link `wgpu` or `naga` inside `wasm32` `srx-web`, or commit a `120 MB` Rust fixture to Git.
* Edit frozen normative documents before design review approval.

## Open Questions

* **Question 1 (`winit` IME parity — Phase B2 gate):** Do `winit` Wayland `zwp_text_input_v3` and macOS `NSTextInputClient` pass `VER-SURF-36`? Test via a `< 200 LOC` spike before Candidate B work.
* **Question 2 (`1x`-DPI glyph legibility — Phase B2 gate):** Does pure-Rust `swash` match CoreText, DirectWrite, and Linux hinted rendering on `1080p` non-Retina screens? If not, `srx-gui-platform` must host an opt-in `unsafe` OS `GlyphRasterizer` mask leaf. Test in the same spike.

### Resolved Decisions

* **`zlib-rs` and allowlist policy:** Follow [AGENTS.md](https://github.com/SharbhDev/sharbh/blob/main/AGENTS.md) Section 1. Select `miniz_oxide` with Cargo feature flags and reject `zlib-rs`, `0BSD`, `MIT-0`, and `BSL-1.0` inside `deny.toml` (no allowlist expansion). Verify with `cargo tree -i zlib-rs`.
* **Phase B2 crate promotion:** If Phase B2 promotes `srx-gui`, keep the `3`-crate split (`srx-gui-core`, `srx-gui-render`, `srx-gui-platform`) as a `44 -> 47` workspace update in [roadmap.md](https://github.com/SharbhDev/sharbh/blob/main/design/roadmap.md) (synced via `cargo xtask docs sync`).

## Critical User Journeys (CUJs)

### CUJ 1: High-Refresh Desktop Editing Under Concurrent PTY Flood

* **Given:** A developer runs `srx-ui` (Metal, Vulkan, or DirectX) with four panes: a generated `120 MB` Rust file, `srx-pty`, a 50-file diff, and the subagent tree. `AccessKit` is active.
* **When:** A build streams `100,000` ANSI/`OSC 133`/`OSC 7501` lines into the PTY. The developer types at `10 Hz` with CJK IME `preedit`.
* **Then:** Keystroke latency targets `p99 <= 12 ms` (Hard Fail `> 16.67 ms`, `120 Hz` interactive target). `RenderGuard` confirms zero repaints on untouched panes. `BufferRev` waits for IME commit. `AccessKit` flushes input at `0 ms` and coalesces streams to `10–15 Hz`. Active memory stays `<= 320 MiB`.

### CUJ 2: GPU-Less Linux Host and Repeated Device-Lost Recovery

* **Given:** `srx-ui` runs on a Linux host without a hardware GPU, or records `3` GPU `device_lost_events` within `60 s`.
* **When:** Hardware adapter initialization fails or the `3`-in-`60 s` limit triggers.
* **Then:** `srx-ui` flushes dirty editor drafts to WAL and writes backend metadata via `srx-kit::UiTelemetrySink` (pinned outside the rotating `.srxcap` ring). It tries `VulkanLavapipe` or `WARP` when a display exists. Three outcomes handle failures without dropping `srxd`/`srx-pty` sessions: (a) no display and a TTY -> launch `srx-tui`; (b) no display and no TTY -> exit non-zero and log the exact `srx-tui` attach command to stderr/log; (c) display exists and software fallback fails -> show a crash-safe dialog with the attach command.

### CUJ 3: Single-Bundle Browser Boot and `WebGPU`-to-`Canvas2D` Failover (`v0.3.0`)

* **Given:** A user opens `srx web serve` in Chromium, Firefox, or Safari.
* **When:** The page boots, and later `GPUDevice.lost` occurs twice during an active PTY session.
* **Then:** One `<= 2.0 MiB` gzip bundle loads (DOM chrome, `Canvas2D`, and a `web-sys` WebGPU `GlyphGrid` without `wgpu` or `naga`). Native `Cmd+F`, IME, clipboard, and ARIA work on DOM chrome. The PTY viewport switches to `Canvas2D` in `<= 1.5 s`, preserves `WebSessionAuth` and `SessionManifest`, and logs `web_gpu_fallback_reason`.

### CUJ 4: Read-Only 10-Foot TV Kiosk and Semantic Backend Swap

* **Given:** An operator runs `srx-ui --kiosk-tv`, `srx-web?mode=tv`, or `srx-mobile` TV mode on `1080p` or `4K`. If Phase B2 starts, CI runs `srx-drive` (`0600` UDS) across backends.
* **When:** The TV runs for `72 h` with D-pad input, or Phase B2 swaps from `gpui` to `srx-gui`.
* **Then:** The zero-`taffy` `NormalizedTileGrid` in `srx-kit::tv` enforces `<= 2 Hz`, `5%` overscan, OLED shift (`<= 6 px` inside safe inset), and Tarjan SCC focus proofs with read-only `Cedar` guards. Both desktop hosts share the same `srx-kit` ViewModels, `UiIntent`, `ui-state.v1.json`, and `TransferManifest` schemas.

## Technical Plan (Architecture)

This plan separates the semantic `StranglerSeam` (shared by all surfaces) from the internal renderer seam (used only if Phase B2 builds clean-room `srx-gui`).

### 1. Semantic Seam and Phase B1 `gpui` Integration

```mermaid
flowchart TD
    Daemon["srxd Daemon (srx-proto RPC, loro CRDT, Cedar)"]
    Kit["srx-kit (forbid unsafe, wasm32-clean, ViewModels, UiIntent, tv)"]
    Editor["srx-editor (ropey, HeightIndex, TokenStore, diff)"]
    Icons["srx-icons (Apache-2.0 packed vector IR, tokens, a11y names)"]
    Sink["UiTelemetrySink Trait (v0.1.0 srxcap ring, v0.4.0 srx-telemetry)"]

    Daemon -->|"UDS or Named Pipe + SHM"| Kit
    Editor --> Kit
    Icons --> Kit
    Kit --> Sink

    Kit -->|"ViewModels, UiIntent, srx-grid slice"| Gpui["Phase B1: srx-ui on patched gpui 0.3.x"]
    Gpui -.->|"Non-TTY error or TTY fallback"| Tui["srx-tui (ratatui, under 30 MiB RSS)"]
    Kit -->|"Semantic View Patch"| Web["v0.3.0 srx-web (DOM, Canvas2D, web-sys WebGPU, max 2.0 MiB)"]
    Kit -->|"NormalizedTileGrid"| Tv["TV Shells (srx-ui kiosk, web?mode=tv, srx-mobile)"]
    Kit -.->|"Phase B2 only: ViewModels and UiIntent"| SrxGui["Conditional Phase B2: srx-gui (3 crates)"]
    Kit -.->|"Fallback if B fails"| Masonry["Candidate C: masonry 0.5.0"]
```

* **Phase B1 `gpui` boundary:** `srx-kit` emits logical ViewModels and receives `UiIntent`. For high-frequency `120 Hz` editor and PTY viewports, `srx-ui` mounts a custom `srx-grid` paint element that pulls visible slices directly from `srx-editor` (`HeightIndex`, `ropey`) and `PROT_READ` `PackedViewportFrameV1` (seqlock generation counter, `MAX_SEQLOCK_RETRIES = 4`; on exhaustion, drop stale frame and keep previous frame).
* **Single focus/IME/shortcut owner:** `srx-kit` owns `KeybindingResolver`, `OverlayDispatcher`, and `RenderGuard` assertions (instrumented inside `gpui`'s render hook); `gpui` handles OS focus, native CoreText/DirectWrite/`CosmicText` shapers, IME, and built-in `AccessKit`.
* **Logical persistence:** `UiStateStore` (`ui-state.v1.json`, `specs/surfaces.md:378-385`) keeps `schema_ver`, `repo_root_hash`, `mode`, `left_rail_open`, and adds `split_ratios: Vec<f32>` (with `.bak` rotation on decode error). `TransferManifest` stays canonically owned by `specs/proto.md` (cross-referenced at `specs/surfaces.md:376,1111`).
* **Backend enums:** Keep desktop [GpuBackend](https://github.com/SharbhDev/sharbh/blob/main/specs/surfaces.md) (`Metal`, `DirectX`, `Vulkan`, `VulkanLavapipe`, adding `Warp` for active Phase B1 Windows software fallback; defer `Cpu` for `vello_cpu` until Phase B2 triggers). Keep [WebRenderBackend](https://github.com/SharbhDev/sharbh/blob/main/specs/surfaces.md) (`WebGpu`, `Canvas2dFallback`) separate for `srx-web`.

### 2. Conditional Candidate B Architecture (`srx-gui` — Phase B2 Only)

If Phase B1 hits a Hard Fail and the `< 200 LOC` spike passes, Candidate B compiles into three crates maximum:

| Crate | Safety Attribute | Responsibilities and Wrapped Foundations |
| :--- | :--- | :--- |
| `srx-gui-core` | `#![forbid(unsafe_code)]` | Internal closed `SrxDisplayList` (10 flat ADE primitives: `FillRect`, `ShadowRect`, `HairlineRule`, `ClipPush`, `ClipPop`, `GlyphSlab`, `ShapedRun`, `ImeUnderline`, `AtlasQuad`, `CachedVectorTile`). Owner-scoped signals (chrome `< 10,000` nodes; disposed on pane morph) with cycle breaker. `taffy` (Flex/Grid), `parley` (text layout), `harfrust` (shape), `fontique` (OS font lookup), `GlyphRasterizer` trait (`swash` default), and `A11yNodeSpec`. |
| `srx-gui-render` | `#![forbid(unsafe_code)]` | Single-encoder compositor with strict clip/mask subpasses for interleaved inline widgets (`Zeta2` ghost text, Mermaid tiles, rounded pane clips). Band 0 cached `vello_hybrid` (`SparseStrips`; bounded VRAM cache) chrome; Band 1 instanced `GlyphGrid` (`R8`/`RGBA8` atlas); Band 2 `OverlayDispatcher` modals, IME, focus rings. Optional `cpu` feature (`vello_cpu` + `softbuffer`). |
| `srx-gui-platform` | `#![deny(unsafe_code)]` | OS leaf for `winit`, `raw-window-handle`, `accesskit_winit`, `rfd` (`xdg-portal`, zero `gtk3`), `fontconfig-parser`, clipboard quarantine, `PROT_READ` SHM maps (Windows `CreateFileMappingW` size check), and opt-in `unsafe` OS `GlyphRasterizer` mask leaf (`1x`-DPI). |

```mermaid
flowchart LR
    Models["srx-kit ViewModels and UiIntent"] --> Core["srx-gui-core (signals, taffy, parley, GlyphRasterizer)"]
    Platform["srx-gui-platform (winit, accesskit_winit, rfd, SHM, OS rasterizer)"] -->|"PROT_READ SHM and OS events"| Core
    Core -->|"UiIntent"| Models
    Core --> IR["Internal SrxDisplayList (10 flat primitives)"]
    IR --> Render["srx-gui-render (3-band wgpu, GlyphGrid, vello_hybrid or vello_cpu)"]
    Core -->|"TextRun and BufferRev CAS"| A11y["AccessKit Coalescer (0 ms input, 10-15 Hz stream)"]
    A11y --> Platform
    Render --> Sink["srx-kit UiTelemetrySink (.srxcap ring)"]
```

* **Core Phase B2 contracts (illustrative):**
  * `trait UiTelemetrySink { fn record(&self, event: UiTelemetryEvent); }` — events carry `GpuBackend`, adapter IDs, `is_software_fallback`, `device_lost_events`, `web_gpu_fallback_reason`, frame `p99`, and `RenderGuard` counts; rate limit `device_lost_events` to `1/s` after initial burst; pin the startup event outside the rotating `4 MiB` `.srxcap` ring (`<= 50 MiB` directory cap); run `K-INV-12` scrub before write; export via `srx doctor`.
  * `struct NormalizedTileGrid { cols: u8, rows: u8, tiles: Vec<TileSlot> }` where `TileSlot { id: TileId, col: u8, row: u8, col_span: u8, row_span: u8 }` — spanning-tile tie-break selects lowest `row`, then lowest `col`.
  * `trait GlyphRasterizer { fn rasterize(&mut self, glyph: GlyphKey) -> Option<RasterizedGlyph>; }` and `trait RenderBackend { fn submit_frame(&mut self, list: &SrxDisplayList, damage: &[DamageRect]) -> Result<(), RenderError>; }`.
* **Pull-based viewport and editable `AccessKit`:** Monospace ASCII/BMP lines use the instanced `GlyphGrid`. BiDi (`UAX #9`), double-width CJK, ZWJ emoji, combining Unicode marks, and ligatures promote per-line into a memoized `parley` cache. The editable `AccessKit` adapter maps `parley` visual clusters to `srx-editor` typed offsets (`CharOffset`/`ByteOffset`/`Utf16UnitOffset`), preserves stable `NodeId` values across morphs, and converts `ReplaceSelectedText`/`SetTextSelection` actions into `BufferRev`-checked `UiIntent` commands.
* **Compile-time check for 3-crate split:** Put `vello_cpu`/`softbuffer` behind an optional Cargo feature; split `srx-gui-core` further only if `cargo timings` exceeds `5 s` on incremental debug edits. Pin `wgpu`, `vello_hybrid`, and `vello_cpu` versions in lockstep inside `benches/gui/srx-gui/Cargo.toml`.
* **Phase B2 failure branches:**
  * If `winit` IME fails Open Question 1, drop **both** `srx-gui` and `masonry 0.5.0` (both use `winit`). Fork/patch `Apache-2.0` `gpui` or build a custom OS IME leaf.
  * If `swash` fails Open Question 2 (`1x`-DPI), proceed with Candidate B using the opt-in OS `GlyphRasterizer` mask leaf in `srx-gui-platform`.
  * If Candidates A, B, and C all fail, stop and escalate `ADR-0001`. Do not ship a failing renderer.

### 3. Single-Bundle `srx-web` (`v0.3.0`, Zero `wgpu`/`naga`)

> [!NOTE]
> **Amendment ([ADR-0010](../adr/0010-component-architecture.md)):** On `pn-web`, [component-architecture.md](./component-architecture.md) supersedes live interactive DOM chrome (`leptos`) with single-authority `SrxDisplayList` painting, a non-visual `sr-only` ARIA shadow mirror, and a hidden IME `<textarea>` under `style-src 'self'`.

`srx-web` renders only the instanced `GlyphGrid` on WebGPU (static vertex+fragment WGSL shader; zero compute shaders, zero `naga` translation).

* **Direct `web-sys` WebGPU shim:** Drive `navigator.gpu` via an isolated internal module (~400–800 LOC covering async `requestAdapter`/`requestDevice`, `device.lost`, `ResizeObserver`, shelf-packed atlas `writeTexture`, dynamic buffers, and Safari/Firefox quirks). Own the standalone WGSL shader inside `srx-web` (share with `srx-gui-render` only if Phase B2 triggers). Isolate `--cfg=web_sys_unstable_apis` in `benches/gui/web/.cargo/config.toml` (`RUSTFLAGS`) with pinned `web-sys = "0.3"` minor upgrades.
* **Bundle composition (`<= 2.0 MiB` gzip):** Semantic DOM chrome (`leptos` `MIT`), `Canvas2D` fallback (`< 200 KiB`), `web-sys` WebGPU `GlyphGrid` (`< 100 KiB`), `WebTransport`/`WebSocket` + `postcard` transport, and `srx-kit`. Propagate a non-default Cargo feature named **`native-ts`** (enabled by default in `srx-editor`; disabled via `default-features = false` in `srx-web`) through `srx-editor -> srx-kit -> srx-web` so native C grammars stay out of `wasm32`. CSP requires `'wasm-unsafe-eval'`.
* **PTY viewport accessibility/IME/`Cmd+F`:** Use a hidden DOM textarea overlay synchronized to the active caret for IME placement and paste, plus an ARIA live region and virtualized search hook (`Cmd+F` queries `srx-kit` text directly rather than pixel canvas).
* **`GPUDevice.lost` failover state machine:** On `loss #1`, attempt bounded adapter re-init (`<= 500 ms`) and atlas rebuild. On `loss #2` (or timeout), latch `Canvas2D` (`<= 1.5 s` measured from `loss #2` to first painted `Canvas2D` frame), preserve `WebSessionAuth` and `SessionManifest`, and record `web_gpu_fallback_reason` (`NoNavigatorGpu` | `AdapterInitFailed` | `DeviceLostTwice` | `UserForced`). Test with a test-only `window.__srxInjectGpuLoss()` hook calling `device.destroy()` in Playwright across Chromium, Firefox, and Safari.
* **Origin isolation, Worker CSP, and `/r/<slug>` relay bounds:** Document vs. Worker CSP split, `MediaStreamTrack.stop()` teardown, `SRX-WEB-E01`–`SRX-WEB-E05`, and `srx-relay` DoS caps are specified in [specs/surfaces.md](https://github.com/SharbhDev/sharbh/blob/main/specs/surfaces.md#68-origin-isolated-srx-web-appsharbhdev-v030) and [specs/collab.md](https://github.com/SharbhDev/sharbh/blob/main/specs/collab.md#65-ephemeral-web-peer-links-and-relay-dos-bounds-v030).

### 4. Adaptive Pacing, TV `NormalizedTileGrid`, and `v0.1.0` Telemetry

* **Demand-driven scheduler:** An event-driven `ControlFlow::Wait` clock adapts between `120 Hz` interactive, `15 Hz` background stream, `<= 2 Hz` TV wallboard, and `0 Hz` dormant (`< 0.5%` idle CPU).
* **TV `NormalizedTileGrid`:** `srx-kit::tv` guarantees Tarjan SCC reachability (`VER-SURF-50`), spatial directional monotonicity, deterministic spanning-tile tie-breaking, and dynamic focus retention when stale tiles (`MutedAsh STALE` after `60 s` offline) update. OLED pixel shift stays `<= 6 px` inside the `5%` overscan safe inset. `srx-web?mode=tv` enforces a `72 h` soak memory limit (`<= 120 MiB` slope).

## Alternatives Considered

All 29 libraries from [gui.md](./gui.md) Section 3 are accounted for below (direct technical rationales; zero unlinked maintainer attributions):

* **Adopted Phase B1 baseline (`1`):** `gpui 0.3.x` (`Apache-2.0`) — proven `120 Hz` editor speed (`176–234 MiB`) and built-in `AccessKit`; requires `scene.h` patch and `rscode/gpui-fast` exclusion.
* **Adopted `v0.3.0` Web DOM (`1`) & separate TUI (`1`):** `leptos` (`MIT`, `< 300 KiB` gzip fine-grained signals, stronger ecosystem than `sycamore`); `ratatui 0.30.x` (`MIT`, retained for `< 30 MiB` `srx-tui`).
* **Clean-room Web reference (`1`):** `sycamore` (`MIT`) — smaller ecosystem than `leptos` for DOM chrome.
* **Deferred / rejected native GPU finalists (`4`):**
  * `xilem`/`masonry 0.5.0` (`Apache-2.0`) — pre-1.0 churn and no proven PTY `GlyphGrid`; kept as Candidate C.
  * `iced 0.14+` (`MIT`) — Elm message cloning overhead and `wgpu 27` vs `31` version skew.
  * `floem` (`MIT`) — small maintainer pool; Lapce upstream sits in maintenance mode.
  * `rune` (`MIT`) — git-`rev` pinning fails `unknown-git = "deny"`; 25–60 min / 10 GB fat-LTO release builds.
* **Excluded for license, link, font, C++, or archive gates (`14` entries, `19` crates):** `slint` (`GPL-3.0`/attribution/paid kiosk), `dioxus`+`blitz` (`stylo` `MPL-2.0` and WebView ban), `tauri`/`wry` (`LGPL` `WebKitGTK`), `gtk4-rs`/`relm4` (`LGPL`), `fltk-rs` (`LGPL`), `cxx-qt` (`LGPL`/`GPL`), `azul`/`webrender` (`MPL-2.0`), `freya` (C++ Skia + codecs), `egui` (default `Ubuntu`/`OFL-1.1` fonts, weak CJK IME/BiDi), `makepad` (`OFL-1.1` fonts, weak `AccessKit`), `imgui-rs` (C++, zero `AccessKit`), `warpui` (`AGPL-3.0` repo proximity), `druid` (archived), `orbtk`/`conrod` (archived).
* **Excluded for maturity, compile cost, or architecture (`7` permissive crates):** `ribir` (heavy macros, unverified 100k-line editor), `vizia` (`femtovg` OpenGL legacy, slow pace), `kas` (small pool, no WebGPU/CPU strip path), `cushy` (experimental maturity), `bevy_ui` (3D engine idle/RSS overhead), `waterui` (early maturity, poor fit for `120 Hz` PTY), `yew` (VDOM footprint larger than `leptos`).
* **Rejected architectural paths:** Low-level `SrxDisplayList` above Phase B1 `gpui` (reduces `gpui` to quad renderer, forces premature layout/a11y); unconditional 3-candidate build (adds scope before `0D` tests `gpui`); dual-WASM `wgpu`/`naga` split for `srx-web` (unnecessary for vertex+fragment `GlyphGrid`); in-process `cpu-boot` in Stage-1 `gpui` (duplicates `srx-tui`); compute-shader legacy `vello` on main render loop (adds memory/`Lavapipe` overhead).

## Risks and Mitigations

| Risk | Impact / Failure Mode | Likelihood | Mitigation / Exit Trigger |
| :--- | :--- | :--- | :--- |
| Non-TTY desktop GPU reset (`3` in `60 s`) | Cannot attach `srx-tui` without a TTY; unsaved edits risk loss. | Medium | Flush dirty buffers to WAL; try `VulkanLavapipe`/`WARP`; without display + TTY exit non-zero logging `srx-tui` command; with display + failed SW fallback show crash-safe dialog. |
| `PackedViewportFrameV1` SHM torn read / hang | Corrupted frame or render-thread spin; Windows lacks `F_SEAL_SHRINK`. | Medium | Enforce seqlock generation counter with `MAX_SEQLOCK_RETRIES = 4` (drop stale frame, keep previous); validate mapping size on Windows. |
| Runtime `VulkanLavapipe` leak / crash | Offline `VER-SURF-30` misses runtime driver spike. | Low-Med | Enforce runtime RSS watchdog and `device_lost` counter triggering safe-exit dialog + WAL flush. |
| Phase B1 `gpui` paste quarantine / Wayland occlusion | Malicious HTML/image paste or WebView covering `Cedar` modal. | Medium | Wire `INV-GUI-02` sanitizer and `INV-GUI-08` `OverlayDispatcher` occlusion inside `crates/srx-ui/` during Phase B1 (verify in `0D` tests). |
| `scene.h` ABI drift on `gpui` upgrade | Silent Objective-C/Metal UB when removing `cbindgen`. | Medium | Require compile-time `size_of` and `offset_of!` assertions on every `gpui` bump ([adr/0001-ui.md](https://github.com/SharbhDev/sharbh/blob/main/adr/0001-ui.md)). |
| `web_sys_unstable_apis` breakage | Minor `web-sys` bump breaks `srx-web` build. | High | Isolate unstable calls inside one module, pin `web-sys`, and isolate `RUSTFLAGS` per target. |
| `srx-web` `<= 2.0 MiB` gzip overflow | `srx-editor`/`tree-sitter` C grammars breach core cap. | Medium | Disable `native-ts` through `srx-editor` -> `srx-kit` -> `srx-web`; enforce CI byte check per module on `cargo xtask package --target web`. |
| `wgpu`/`vello_hybrid` version skew | Phase B2 upgrade blocks CVE fixes. | High | Pin lockstep versions in `benches/gui/srx-gui/Cargo.toml` and keep `RenderBackend` trait narrow. |
| Compliant non-`OFL-1.1` test fonts missing | `W4`/`VER-SURF-36` CJK+ZWJ fixtures lack `MIT`/`Apache-2.0`/`CC0-1.0` fonts. | Medium | Fetch unbundled test fonts with pinned SHA-256 checksums at CI runtime if no allowlisted font covers ZWJ/CJK. |

## Non-Functional Requirements

* **Security and licenses:** Pass `cargo deny check licenses bans sources` (`0` violations, `unknown-git = "deny"`, `0BSD`/`MIT-0`/`BSL-1.0` rejected, `cargo tree -i zlib-rs` empty). Pass Linux `ldd` and `dlopen()` audit (`libvulkan.so.1`, `libwayland-client.so.0`, `libxkbcommon.so.0`, `libdbus-1.so.3`; zero `libgtk*`/`libwebkit*`/`libssl*`; `GLIBC <= 2.35`). Enforce `#![forbid(unsafe_code)]` on core crates and `#![deny(unsafe_code)]` on `srx-gui-platform`. Exclude `srx-drive` from release builds, check peer UID, and reject `0x0E00..0x0EFF` inside `srxd` (`INV-GUI-10`). Scrub `.srxcap` pre-write (`K-INV-12`), quarantine clipboard (`INV-GUI-02`), and occlude out-of-process `v0.2.0` `srx-webview` (`INV-GUI-08`).
* **Statistical benchmark protocol:** Run `N >= 5` independent launches (cold and warm cache separately), `N >= 1,000` steady frames, and `10,000` soak frames. Report `median`, `p95`, `p99`, and `IQR`. Discard runs with idle CV `> 10%` or thermal throttling.
* **Rollback:** `srx-kit` and `srx-proto` carry zero engine types. Rollback from `srx-gui` to `gpui` (or restart into `srx-tui`) requires no session-file migration.

## Detailed Implementation Plan

This plan has four phases: Phase A (Reconciliation and Kickoff), Phase B1 (mandatory `gpui` gate at Checkpoint `0D`), Phase B2 (conditional contingency), and `v0.3.0` (`srx-web` bundle and failover). Phase B2 does not run if Phase B1 passes. No production code changes occur until design review passes.

### Target Files to Create or Modify

#### Phase A — Normative Reconciliation and Kickoff Alignment

##### 1. [adr/0001-ui.md](https://github.com/SharbhDev/sharbh/blob/main/adr/0001-ui.md) and [adr/README.md](https://github.com/SharbhDev/sharbh/blob/main/adr/README.md) (Modify)
* **Type / Scope:** `ADR-0001` and ADR Index.
* **Proposed Changes:**
  * In `adr/0001-ui.md`: update `L18` to exact pinned `gpui 0.3.x`. Replace `sharbh-gpu` with `srx-gui` at `L43` and `L62`. Remove unqualified Stage-1 `cpu-boot` at `L48`. Replace dual-WASM `lazy WebGPU island` wording at `L51` with single-bundle `srx-web`.
  * Link [gui.md](./gui.md) and [renderer.md](./renderer.md).
  * Update the Exit Trigger (`L62`) to cite Phase B1 (`W1`–`W4`, `VER-SURF-06`, `VER-SURF-36`) and `Lavapipe` `VER-SURF-30`. Keep `Status: Accepted` on patched `gpui 0.3.x`.
  * In `adr/README.md`: update `L38` (`gpui 0.3.x`) and replace `sharbh-gpu` with `srx-gui` at `L51`.

##### 2. [specs/surfaces.md](https://github.com/SharbhDev/sharbh/blob/main/specs/surfaces.md) (Modify)
* **Type / Scope:** Multi-Surface Crate Specification (Normative).
* **Proposed Changes:**
  * Add `Warp` to `GpuBackend` (`L388-393`) for Phase B1 software fallback on Windows. Defer `Cpu` until Phase B2 triggers. Keep `WebRenderBackend` (`L746-749`) separate for `srx-web`.
  * Replace `gpui` `Entity<T>` and `cx.spawn` (`L972`), `INV-SURF-12` hardcoded `gpui` (`L1011`), and `TestAppContext` (`L1078`, `L1080`) with backend-neutral behavioral invariants. Verify them with `srx-kit` tests and `srx-drive`.
  * `L10`: Change crate count from `10` to `12` to include `srx-webview` and `srx-computer` from `L14`.
  * `L28`: Add `WARP` to `srx-ui` software fallback backends.
  * `L32` and `L957`: Replace `wgpu` and `<8 MB` with direct `web-sys` WebGPU and a `<= 2.0 MiB` single bundle.
  * `L111`: Replace `sharbh-gpu` with `srx-gui`.
  * `L112`: Change `<10 MB` to `<= 2.0 MiB`.
  * `L1013`: Update `INV-SURF-14` from `<250 MB` base RSS to `<= 180 MiB` PSS / `250 MiB` `VmRSS`.
  * `L1041`: Add `3`-in-`60 s` resets and `VER-SURF-30` failure to `VulkanLavapipe` safe handoff.
  * `L1094` (`VER-SURF-42`): Replace `<8 MB` and `SRI intact` with one `<= 2.0 MiB` bundle.
  * `L1115` (Section 5.1 prose): Replace `<= 2 MB gzip core, <8 MB CI cap` with `<= 2.0 MiB` single bundle plus `web-sys` WebGPU `GlyphGrid`.
  * Record the `UiTelemetrySink` trait contract (`record(&self, event: UiTelemetryEvent)`, pinned startup record, `1/s` rate limit, pre-write `K-INV-12` scrub, `srx doctor` export).
  * Record `NormalizedTileGrid` struct fields and spanning-tile tie-break (lowest `row`, then lowest `col`).
  * Update `UiStateStore` (`L378-385`) to add `split_ratios: Vec<f32>`. Cross-reference `specs/proto.md` for `TransferManifest` (`L376`, `L1111`).
  * Record the proposed `1x`-DPI extension to `VER-SURF-36` (`L1088`) and `MAX_SEQLOCK_RETRIES = 4` for `PackedViewportFrameV1`.

##### 3. [gui.md](./gui.md), [landscape.md](https://github.com/SharbhDev/sharbh/blob/main/design/landscape.md), [architecture.md](https://github.com/SharbhDev/sharbh/blob/main/design/architecture.md), [roadmap.md](https://github.com/SharbhDev/sharbh/blob/main/design/roadmap.md), [scripts/README.md](https://github.com/SharbhDev/sharbh/blob/main/scripts/README.md), and [INDEX.md](https://github.com/SharbhDev/sharbh/blob/main/dossiers/README.md) (Modify)
* **Type / Scope:** Design Banner, Glossary Mirror, Web Size-Limit Documents, and Index Status.
* **Proposed Changes:**
  * Set [gui.md](./gui.md) `L6` to `* **Status:** Superseded by [renderer.md](./renderer.md)`.
  * Correct [landscape.md](https://github.com/SharbhDev/sharbh/blob/main/design/landscape.md) `L650` to replace `parley` and `a11y widgets` with `CoreText / DirectWrite / CosmicTextSystem + swash` and `built-in AccessKit`.
  * Mirror Appendix A.2 `TN`s into [landscape.md](https://github.com/SharbhDev/sharbh/blob/main/design/landscape.md) Section 20 (`L840-937`).
  * Update `< 8 MB` Web notes in [architecture.md](https://github.com/SharbhDev/sharbh/blob/main/design/architecture.md) (`L392`), [roadmap.md](https://github.com/SharbhDev/sharbh/blob/main/design/roadmap.md) (`L160`), and [scripts/README.md](https://github.com/SharbhDev/sharbh/blob/main/scripts/README.md) (`L57`) to `<= 2.0 MiB`.
  * Update the description at [INDEX.md](https://github.com/SharbhDev/sharbh/blob/main/dossiers/README.md) `L26` once approved. Keep [roadmap.md](https://github.com/SharbhDev/sharbh/blob/main/design/roadmap.md) at `38 + 3 + 0 + 3 = 44` crates.

##### 4. `deny.toml`, `NOTICE`, and `.srx/ste-glossary.toml` (Modify — landed in `11fd9ed`; listed in [architecture.md](https://github.com/SharbhDev/sharbh/blob/main/design/architecture.md) `L403`, `L407`)
* **Type / Scope:** Kickoff Configuration and Attribution Files (already present on `main`).
* **Proposed Changes:**
  * In `deny.toml`: keep `CDLA-Permissive-2.0` restricted to `webpki-roots@>=0.26.11`, keep `ring` `[[licenses.clarify]]` and `[[licenses.exceptions]]`, keep `unknown-git = "deny"`, and confirm explicit `[bans].deny` entries for `openssl-sys`, `webpki-roots@<0.26.11`, `uniffi`, `cbindgen`, `bolero-kani`, `z3-sys`, and `zlib-rs` (Cargo features select `miniz_oxide`). Keep `0BSD`, `MIT-0`, and `BSL-1.0` excluded from `[licenses].allow`. Populate any remaining ICU4X `Unicode-3.0` exceptions from `Cargo.lock` at `0A`/`0D`.
  * In `NOTICE` (Modify): add matching `Unicode-3.0` attributions for every ICU4X data-table crate listed in `deny.toml`.
  * In `.srx/ste-glossary.toml`: keep `technical_names = [...]` and `technical_verbs = [...]` arrays per [AGENTS.md](https://github.com/SharbhDev/sharbh/blob/main/AGENTS.md) Section 4. Mirror Appendix A.2 `TN`s from `landscape.md` Section 20.

#### Phase B1 — Mandatory Checkpoint `0D` Baseline Gate (Candidate A Only)

##### 5. `0D` Surface Wiring and Isolated Candidate A Harness (Create / Modify at `0D`)
* **Type / Scope:** `0D` Production Seam plus Standalone Harness Outside Root `Cargo.toml`.
* **Exact Paths:**
  * `0D` production targets: `crates/srx-editor/Cargo.toml` (`native-ts` default feature), `crates/srx-kit/src/telemetry.rs` (`UiTelemetrySink`), `crates/srx-kit/src/tv.rs` (`NormalizedTileGrid`), `crates/srx-ui/src/grid.rs` (`srx-grid` paint element + SHM seqlock), `crates/srx-ui/src/clipboard.rs` (`INV-GUI-02`), `crates/srx-ui/src/overlay.rs` (`INV-GUI-08`).
  * Standalone harness workspace: `benches/gui/gpui/Cargo.toml`, `benches/gui/gpui/src/main.rs`, `benches/gui/gpui/vendor/gpui_platform_apple/build.rs`, `benches/gui/gpui/vendor/gpui_platform_apple/scene.h`, pure-Rust `benches/gui/fixtures/{Cargo.toml,src/main.rs}`, and `.gitignore` entry `benches/gui/out/`.
* **Proposed Changes:**
  * In `benches/gui/gpui/Cargo.toml`: declare `[workspace]` with `path = "../../../crates/srx-proto"` and `path = "../../../crates/srx-drive"`. Pin `gpui = "0.3"` and apply `[patch.crates-io]` to `vendor/gpui_platform_apple`.
  * In `benches/gui/fixtures`: generate the `120 MB` Rust fixture (`seed = 0x5352_5831`, line length `12–120` ASCII chars), `100k`-line ANSI/`OSC 133`/`OSC 7501` trace, and 50-file diff into `benches/gui/out/` via `cargo run --manifest-path benches/gui/fixtures/Cargo.toml`. Generate the mixed ASCII, CJK, and ZWJ corpus. Fetch unbundled CJK/ZWJ test fonts by SHA-256 checksum if no allowlisted font fits.
  * Run Tier-0 `cargo-deny`, `ldd`/`dlopen()`, `W1`–`W4`, `Lavapipe` `VER-SURF-30`, `VER-SURF-06`, and `VER-SURF-36`. Emit JSON verdict files (`candidate`, `host`, `git_rev`, `rustc`, `tier0_pass`, `metrics`, `hard_fail_breached`). Stop if all Phase B1 Hard Fail gates pass.

#### Phase B2 — Conditional Contingency (Only If Phase B1 Hits a Hard Fail)

##### 6. `benches/gui/spike-ime-dpi/Cargo.toml` and `benches/gui/spike-ime-dpi/src/main.rs` (Create Only If B1 Fails)
* **Type / Scope:** `< 200 LOC` Gate Spike.
* **Proposed Changes:** Test Open Questions 1 and 2 (`winit` IME and `swash` compared with an optional OS `GlyphRasterizer` leaf at `1x` DPI). Pass criteria: `0` `BufferRev` edits during CJK `preedit`, Vim Normal IME suspended within `1` keystroke, and `rscode/pixeldiff` stem-contrast delta `<= 5%` at `1x` DPI. If `winit` IME fails, drop both `srx-gui` and `masonry`. Then fork and patch `Apache-2.0` `gpui`.

##### 7. `benches/gui/srx-gui/` and Conditional `benches/gui/masonry/` (Create Only If Spike Passes)
* **Type / Scope:** Isolated Candidate B and Conditional Candidate C Workspaces.
* **Exact Paths:**
  * Candidate B: `benches/gui/srx-gui/Cargo.toml`, `benches/gui/srx-gui/crates/srx-gui-core/{Cargo.toml,src/lib.rs}`, `benches/gui/srx-gui/crates/srx-gui-render/{Cargo.toml,src/lib.rs}`, `benches/gui/srx-gui/crates/srx-gui-platform/{Cargo.toml,src/lib.rs}`.
  * Candidate C (only if Candidate B fails a Phase B1 Hard Fail while `winit` IME passes): `benches/gui/masonry/Cargo.toml`, `benches/gui/masonry/src/main.rs`.
* **Proposed Changes:** Pin lockstep versions for `wgpu`, `vello_hybrid`, `vello_cpu`, `softbuffer`, `taffy`, `parley`, `harfrust`, `fontique`, `swash`, `winit`, `accesskit_winit`, `rfd`, and `masonry` inside each `Cargo.lock`. Measure `W1`–`W4` and `VER-SURF-36` under the identical JSON gate schema. Keep them outside root `Cargo.toml` until `ADR-0001` selects a new backend (updating `roadmap.md` `44 -> 47`). If Candidates A, B, and C fail, escalate `ADR-0001`.

#### `v0.3.0` Milestone (`srx-web` Bundle and Failover)

##### 8. `crates/srx-xtask/src/package/web.rs` and `crates/srx-xtask/src/package/tv.rs` (Pure-Rust Packager — Landed)
* **Type / Scope:** Pure-Rust Web and TV Packagers (`cargo xtask package --target web|tv`).
* **Proposed Changes:**
  * In `crates/srx-xtask/src/package/web.rs`: accept `--stage-dir <dir>` to skip asset copies, tarball, `Containerfile`, and cleanup. Apply `wasm-opt -Oz` on both `trunk` and `wasm-bindgen` paths. Enforce `<= 1.5 MiB` (`1,572,864 B`) warning and `<= 2.0 MiB` (`2,097,152 B`) hard cap on `*.wasm`, `*.js`, and `*.html` separately from static assets. Assert zero `wgpu`, `naga`, and `vello` imports via `cargo tree --prefix none -p srx-web --target wasm32-unknown-unknown -e normal`.
  * In `crates/srx-xtask/src/package/tv.rs`: build `srx-ui` and call `web::package_web(..., Some(&web_stage))` in process. Do not duplicate `cargo build` or `wasm-bindgen`.

##### 9. `benches/gui/web/` (Create at `v0.3.0`)
* **Type / Scope:** `W5` Browser Size and Failover Harness.
* **Exact Paths:** `benches/gui/web/Cargo.toml`, `benches/gui/web/.cargo/config.toml` (`RUSTFLAGS="--cfg=web_sys_unstable_apis"`), `benches/gui/web/src/lib.rs`, `benches/gui/web/playwright.config.ts`.
* **Proposed Changes:** Build `srx-web` with `default-features = false` (`native-ts` off) and pinned `web-sys = "0.3"`. Run `wasm-opt -Oz` and `gzip -9`. Invoke `window.__srxInjectGpuLoss()` twice in Playwright across Chromium, Firefox, and Safari. Verify `Canvas2D` failover in `<= 1.5 s`, intact `WebSessionAuth` and `SessionManifest`, `Cmd+F`, and hidden-textarea IME.

### Verification Plan (By Phase)

* **Phase A (Document Verification):**
  * Run `cargo xtask docs sync` and `cargo xtask docs check`. Both must exit `0` (`version=0.0.1`, `crates=44`).
* **Phase B1 (`0D` Baseline Gate — Candidate A):**
  * Run `cargo deny --manifest-path benches/gui/gpui/Cargo.toml check licenses bans sources`.
  * Run `cargo tree --manifest-path benches/gui/gpui/Cargo.toml -i zlib-rs` (must return empty).
  * Run Linux `ldd`/`dlopen()` audits (`GLIBC <= 2.35`; zero `libgtk*`, `libwebkit*`, `libssl*`) and macOS `otool -L` (zero `libgtk*`, `libwebkit*`, `libssl*`).
  * Enforce `#![forbid(unsafe_code)]` on core crates and `#![deny(unsafe_code)]` on platform leaves.
  * Run `cargo clippy --manifest-path benches/gui/gpui/Cargo.toml --all-targets -- -D warnings`.
  * Run unit tests for `scene.h` ABI (`size_of` and `offset_of!`), SHM seqlock (`MAX_SEQLOCK_RETRIES = 4`), `ui-state.v1.json` version skew and `.bak` rotation (`VER-SURF-29`), `NormalizedTileGrid` (Tarjan SCC `VER-SURF-50`, monotonicity, spanning tie-break, `MutedAsh STALE` retention), `UiTelemetrySink` pre-write `K-INV-12` scrub, `INV-GUI-02` clipboard quarantine, `INV-GUI-08` Wayland occlusion, and CUJ 2 (`3`-in-`60 s`, all three display/TTY outcomes).
  * Verify all Phase B1 metrics match the `Target vs. Hard Fail Gate Table` in `Goals`.
* **Phase B2 (Conditional Contingency):**
  * Run the identical Tier-0, `clippy`, unit, and `W1`–`W4` suite with `--manifest-path benches/gui/srx-gui/Cargo.toml` (and `benches/gui/masonry/Cargo.toml` if triggered).
* **`v0.3.0` (`srx-web` and TV Kiosk):**
  * Run `cargo xtask package --target web --dry-run`, `cargo xtask package --target tv --dry-run`, and Playwright `W5` checks covering all four `web_gpu_fallback_reason` values (`NoNavigatorGpu`, `AdapterInitFailed`, `DeviceLostTwice`, `UserForced`).
  * Run `VER-SURF-49` (`72 h` TV soak within `<= 120 MiB` slope limit, `<= 6 px` OLED shift inside `5%` overscan inset).

## Future Improvements

* Extend `rscode/pixeldiff` to check `1x`-DPI stem contrast across CoreText, DirectWrite, and `swash`.
* Evaluate a headless KMS/DRM mode on Linux for `srx-ui --kiosk-tv`.

## Appendix: Reference Tables

### A.1 Benchmark Workloads (`W1`–`W5`) and Verification IDs

| ID | Definition |
| :--- | :--- |
| `W1` | **Cold Start and Idle:** Measure cold and warm launch to first window and ready frame. Measure `90 s` idle at `1440p`/`4K` and minimized dormant rate. |
| `W2` | **Keystroke Isolation:** Open 4 panes (generated `120 MB` Rust file, PTY, diff, subagent tree). Inject `500` keystrokes at `10 Hz` and verify zero untouched-pane repaints. |
| `W3` | **Concurrent PTY Flood:** Stream `100,000` ANSI, `OSC 133`, and `OSC 7501` lines while the user types in the editor and scrolls a 50-file diff. Keep `AccessKit` active. |
| `W4` | **Atlas Churn and Soak:** Scroll `10,000` frames of ASCII, CJK, ZWJ, and box glyphs. Run `50` layout morphs. Measure leak slope and observer count. |
| `W5` | **Web Failover (`v0.3.0`):** Compress `wasm32` (`wasm-opt -Oz`, `gzip -9`). Trigger `GPUDevice.lost` twice and measure `Canvas2D` failover (`<= 1.5 s`) in three browsers. |
| `VER-SURF-06` | Live `AccessKit` output coalesces to `10–15 Hz` under high PTY load. |
| `VER-SURF-26` | `50` `ThreadFirst <-> IdeFull` morphs leak `0` observers. |
| `VER-SURF-28` | Dormant or minimized desktop redraws at `0 Hz` and uses `< 0.5%` idle CPU. |
| `VER-SURF-29` | Saved `ui-state.v1.json` tolerates schema versions and rotates `.bak` on decode error. |
| `VER-SURF-30` | Leak slope for Linux software fallback stays `<= 5 MiB per 1,000 frames`. |
| `VER-SURF-36` | Verifies CJK IME `preedit` (no `BufferRev` edit), Vim Normal IME suspension, ZWJ graphemes, and `0 ms` input flush. *(Proposed Phase A extension: `1x`-DPI legibility.)* |
| `VER-SURF-42` | Verifies `srx-web` compressed payload (`<= 2.0 MiB` gzip) and zero excluded GPU compilers. |
| `VER-SURF-44` | Two `GPUDevice.lost` events switch `srx-web` to `Canvas2D` in `<= 1.5 s` with session intact. |
| `VER-SURF-49` | `72 h` TV soak stays within the `<= 120 MiB` slope limit and shows `MutedAsh STALE` after `60 s` offline. |
| `VER-SURF-50` | The D-pad focus graph for TV forms one reachable component. Tarjan SCC verifies this property. |

### A.2 Technical Names (`TN`)

| Technical Name (`TN`) | Definition |
| :--- | :--- |
| `ADE` | Agentic Development Environment: local-first editor, terminal, orchestrator, and verification workbench. |
| `Tier-0` | Mandatory hygiene gate (pass/fail) that runs before benchmarks (`cargo-deny`, Linux `ldd`, `dlopen()` audit). |
| `StranglerSeam` | Semantic boundary between `srx-kit` and UI hosts for host replacement without domain rewrites. |
| `SrxDisplayList` | Closed set of 10 flat ADE draw primitives inside `srx-gui` in conditional Phase B2. |
| `GlyphGrid` | Instanced cell-grid renderer for monospace PTY and code editor viewports. |
| `GlyphRasterizer` | Safe trait in `srx-gui-core` that converts shaped glyphs into atlas bitmaps (`swash` default). |
| `AccessKit` | Accessibility tree in Rust for macOS (`NSAccessibility`), Linux (`AT-SPI`), and Windows (`UIA`). |
| `A11yNodeSpec` | Compile-time trait bound that requires an accessibility role and label on each widget. |
| `Lavapipe` / `WARP` | Mesa CPU-emulated Vulkan (Linux) and Microsoft CPU-emulated DirectX (Windows). |
| `SparseStrips` / `cpu-boot` | Linebender strip-based 2D rasterizer (`vello_hybrid`/`vello_cpu`) and pure-CPU fallback for Phase B2 only. |
| `UiIntent` | Typed command that a UI host sends to `srx-kit`, separate from `srxd` RPC. |
| `RenderGuard` | `srx-kit` regression guard that verifies dirty-pane repaint counts and `0 Hz` dormant ticks. |
| `BufferRev` | Monotonic editor revision that increases on committed edits, not on temporary IME `preedit`. |
| `UiTelemetrySink` | Zero-dependency trait in `srx-kit` for metadata events (`v0.1.0` default implementation writes `.srxcap`). |
| `.srxcap` / `K-INV-12` | Local `4 MiB` metadata ring buffer (`<= 50 MiB` directory cap); `K-INV-12` removes secrets before each write. |
| `srx-proto` / `srx-drive` | Daemon RPC schema and development/CI harness over `0600` UDS / Named Pipe (`0x0E00..0x0EFF`, never TCP/WebSocket). |
| `SessionManifest` / `TransferManifest` / `WebSessionAuth` | Reconnect state for `srx-pty`, cross-surface handoff payload, and browser authentication token handle. |
| `OverlayDispatcher` / `KeybindingResolver` / `UiStateStore` | LIFO modal focus stack in `srx-kit` (`srx-webview` occlusion), shortcut dispatcher, and logical `ui-state.v1.json` store. |
| `WorkspaceMode` / `HeightIndex` / `TokenStore` | `ThreadFirst <-> IdeFull` layout modes, `srx-editor` row-height index, and `tree-sitter` token cache. |
| `PackedViewportFrameV1` | Read-only `#[repr(C)]` SHM frame that `srx-pty` produces for zero-copy viewport reads. |
| `NormalizedTileGrid` | Logical TV grid of discrete slots for focus graphs across Desktop, Web CSS, Android TV, and tvOS. |
| `OSC 133` / `OSC 7501` | Terminal escape markers for prompt/command/output zones (`133`) and program status (`7501`). |
| `MutedAsh STALE` / `clipboard quarantine` | TV offline badge after `60 s`; removes unsafe content from untrusted clipboard HTML and images before paste (`INV-GUI-02`). |

---

*Drafted with EGM*
