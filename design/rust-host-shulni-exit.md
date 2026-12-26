# Prangri (`pn`) Desktop Host Leaf (`pn-ffi`), Bidirectional `pn_host_spi`, and Staged Shulni Evolution

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Proposed
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-26
* **References:** [Architecture](./architecture.md) | [Roadmap](./roadmap.md) | [Component Architecture](./component-architecture.md) | [Renderer](./renderer.md) | [Dossiers Index](../dossiers/README.md) | [ADR-0001](../adr/0001-toolkit.md) | [ADR-0003](../adr/0003-shulni-exclusive.md) | [ADR-0004](../adr/0004-shulni-evolution.md) | [ADR-0006](../adr/0006-os-leaf-ime-dpi-a11y.md) | [ADR-0007](../adr/0007-airgap-proximity.md)

---

## Overview

This document defines the formal design for delivering native desktop rendering inside **Prangri (`pn`)** while keeping its ten core workspace crates zero-dependency, `#![forbid(unsafe_code)]`, and aligned with its staged **Shulni (`.sn`)** evolution.

On `origin/main` (`1e1cf88`), Prangri ships:

* Ten zero-dependency, `#![forbid(unsafe_code)]` Rust workspace oracle crates (`pn-core`, `pn-diff`, `pn-layout`, `pn-platform`, `pn-render`, `pn-sbc`, `pn-seam`, `pn-shell`, `pn-web`, `pn-widgets`).
* Twenty Shulni (`.sn`) modules and packages (`10` `wave2/` modules and `10` `wave3/` packages) at `SRX_ABI_VERSION = 1u`, closing `SN-PREREQ-1..3` on fixed `SBC_SLAB` capacities.
* An excluded `#![deny(unsafe_code)]` leaf crate (`crates/pn-ffi`) with `os_leaf.rs` (`ADR-0006` contracts), `SRX_CORE_BACKEND` rollback switches, and opt-in `link-wave2` / `link-wave3` features.
* Twenty-two live verification gates (`.srx/gates.yaml`), `22` contemporary GUI toolkit dossiers (`dossiers/`), and `12` read-only upstream reference submodules (`third_party/`).

Four locked decisions govern this design:

1. **Single-leaf desktop host boundary:** Place modular permissive Rust desktop leaf crates inside existing `crates/pn-ffi` behind an opt-in `desktop-host` Cargo feature with a scoped host `deny.toml` policy. Keep the ten core workspace crates zero-dependency and `#![forbid(unsafe_code)]`.
2. **Track A Sharbh semantic seam:** Drop the `SrxDisplayList -> GPUI` paint adapter and multi-file `.rs` widget export. Keep Sharbh Track A native on patched `gpui 0.3.x` behind semantic `StranglerSeam`, sharing only generated `brand/tokens.toml` values and zero-dependency invariant micro-kernels (`sanitize`, `EscPrecedence`, `300 ms` modal cooldown) until Prangri's desktop host beats GPUI.
3. **Stage 1 normative, Stage 2 gated:** Keep [ADR-0004](../adr/0004-shulni-evolution.md) normative through `v1.0` (pure `.sn` core running on replaceable Rust or C platform leaves). Track Stage 2 native `.sn` OS, GPU, IME, and Web leaves as a gated future RFC requiring `SN-INTEROP-1..4` and measured per-leaf wins.
4. **Private preview until gates pass:** Keep all crates `publish = false` until `G14` SBC hardware gates and desktop `W1`–`W4` plus `VER-SURF-36` beat-gates pass.

Next free governance identifiers on `origin/main` (`1e1cf88`) are **`ADR-0012`**, **`e-pn11`**, and **`PN-F-038`**.

---

## The Problem

Five engineering gaps on `origin/main` prevent Prangri from rendering real native desktop windows, beating `gpui 0.3.x`, and migrating desktop workloads into Shulni (`.sn`):

1. **No live desktop OS runtime today:** The ten workspace crates run deterministic software compositors, fixed `8x16` cell grids, and PPM diff harnesses. They do not open live OS windows, drive GPU or CPU swapchains, shape proportional or CJK text, or connect live `AccessKit` trees. `DEFERRED.md` still lacks measured desktop `W1`–`W4` and live IME / `1x`-DPI proofs.
2. **Outbound-only `SrxDisplayList` lacks a text-metrics back-channel:** `DisplayOp::GlyphSlab` stores `(glyph_offset, glyph_len)` and `DisplayOp::ShapedRun` stores an opaque `run_id: u64`. Without a zero-dependency `TextMetricsOracle` contract, `pn-layout` and `pn-widgets` cannot query shaped advance widths, caret positions, or mouse hit-test offsets without pulling shaping crates into the zero-dependency core.
3. **Core `deny.toml` blocks production desktop leaf crates:** Root `deny.toml` (`all-features = true`) allows only `8` SPDX licenses (rejecting `Unicode-3.0` and `Zlib`) and bans `zbus` globally (`ADR-0007` zero-BLE wall). Every major modular Rust desktop leaf (`winit`, `wgpu`, `vello`, `parley`, `cosmic-text`, `accesskit_winit`) fails root `deny.toml` unless isolated under a scoped opt-in host policy in `crates/pn-ffi`.
4. **Fixed `SBC_SLAB` Wave 3 caps do not fit desktop ADE workloads:** Existing `wave3/` packages compile cleanly at `SRX_ABI_VERSION = 1u`, but fixed inline capacities (`CodeEditor128`, `UnifiedDiff64`, `Palette32`) cannot hold `120 MB` Rust files, `100k` PTY lines, or `50`-file diffs. Stage 1 desktop migration requires growable caller-owned `DESKTOP_ARENA` slabs (`SRX_ABI_VERSION = 2u`) coexisting with frozen `v1` `SBC_SLAB`.
5. **Cross-repo widget copying and `SrxDisplayList -> GPUI` fail safety and dependency closure:** `crates/pn-widgets` imports `pn-core`, `pn-layout`, and `pn-sbc`. Copying `.rs` widget files into Sharbh without Cargo imports fails to compile, breaks Band 2 `SafetyModal` sealing (`INV-GUI-08`) inside GPUI's outer scene graph, and deadlocks `P-06` Rust oracle deletion during Stage 1.

---

## Goals

* **Opt-in `pn-ffi` `desktop-host` behind `pn_host_spi`:** Add a four-part stateless host interface (`WindowInputLeaf`, `GpuRasterLeaf`, `TextShapeLeaf`, `A11yLeaf`) inside `crates/pn-ffi` (`--features desktop-host`) keeping default `pn-ffi` and all ten core crates zero-dependency and `#![forbid(unsafe_code)]` (core) / `#![deny(unsafe_code)]` (`pn-ffi`).
* **Zero-dependency `TextMetricsOracle`:** Define a flat-slab-friendly measurement interface inside `pn-core` so `FixedCellOracle` serves SBC and CI replay (`0 B` overhead, `Target`), while `TextShapeLeaf` serves desktop shaping with `run_id` caching and zero double-shaping.
* **Scoped host `deny.toml` and three-OS CI:** Keep root `deny.toml` unchanged for core, SBC, and Web builds. Add a scoped host `deny.toml` covering `--features desktop-host` plus CI checks (`cargo deny`, `ldd` / `otool -L`, tests) on `ubuntu-latest`, `macos-latest`, and `windows-latest`.
* **Deterministic Track A Sharbh export (zero Cargo crate imports):** Provide an explicit `--out <dir>` pure-Rust exporter (`cargo xtask export-sharbh --out <dir>`) that emits read-only generated tokens (from `brand/tokens.toml`) and approved zero-dependency invariant micro-kernels with a SHA-256 sync manifest. Never hardcode sibling directory paths.
* **Dual-ABI Stage 1 `.sn` coexistence:** Keep `SBC_SLAB` frozen at `SRX_ABI_VERSION = 1u` while defining growable caller-owned `DESKTOP_ARENA` slabs (`SRX_ABI_VERSION = 2u`) for Stage 1 desktop `.sn` modules, verified at `N >= 10,000` soak frames (`0` digest mismatches, C11 UBSan clean, `p99 <= 8.33 ms`, `Target`).
* **Runtime provenance and `0 Hz` observability:** Emit active backend tag and export manifest SHA-256 into `RingTelemetrySink` (scrubbed via `scrub_k_inv_12`), plus zero-allocation `HostFrameTelemetry` (`present_us`, `wake_reason`, `dropped_ops`, `glyph_buf_truncations`, `band2_ops_rendered`, `device_lost_count`).
* **Split graduation gates:** Separate Desktop Graduation (`W1`–`W4`, `VER-SURF-06`, `VER-SURF-30`, `VER-SURF-36` across macOS, Linux, and Windows, `N >= 5` statistical runs, plus Sharbh `P-12` amendment ADR) from Web `W5` (`<= 2.0 MiB` gzip, `<= 1.5 s` failover, `Target`). Keep `publish = false` until `G14` and desktop graduation gates pass.

---

## Non-Goals

* Depending on monolithic `gpui` or `rune` runtime crates inside Prangri's workspace or shipping toolkit.
* Placing `SrxDisplayList` above Sharbh Track A `gpui 0.3.x`.
* Copying multi-file `pn-widgets` `.rs` trees into Sharbh without Cargo imports.
* Creating a separate excluded `crates/pn-host-desktop` crate alongside `crates/pn-ffi`.
* Publishing unstable `0.x` Rust crates on `crates.io` before `G14` SBC and desktop `W1`–`W4` + `VER-SURF-36` beat-gates pass.
* Committing Stage 2 zero-Rust native `.sn` OS, GPU, IME, or Web drivers onto the `v1.0` roadmap.
* Relaxing `<= 32 MiB` SBC `VmRSS` (`Target`), `<= 2.0 MiB` Web gzip (`Target`), `0 Hz` idle dormancy (`Target`), or Band 2 `SafetyModal` sealing (`INV-GUI-08`).

---

## Open Questions

All three architecture questions were resolved on 2026-12-26 and folded into the Technical Plan below:

* **Resolved — Linux Accessibility IPC (`ADR-0007`):** Use `accesskit_unix` via a scoped non-BLE `zbus` allowance restricted to `crates/pn-ffi --features desktop-host`; keep `btleplug`, `bluer`, `libdbus-sys`, and `objc2-core-bluetooth` banned everywhere.
* **Resolved — Initial `GpuRasterLeaf` stack:** Spike CPU-first (`softbuffer` + `tiny-skia` / `vello_cpu`) to verify IME, `1x`-DPI, and `0 Hz` dormancy, then benchmark `blade-graphics` against `wgpu` + `vello_hybrid` behind `GpuRasterLeaf` while retaining the CPU path as `CUJ 2` fallback.
* **Resolved — Track A Sharbh export payload:** Emit `brand/tokens.toml` constants plus zero-dependency pure invariant micro-kernels (`sanitize`, `EscPrecedence`, `300 ms` modal cooldown) with a deterministic SHA-256 manifest via `cargo xtask export-sharbh --out <dir>`.

---

## Critical User Journeys (CUJs)

### CUJ 1: Native Desktop Launch, `120 Hz` Typing, CJK IME, and `0 Hz` Dormancy

* **Given:** A developer launches `srx-gui` linked with `pn-ffi --features desktop-host` on macOS, Linux (Wayland/X11), or Windows with a `120 MB` file open (`Target`: `<= 180 MiB` idle PSS, `p99 <= 12 ms`).
* **When:** The user types ASCII and CJK IME preedit sequences, resizes across `1x` and `2x` DPI displays, and stops interacting for `90 s`.
* **Then:** `TextMetricsOracle` supplies cached `run_id` advance widths and caret geometry (`VER-SURF-36`), `BufferRev` stays frozen during preedit, `SafetyModal` remains unoccludable in Band 2, and `HostFrameTelemetry` records `0 Hz` wake rate and `< 0.5%` CPU (`Target`) when dormant.

### CUJ 2: GPU Device Loss and CPU Raster Fallback

* **Given:** A desktop session is active with an open document and an unminimized Band 2 `SafetyModal`.
* **When:** The GPU driver resets or fails surface creation (`device_lost_count` increments).
* **Then:** `GpuRasterLeaf` switches cleanly to the CPU fallback path without dropping session state, losing typed drafts, or allowing Band 0/1 ops to occlude the Band 2 `SafetyModal`, and logs the failover event in `RingTelemetrySink`.

### CUJ 3: Deterministic Track A Sharbh Export (Zero Cargo Crate Imports)

* **Given:** Sharbh Track A runs natively on patched `gpui 0.3.x` behind `StranglerSeam` in a separate repository or CI runner.
* **When:** A maintainer runs `cargo xtask export-sharbh --out <target-dir>` inside Prangri and verifies the generated SHA-256 manifest in Sharbh CI.
* **Then:** The exported files compile with zero `pn-*` Cargo dependencies, match the manifest digests bit-for-bit, contain zero edits drifting from Prangri canon, and require zero hardcoded sibling paths.

### CUJ 4: Stage 1 `.sn` Core Parity Soak and One-Restart Rollback

* **Given:** Desktop `DESKTOP_ARENA` v2 `.sn` modules run behind `pn-ffi` `desktop-host` alongside the Rust core oracle.
* **When:** CI executes `SRX_CORE_BACKEND=dual` across `N >= 10,000` soak frames, flips default to `shulni`, and tests one-restart rollback to `SRX_CORE_BACKEND=rust` and `SRX_DESKTOP_HOST=gpui`.
* **Then:** Dual-run reports `0` `SrxDisplayList` or FNV-1a digest mismatches, C11 UBSan stays clean, `ui-state.v1.json` (`.bak` rotation per `VER-SURF-29`) and WAL drafts survive every restart, and duplicate Rust core code is deleted only after soak passes (`P-06`).

---

## Technical Plan (Architecture)

### 1. Crate Boundary and Additive Feature Isolation

The ten core workspace crates remain zero-dependency and `#![forbid(unsafe_code)]`. All OS windowing, GPU/CPU rasterization, text shaping, accessibility bridges, and `.sn` C11 `extern "C"` calls stay isolated inside `crates/pn-ffi` (`#![deny(unsafe_code)]`, excluded from root `[workspace].members`, with its own `[workspace]` and `Cargo.lock`).

* **Default `pn-ffi`:** Zero external dependencies (preserves current `os_leaf.rs`, ABI mirrors, and `rollback.rs` checks).
* **`--features link-wave2` / `link-wave3`:** Links generated Shulni C11 objects (`SBC_SLAB` v1 today, `DESKTOP_ARENA` v2 in Stage 1).
* **`--features desktop-host`:** Opt-in feature pulling modular permissive Rust desktop leaf crates behind `pn_host_spi` and audited by `crates/pn-ffi/deny.desktop-host.toml`.

```mermaid
flowchart TD
    Host["Sharbh Track A (gpui) or App"] --> Seam["StranglerSeam (ViewModel/UiIntent)"]
    Exp["xtask export-sharbh (--out dir)"] --> Host
    Seam --> Core["Pure Core (10 crates or .sn v2)"]
    Core --> Oracle["TextMetricsOracle (pn-core)"]
    Core --> IR["SrxDisplayList + glyph_buf"]
    IR --> Spi["pn_host_spi (pn-ffi desktop-host)"]
    Oracle --> Txt["TextShapeLeaf (parley/swash)"]
    Spi --> Win["WindowInputLeaf (winit + IME)"]
    Spi --> Gpu["GpuRasterLeaf (CPU then GPU)"]
    Spi --> Txt
    Spi --> A11y["A11yLeaf (accesskit_winit)"]
```

### 2. Four-Part Bidirectional `pn_host_spi` Contract

Every desktop leaf behind `crates/pn-ffi/src/desktop_host/` is **stateless with respect to UI policy**. Focus rules, `EscPrecedence`, `300 ms` modal cooldown, `PointerCapture`, and `FramePacer` timers stay strictly inside the pure core (`pn-core`, `pn-layout`, `pn-widgets`, or Stage 1 `.sn`).

| Sub-SPI | Direction | Payload & Responsibilities | Leaf Crates (`desktop-host`) |
| :--- | :--- | :--- | :--- |
| **`WindowInputLeaf`** | Bidirectional | Opens OS window, translates OS events into `pn_core::WidgetEvent`, delivers IME preedit/commit/cancel (`NSTextInputClient`, `zwp_text_input_v3`, Windows TSF), applies `ImeCandidateRect`, sets cursor kind, quarantines clipboard bytes (`INV-GUI-02`), and sleeps until `next_deadline_us` (`0 Hz` idle). | `winit` |
| **`GpuRasterLeaf`** | Outbound | Presents `SrxDisplayList` + shared `glyph_buf` + `shaped_runs` + atlas/tile slabs into a window surface; tracks `device_lost_count` and falls back to CPU path without dropping session state or Band 2 sealing (`CUJ 2`). | Phase 1: `softbuffer` + `tiny-skia` / `vello_cpu`. Phase 2 benchmark: `blade-graphics` vs. `wgpu` + `vello_hybrid`. |
| **`TextShapeLeaf`** | Bidirectional | Discovers fallback fonts, shapes complex/CJK/BiDi runs, caches shaped buffers by `run_id: u64`, serves `TextMetricsOracle` queries during layout, and rasterizes `1x`-DPI legible glyphs (`VER-SURF-36`). | `parley` + `harfrust` + `skrifa` / `swash` |
| **`A11yLeaf`** | Bidirectional | Publishes pull-only `AriaMirrorSnapshot` (`16` roles, `scrub_k_inv_12` scrubbed, `inert` outside Band 2 when `SafetyModal` is active) to OS assistive tech (`VER-SURF-06`). | `accesskit` + `accesskit_winit` (`accesskit_unix` on Linux) |

### 3. Zero-Dependency `TextMetricsOracle` (`pn-core`)

To keep layout and hit-testing accurate for proportional and CJK text without pulling shaping crates into zero-dependency core crates, `pn-core` defines a minimal flat-slab-compatible oracle interface:

* `shape_and_measure(text_utf8: &str, style_id: u16) -> ShapedMetrics { run_id: u64, width_px: u32, height_px: u32, baseline_px: u32 }`
* `caret_x(run_id: u64, byte_offset: u32) -> u32`
* `hit_test_x(run_id: u64, x_px: u32) -> u32`

Each surface binds its own oracle implementation:

* **`pn-sbc` and deterministic CI replay:** `FixedCellOracle` (`8x16` cells, `0 B` heap overhead, `Target`).
* **`pn-ffi --features desktop-host`:** `TextShapeLeaf` caches each shaped glyph run under `run_id`, so layout and paint share one shaping pass (zero double-shaping).
* **`pn-web`:** Monospace fast-path or browser measurement adapter.

### 4. Scoped Host `deny.toml` and Supply-Chain Isolation

Root `deny.toml` stays unchanged for all ten workspace crates, `pn-sbc`, `pn-web`, and default `pn-ffi`. A new `crates/pn-ffi/deny.desktop-host.toml` governs `--features desktop-host` only:

* **Scoped additions:** Allow `Unicode-3.0` (ICU4X / `harfrust` / `unicode-ident`) and `Zlib` (`foldhash` / `slotmap`) with corresponding attribution notices in `NOTICE`; allow `zbus` strictly for `accesskit_unix` (AT-SPI2).
* **Retained global bans:** Keep `btleplug`, `bluer`, `libdbus-sys`, `objc2-core-bluetooth`, `srx-pqc-sys`, `cbindgen`, `uniffi`, `gtk4-sys`, `webkit2gtk-sys`, `fltk-sys`, `zlib-rs`, `openssl-sys`, `native-tls`, `aws-lc-*`, `GPL`, `AGPL`, `LGPL`, `MPL-2.0`, and `OFL-1.1` banned across all manifests.
* **Three-OS CI verification:** Add `.github/workflows/ci.yml` jobs for `crates/pn-ffi --features desktop-host` on `ubuntu-latest`, `macos-latest`, and `windows-latest`, running `cargo deny`, `cargo test`, and dynamic-library allowlist checks (`ldd` / `otool -L` verifying zero `libgtk*`, `libwebkit*`, or `libssl*`).

### 5. Track A Sharbh Exporter (`cargo xtask export-sharbh --out <dir>`)

A new pure-Rust subcommand in `crates/pn-xtask` (reusing `crates/pn-xtask/src/sha256.rs`) exports self-contained, zero-dependency files to an explicit caller-supplied `--out <dir>` path (never hardcoded sibling paths):

* **`tokens.rs`:** Generated constants from `brand/tokens.toml` (`prangri-dark` and `prangri-light` quantized semantic tokens, matching `pn-sbc` / `ComponentTokens`).
* **`invariants.rs`:** Generated zero-dependency pure invariant micro-kernels extracted from canonical single-source Rust modules:
  * `is_unsafe_ui_char` / `strip_unsafe_ui_chars` (blocking C0/C1, bidi overrides, zero-width controls, and `U+E0000..=U+E007F`).
  * `EscPrecedence` step-order decision function (blocking bypass while an unminimized `SafetyModal` is active).
  * `modal_cooldown_ready(mount_ms, now_ms, cooldown_ms)` (`300 ms` lazy cooldown with clock-regression re-anchor).
* **`manifest.json`:** Sorted deterministic SHA-256 lock containing `schema_version`, `prangri_version`, `prangri_git_sha`, and per-file `[(src_path, dst_path, sha256)]`. Every emitted `.rs` file starts with a `// GENERATED BY cargo xtask export-sharbh — DO NOT EDIT` provenance header.
* **Verification:** Add `cargo xtask export-sharbh --check --out <dir>` so both Prangri and Sharbh CI detect drift, missing files, or local edits immediately.

### 6. Dual-ABI Stage 1 `.sn` Coexistence (`SBC_SLAB` v1 + `DESKTOP_ARENA` v2)

* **`SBC_SLAB` (`SRX_ABI_VERSION = 1u`):** Frozen as-is for all `10` existing `wave3/` packages (`CodeEditor128`, `UnifiedDiff64`, `Palette32`, `IntentRing256`) and `G13`/`G14` `512 MiB` SBC targets.
* **`DESKTOP_ARENA` (`SRX_ABI_VERSION = 2u`):** Additive caller-owned growable slab ABI for Stage 1 desktop `.sn` modules handling `120 MB` files, `100k` PTY lines, and `50`-file diffs. Crosses the FFI seam strictly via opaque `u32`/`u64` handles and slice offsets (`offset`, `len`, `cap`), zero raw heap pointers, and `_Static_assert` header locks tracked in `.srx/abi-golden.yaml`.
* **No premature Rust deletion:** Keep Rust core oracle crates alive during `SRX_CORE_BACKEND=dual` soak (`N >= 10,000` frames, `0` `SrxDisplayList` or FNV-1a digest mismatches, C11 UBSan clean, `p99 <= 8.33 ms` `Target`). Delete duplicate Rust core modules only after soak clears and `export-sharbh` micro-kernels remain sourced cleanly (`P-06`).

### 7. Runtime Provenance, `HostFrameTelemetry`, and Rollback

* **Provenance tag:** Emit active backend (`gpui` | `pn-host-rust` | `pn-host-sn-stage1` | `dual`) and `manifest.json` SHA-256 into `RingTelemetrySink`, scrubbed via `scrub_k_inv_12`.
* **Zero-allocation `HostFrameTelemetry`:** One fixed POD record per frame tracking `present_us: u32`, `wake_reason: u8` (`0` = dormant, `1` = input, `2` = ime, `3` = daemon_push, `4` = timer_deadline, `5` = resize_dpi, `6` = device_lost), `dropped_ops: u32`, `glyph_buf_truncations: u32`, `band2_ops_rendered: u32`, and `device_lost_count: u16`.
* **One-restart rollback:** `SRX_CORE_BACKEND=rust|shulni|dual` and `SRX_DESKTOP_HOST=gpui|prangri` share `ui-state.v1.json` (`.bak` rotation per `VER-SURF-29`) and WAL draft recovery. `catch_unwind` maps Rust panics across C11 calls to `SRX_FFI_PANIC_STATUS` without crashing the host daemon.

### 8. Clean-Room Pattern Extraction from `third_party/` Reference Submodules (`22` Dossiers)

All `12` forked upstream reference repos sit read-only under `third_party/` (outside workspace compilation, `sbom`, and `pn-site` JS scanning). Patterns absorbed clean-room without direct crate linkage:

* **`gpui` / `gpui-kit`:** `120 Hz` instanced glyph/box batching (`GpuRasterLeaf`), docking and virtual-table ergonomics.
* **`rune`:** `cpu-boot` software fallback (`CUJ 2`) and headless gate driver (`srx-gui gates`).
* **`xilem` / `masonry`:** Medium-grained diffing and modular `vello`/`parley`/`accesskit` leaf separation (`pn_host_spi`).
* **`iced` / `floem`:** Typed single-queue commands (`WidgetAction -> UiIntent`) and fine-grained `SignalGraph` updates (`0 Hz` idle).
* **`makepad` / `vizia` / `ribir`:** Instanced SDF batching, semantic token cascade (`ComponentTokens`), and headless state/view separation.
* **`freya` / `dioxus` / `blitz` / `waterui`:** Structured `AccessKit` tree emission (`AriaMirrorNode`), native-DOM `sr-only` mirror (`pn-web`), and concise future `.sn` declarative view ideas.

---

## Alternatives Considered

### Alternative A: Building Prangri Directly on Monolithic `gpui`

* **Pros:** Mature `120 Hz` desktop rendering, native OS IME, `AccessKit`, and `Apache-2.0` licensing.
* **Cons:** Reported `~23 MB` compressed WASM (`> 10x` the `<= 2.0 MiB` Web cap, `Target`), `MPL-2.0` `cbindgen` patch burden, `Entity<T>` observer-leak hazards (`VER-SURF-26`), no `<= 32 MiB` SBC/CPU path (`Target`), and locks component APIs to Rust GPUI traits.
* **Reason for Rejection:** Rejected during ideation. Track A Sharbh stays on patched `gpui 0.3.x` behind `StranglerSeam`, while Prangri keeps its own core and `SrxDisplayList`.

### Alternative B: Building Prangri Directly on `anomalyco/rune`

* **Pros:** Purpose-built ADE architecture with `cpu-boot` fallback and `rune-drive` headless testing under `MIT`.
* **Cons:** `76`-crate workspace, git-pinned dependencies failing `unknown-git = "deny"`, `25–60 min` / `10 GB` fat-LTO builds (`dossiers/rune/README.md`), tight coupling to `opencode-desktop`, and no SBC floor.
* **Reason for Rejection:** Rejected during ideation. Only clean-room patterns (`cpu-boot` fallback and headless gate driver) carry over.

### Alternative C: Relaxing Zero-Dependency, SBC, and Web Budgets Globally

* **Pros:** Fastest short-term way to pull desktop crates directly into existing `pn-*` workspace crates.
* **Cons:** Breaks the `<= 32 MiB` SBC `VmRSS` floor (`Target`), breaks the `<= 2.0 MiB` Web gzip cap (`Target`), breaks `22/22` verification gates, and destroys Prangri's Misery-Floor wedge.
* **Reason for Rejection:** Rejected during ideation. All external desktop leaf dependencies stay confined to `crates/pn-ffi --features desktop-host`.

### Alternative D: Importing `pn-widgets` into Sharbh via Cargo Path/Git Dependency

* **Pros:** Avoids writing a source exporter and guarantees compile-time Rust type sharing.
* **Cons:** Couples Sharbh's Cargo graph directly to Prangri's internal crates before graduation and complicates future Stage 1 `.sn` core migration.
* **Reason for Rejection:** Rejected by author: wants code-level component/invariant distribution without Cargo crate imports into Sharbh.

### Alternative E: `SrxDisplayList -> GPUI` Adapter with Multi-File `.rs` Widget Export

* **Pros:** Attempts to render full `pn-widgets` components inside Track A `gpui 0.3.x` before desktop graduation.
* **Cons:** Contradicts [Renderer](./renderer.md), breaks Band 2 `SafetyModal` sealing (`INV-GUI-08`) inside GPUI's outer scene graph, fails dependency closure (`pn-widgets` imports `pn-core`, `pn-layout`, `pn-sbc`), renders blank text before `PaintContext` lands, doubles layout (`LayoutTree` + GPUI `taffy`), requires lossy UTF-16 IME and `AccessKit` translation, and deadlocks `P-06` Rust deletion during Stage 1.
* **Reason for Rejection:** Rejected by author (locked ideation decision). Replaced by semantic `StranglerSeam` plus `cargo xtask export-sharbh --out <dir>` (`tokens.rs` + `invariants.rs`).

### Alternative F: Exporting GPUI-Native `.rs` Components Instead of `SrxDisplayList`

* **Pros:** Simple short-term integration with Track A `gpui 0.3.x`.
* **Cons:** Breaks single visual authority (`SrxDisplayList`) and forces a full rewrite when moving to `pn-ffi` `desktop-host` and Stage 1 Shulni (`.sn`).
* **Reason for Rejection:** Rejected by author during ideation.

### Alternative G: Separate Excluded `crates/pn-host-desktop` Crate

* **Pros:** Isolates crates.io desktop dependencies outside `crates/pn-ffi`'s manifest.
* **Cons:** Duplicates `crates/pn-ffi` (`os_leaf.rs`, `rollback.rs`) and violates the single `#![deny(unsafe_code)]` leaf rule in [ADR-0004](../adr/0004-shulni-evolution.md), [ADR-0006](../adr/0006-os-leaf-ime-dpi-a11y.md), and `P-02`.
* **Reason for Rejection:** Rejected by author (locked ideation decision). Opt-in `--features desktop-host` inside `crates/pn-ffi` keeps one auditable leaf crate.

### Alternative H: Committing Stage 2 Zero-Rust Native `.sn` Leaves Onto `v1.0`

* **Pros:** Eliminates Rust runtime dependencies across OS, GPU, IME, and Web layers earlier in theory.
* **Cons:** Escalates to an estimated `5–10` person-years of Objective-C/COM/Wayland/GPU driver churn, enlarges the `srx-sn` TCB, threatens `sn-verify --strict-no-trap` verification, and stalls desktop delivery on unbuilt `SN-INTEROP-1..4` compiler capabilities.
* **Reason for Rejection:** Rejected by author (locked ideation decision). `ADR-0004` stays normative through `v1.0`; Stage 2 remains a gated future RFC.

### Alternative I: Immediate Public `0.x` `crates.io` Preview

* **Pros:** Early visibility for external Rust developers.
* **Cons:** Creates external SemVer and issue-triage drag on temporary oracle code slated for Stage 1 `.sn` replacement, and conflicts with `design/gtm.md` §1 sequencing behind `G14` and `W1`–`W4` proofs.
* **Reason for Rejection:** Rejected by author (locked ideation decision). All crates stay `publish = false` until beat-gates pass.

### Alternative J: Custom AT-SPI2 Unix-Socket Adapter or Deferred Linux A11y

* **Pros:** Keeps `zbus` banned even inside `crates/pn-ffi --features desktop-host`.
* **Cons:** Hand-rolling D-Bus wire framing, auth, and AT-SPI2 marshaling carries high maintenance risk across Linux distros; deferring Linux AT-SPI2 blocks `VER-SURF-06` and Linux graduation.
* **Reason for Rejection:** Rejected by author. A scoped non-BLE `zbus` allowance limited to `crates/pn-ffi --features desktop-host` preserves `ADR-0007`'s zero-BLE wall.

### Alternative K: Starting Directly with GPU Backend (`wgpu` or `blade-graphics`)

* **Pros:** Exercises GPU shaders immediately from day one.
* **Cons:** Delays IME (`VER-SURF-36`), `1x`-DPI legibility, and `0 Hz` dormancy verification behind GPU shader pipeline debugging and heavy compile overhead.
* **Reason for Rejection:** Rejected by author. Spike CPU-first (`softbuffer` + `tiny-skia` / `vello_cpu`) first, then benchmark `blade-graphics` against `wgpu` + `vello_hybrid`.

### Alternative L: Exporting `brand/tokens.toml` Constants Only to Sharbh

* **Pros:** Smallest possible generated surface in Track A Sharbh.
* **Cons:** Leaves Sharbh Track A duplicating `sanitize`, `EscPrecedence`, and `300 ms` modal-cooldown security logic independently.
* **Reason for Rejection:** Rejected by author. `cargo xtask export-sharbh --out <dir>` emits both `tokens.rs` and `invariants.rs` with SHA-256 verification.

---

## Non-Functional Requirements

* **Security & Privacy:** All clipboard bytes pass `INV-GUI-02` quarantine before entering `pn_core::WidgetEvent`. Telemetry (`RingTelemetrySink`, `HostFrameTelemetry`) scrubs secrets through `scrub_k_inv_12` before recording. Band 2 `SafetyModal` stays unoccludable across both CPU fallback and GPU paths (`INV-GUI-08`). Core crates stay `#![forbid(unsafe_code)]`; `crates/pn-ffi` stays `#![deny(unsafe_code)]`.
* **Performance & Resource Budgets (`Target` until measured on hardware):** Desktop idle `<= 180 MiB` PSS (`W1`), typing latency `p50 <= 8 ms` / `p99 <= 12 ms` (`120 Hz`, `W3`), dormant idle `0 Hz` / `< 0.5%` CPU (`VER-SURF-28`, `PN-AF-007`), incremental compile `<= 5 s`, release LTO peak RAM `<= 6 GB`. SBC stays `<= 32 MiB` `VmRSS` (`G14`); Web stays `<= 2.0 MiB` gzip (`W5`).
* **Supply Chain:** Root `deny.toml` remains unchanged (`8` licenses, zero `zbus`). `crates/pn-ffi/deny.desktop-host.toml` scopes `Unicode-3.0`, `Zlib`, and non-BLE `zbus` strictly to `--features desktop-host`. Dynamic-library checks (`ldd`, `otool -L`) forbid `libgtk*`, `libwebkit*`, and `libssl*`.
* **Rollout & Rollback:** Default `crates/pn-ffi` stays zero-dependency. One-restart switches (`SRX_CORE_BACKEND=rust|shulni|dual`, `SRX_DESKTOP_HOST=gpui|prangri`) preserve `ui-state.v1.json` (`.bak` rotation per `VER-SURF-29`) and WAL drafts.

---

### Additional Resources

* Repository architecture and roadmap: [architecture.md](./architecture.md), [roadmap.md](./roadmap.md), [component-architecture.md](./component-architecture.md), [renderer.md](./renderer.md).
* Normative records: [ADR-0001](../adr/0001-toolkit.md), [ADR-0003](../adr/0003-shulni-exclusive.md), [ADR-0004](../adr/0004-shulni-evolution.md), [ADR-0006](../adr/0006-os-leaf-ime-dpi-a11y.md), [ADR-0007](../adr/0007-airgap-proximity.md).
* Toolkit evaluations: `22` dossiers under [dossiers/](../dossiers/README.md) and `12` read-only reference submodules under `third_party/`.

### Future Improvements

* **Stage 2 native `.sn` leaves RFC:** Evaluate swapping individual `pn_host_spi` leaves (`SRX_LEAF_<NAME>=rust|sn`) only after upstream `srx-sn` closes `SN-INTEROP-1..4` and delivers measurable wins over Rust leaves.
* **GPU backend comparison benchmark:** After CPU-first `v0.2.0-alpha` passes `VER-SURF-36`, benchmark `blade-graphics` against `wgpu` + `vello_hybrid` on `W1`–`W4`, binary size, compile time, and LTO peak RAM.
* **Portable `PnDisplayList` alias cleanup:** Introduce `PnDisplayList` with `SrxDisplayList` compatibility alias per `ADR-0005` once external APIs freeze at `v1.0`.

---

## Detailed Implementation Plan

### Target Files to Create/Modify

#### 1. `adr/0012-desktop-host-and-staged-shulni.md` (Create) & `adr/README.md` (Modify)
* **Type / Scope:** Architecture Decision Record (`ADR-0012`, next free ID on `origin/main`).
* **Proposed Changes:** Record the four locked decisions (`pn-ffi --features desktop-host`, scoped `deny.desktop-host.toml`, Track A semantic `StranglerSeam` + `export-sharbh`, `ADR-0004` Stage 1 normative / Stage 2 gated RFC, `publish = false` until gates pass), register `ADR-0012` in `adr/README.md`, and cross-reference `ADR-0001`, `ADR-0003`, `ADR-0004`, `ADR-0006`, and `ADR-0007`.

#### 2. `adr/0001-toolkit.md`, `adr/0004-shulni-evolution.md`, `adr/0007-airgap-proximity.md` (Modify)
* **Type / Scope:** Normative ADR amendments.
* **Proposed Changes:** Amend `ADR-0001` for proactive `pn-ffi` `desktop-host` evaluation and `Apache-2.0` wording; clarify in `ADR-0004` that `crates/pn-ffi --features desktop-host` houses the four stateless Stage 1 desktop leaves and Stage 2 requires `SN-INTEROP-1..4`; clarify in `ADR-0007` that the scoped non-BLE `zbus` allowance applies only to `accesskit_unix` inside `desktop-host` while all BLE crates and `libdbus-sys` stay banned globally.

#### 3. `principles/confinement.md`, `principles/shulni.md`, `.agents/` (Modify)
* **Type / Scope:** Constitutional principles and generated agent rules.
* **Proposed Changes:** Align `P-02` (`confinement.md`) with `pn-ffi --features desktop-host`; align `P-06` (`shulni.md`) with closed `SN-PREREQ-1..3`, `DESKTOP_ARENA` v2 coexistence, and gated Stage 2 `SN-INTEROP-1..4`. Update `.agents/` rules (never edit `AGENTS.md`/`GEMINI.md` directly) and run `cargo xtask agents render`.

#### 4. `plan/epics/e-pn11-desktop-host.md`, `plan/tasks/t-pn11-*.md`, `plan/README.md` (Create / Sync)
* **Type / Scope:** Git-native backlog DAG (`e-pn11`, next free epic ID on `origin/main`).
* **Proposed Changes:** Create `e-pn11-desktop-host.md` with acyclic tasks covering `TextMetricsOracle`, `HostFrameTelemetry`, `export-sharbh`, `deny.desktop-host.toml`, CPU-first `desktop-host` spike (`VER-SURF-36`), GPU backend benchmark (`blade-graphics` vs `wgpu` + `vello_hybrid`), `DESKTOP_ARENA` v2 C11 ABI, and three-OS CI. Run `cargo xtask plan sync`.

#### 5. `features/freeze.md` & `features/ledger.yaml` (Modify)
* **Type / Scope:** Feature freeze ledger (`PN-F-038`+, next free IDs on `origin/main`).
* **Proposed Changes:** Register `PN-F-038` (`TextMetricsOracle` + `HostFrameTelemetry`), `PN-F-039` (`pn-ffi --features desktop-host` + 4-part `pn_host_spi` + scoped `deny.desktop-host.toml`), `PN-F-040` (`cargo xtask export-sharbh --out <dir>`), and `PN-F-041` (`DESKTOP_ARENA` v2 C11 ABI coexistence). Keep `PN-AF-001`–`PN-AF-010` intact.

#### 6. `crates/pn-core/src/text_oracle.rs` (Create), `crates/pn-core/src/lib.rs` (Modify)
* **Type / Scope:** Zero-dependency `#![forbid(unsafe_code)]` trait and POD structs.
* **Proposed Changes:** Define `ShapedMetrics { run_id: u64, width_px: u32, height_px: u32, baseline_px: u32 }`, trait `TextMetricsOracle` (`shape_and_measure`, `caret_x`, `hit_test_x`), and deterministic `FixedCellOracle` (`8x16` default for SBC and CI replay). Export cleanly from `pn-core/src/lib.rs`.

#### 7. `crates/pn-core/src/telemetry.rs` (Modify)
* **Type / Scope:** Zero-allocation runtime observability.
* **Proposed Changes:** Add POD `HostFrameTelemetry` (`present_us: u32`, `wake_reason: u8`, `dropped_ops: u32`, `glyph_buf_truncations: u32`, `band2_ops_rendered: u32`, `device_lost_count: u16`) and provenance fields (`backend_tag`, `export_manifest_sha256`), scrubbed through `scrub_k_inv_12` inside `RingTelemetrySink`.

#### 8. `crates/pn-xtask/src/export_sharbh.rs` (Create), `crates/pn-xtask/src/main.rs` & `lib.rs` (Modify)
* **Type / Scope:** Pure-Rust deterministic exporter (zero external crates).
* **Proposed Changes:** Implement `cargo xtask export-sharbh --out <dir>` and `--check --out <dir>`. Parse `brand/tokens.toml` to emit `tokens.rs`, extract zero-dependency invariant micro-kernels (`is_unsafe_ui_char`, `strip_unsafe_ui_chars`, `EscPrecedence`, `modal_cooldown_ready`) to emit `invariants.rs`, stamp `// GENERATED BY cargo xtask export-sharbh — DO NOT EDIT` headers, and write sorted SHA-256 `manifest.json` reusing `crates/pn-xtask/src/sha256.rs`. Reject missing `--out` or relative escape links inside docs.

#### 9. `crates/pn-ffi/deny.desktop-host.toml` (Create) & `NOTICE` (Modify)
* **Type / Scope:** Scoped host supply-chain allowlist.
* **Proposed Changes:** Clone root `deny.toml` bans while adding scoped `Unicode-3.0`, `Zlib`, and non-BLE `zbus` (strictly for `accesskit_unix`). Keep `btleplug`, `bluer`, `libdbus-sys`, `objc2-core-bluetooth`, `srx-pqc-sys`, `cbindgen`, `uniffi`, `gtk4-sys`, `webkit2gtk-sys`, `fltk-sys`, `zlib-rs`, TLS crates, `MPL-2.0`, `GPL`, `LGPL`, `AGPL`, and `OFL-1.1` banned. Record `Unicode-3.0` and `Zlib` attributions in `NOTICE`. Leave root `deny.toml` untouched.

#### 10. `crates/pn-ffi/Cargo.toml` (Modify)
* **Type / Scope:** Excluded leaf crate manifest (`#![deny(unsafe_code)]`).
* **Proposed Changes:** Keep `default = []` zero-dependency and `publish = false`. Add optional `desktop-host` feature gating modular crates (`winit`, `softbuffer`, `tiny-skia` / `vello_cpu`, `parley`, `harfrust`, `skrifa`, `swash`, `accesskit`, `accesskit_winit`, plus `pn-core` path dep for `TextMetricsOracle` / `HostFrameTelemetry` / `SrxDisplayList`), and a `desktop-gpu-spike` feature for later `blade-graphics` vs `wgpu` + `vello_hybrid` benchmarking.

#### 11. `crates/pn-ffi/src/desktop_host/` (Create: `mod.rs`, `spi.rs`, `window_input.rs`, `gpu_raster.rs`, `text_shape.rs`, `a11y.rs`) & `crates/pn-ffi/src/lib.rs` (Modify)
* **Type / Scope:** Four stateless `pn_host_spi` adapters under `#[cfg(feature = "desktop-host")]`.
* **Proposed Changes:** Define `WindowInputLeaf`, `GpuRasterLeaf`, `TextShapeLeaf`, and `A11yLeaf` traits in `spi.rs`. Implement CPU-first `softbuffer` + `tiny-skia` / `vello_cpu` in `gpu_raster.rs` (retaining CPU path for `CUJ 2` failover); implement `winit` event/IME/clipboard-quarantine/`next_deadline_us` loop in `window_input.rs`; implement `run_id`-cached `parley`/`harfrust`/`swash` shaping implementing `TextMetricsOracle` in `text_shape.rs`; implement `AriaMirrorSnapshot` -> `accesskit_winit` (with `inert` outside Band 2 when `SafetyModal` is active) in `a11y.rs`. Wire behind `#[cfg(feature = "desktop-host")]` in `crates/pn-ffi/src/lib.rs`.

#### 12. `crates/pn-ffi/src/desktop_arena.rs` (Create), `.srx/abi-golden.yaml` (Modify), `specs/abi.md` (Modify)
* **Type / Scope:** Stage 1 `DESKTOP_ARENA` v2 (`SRX_ABI_VERSION = 2u`) contract coexisting with `SBC_SLAB` v1 (`SRX_ABI_VERSION = 1u`).
* **Proposed Changes:** Define caller-owned growable slab descriptors (`offset`, `len`, `cap`, opaque `u32`/`u64` handles, zero raw pointers), `size_of`/`offset_of!` parity tests, and C11 `_Static_assert` golden locks alongside frozen `v1` headers. Update `specs/abi.md` documenting dual-version coexistence.

#### 13. `crates/pn-ffi/src/rollback.rs` (Modify)
* **Type / Scope:** Host and core rollback contract.
* **Proposed Changes:** Add `SRX_DESKTOP_HOST=gpui|prangri` alongside existing `SRX_CORE_BACKEND=rust|shulni|dual`, emitting backend provenance into `RingTelemetrySink` and verifying `ui-state.v1.json` (`.bak` rotation per `VER-SURF-29`) preservation across restarts.

#### 14. `crates/pn-ffi/tests/desktop_host_contract.rs` & `crates/pn-xtask/src/export_sharbh.rs` Tests (Create)
* **Type / Scope:** Unit and integration tests.
* **Proposed Changes:** Test `FixedCellOracle` determinism, `HostFrameTelemetry` zero-allocation sizes and `scrub_k_inv_12`, `export-sharbh` round-trip compilation with zero `pn-*` Cargo deps and tamper rejection via `--check`, `CUJ 2` GPU-loss CPU fallback retaining Band 2 `SafetyModal`, `0 Hz` idle wake counters, and `DESKTOP_ARENA` v2 / `SBC_SLAB` v1 ABI coexistence.

#### 15. `.github/workflows/ci.yml` (Modify)
* **Type / Scope:** Cross-OS CI matrix (`ubuntu-latest`, `macos-latest`, `windows-latest`).
* **Proposed Changes:** Add `pn-ffi-desktop-host` job checking `cargo fmt`, `cargo clippy`, `cargo test --manifest-path crates/pn-ffi/Cargo.toml --features desktop-host`, `cargo deny --config crates/pn-ffi/deny.desktop-host.toml`, and `ldd` / `otool -L` forbidding `libgtk*`, `libwebkit*`, and `libssl*`. Keep default root CI unchanged and zero-dependency.

#### 16. `design/rust-host-shulni-exit.md`, `CHANGELOG.d/20261226-desktop-host-design.md`, `README.md` (Modify / Create / Sync)
* **Type / Scope:** Finalized design document, changelog fragment, and generated inventory sync.
* **Proposed Changes:** Record this document in `design/rust-host-shulni-exit.md` (registered in `design/README.md`), add a changelog fragment when implementing, and run `cargo xtask docs sync` + `cargo xtask plan sync`.

### Verification Plan

* **Compilation & Default Isolation:** `cargo check --workspace` and `cargo check --manifest-path crates/pn-ffi/Cargo.toml` (confirming default zero-dep isolation); `cargo check --manifest-path crates/pn-ffi/Cargo.toml --features desktop-host` on Linux, macOS, and Windows.
* **Unit & Integration Tests:** `cargo test --workspace`; `cargo test --manifest-path crates/pn-site/Cargo.toml`; `cargo test --manifest-path crates/pn-ffi/Cargo.toml --features desktop-host`; standalone zero-dep compile check of `cargo xtask export-sharbh --out <tmp>` output plus `--check` tamper test.
* **Static Analysis & Supply Chain:** `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo deny check --config deny.toml` (root and default `pn-ffi`); `cargo deny --manifest-path crates/pn-ffi/Cargo.toml --features desktop-host check --config crates/pn-ffi/deny.desktop-host.toml`; `ldd` / `otool -L` dynamic-library checks.
* **Repository Governance Gates:** `cargo xtask docs check`, `cargo xtask plan check`, `cargo xtask agents check`, `cargo xtask gates check`, `cargo xtask changelog check`, `cargo xtask abi check`, `cargo xtask sbom --check`, `cargo xtask site check`, `cargo xtask hook pre-commit`.
* **Runtime & Parity Gates:** `VER-SURF-36` (CJK IME + `1x`-DPI across 3 OSes), `VER-SURF-06` (`AccessKit` tree across 3 OSes), `CUJ 2` GPU-loss fallback, `0 Hz` dormant telemetry (`90 s`), `SRX_CORE_BACKEND=dual` (`N >= 10,000` soak frames, `0` mismatches, C11 UBSan clean, `p99 <= 8.33 ms` `Target`), and Desktop Graduation (`W1`–`W4`, `N >= 5` runs vs. patched `gpui 0.3.x`) separated from Web `W5`.
* **Test Coverage Requirement:** Require `>= 80%` branch coverage on new pure-Rust modules (`text_oracle.rs`, `export_sharbh.rs`, `desktop_arena.rs`, `HostFrameTelemetry`).
