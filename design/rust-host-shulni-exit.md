# Prangri (`pn`) Desktop Host Spike (`pn-ffi`) and Staged Shulni Evolution

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Proposed
* **Standard:** ASD-STE100 Issue 9
* **Date:** `2026-12-26`
* **References:** [Architecture](./architecture.md) | [Roadmap](./roadmap.md) | [Component Architecture](./component-architecture.md) | [Renderer](./renderer.md) | [GTM](./gtm.md) | [Wave 3 Retirement](./wave3-oracle-retirement.md) | [ABI Spec](../specs/abi.md) | [Morph Spec](../specs/morph.md) | [Dossiers Index](../dossiers/README.md) | [ADR-0001](../adr/0001-toolkit.md) | [ADR-0003](../adr/0003-shulni-exclusive.md) | [ADR-0004](../adr/0004-shulni-evolution.md) | [ADR-0005](../adr/0005-namespace-and-governance.md) | [ADR-0006](../adr/0006-os-leaf-ime-dpi-a11y.md) | [ADR-0007](../adr/0007-airgap-proximity.md) | [ADR-0008](../adr/0008-abi-parity-and-snapshot-replay.md) | [ADR-0009](../adr/0009-morph.md) | [ADR-0010](../adr/0010-component-architecture.md) | [ADR-0011](../adr/0011-adaptive-fidelity-unification.md) | [ADR-0012](../adr/0012-testing.md)

---

## Overview

This document defines the minimal desktop host milestone for **Prangri (`pn`)**. It keeps the ten core workspace crates zero-dependency (`std` only, zero external Cargo dependencies) and `#![forbid(unsafe_code)]`.

On `origin/main` (`edc4030`), Prangri ships:

* Ten zero-dependency, `#![forbid(unsafe_code)]` Rust workspace oracle crates (`pn-core`, `pn-diff`, `pn-layout`, `pn-platform`, `pn-render`, `pn-sbc`, `pn-seam`, `pn-shell`, `pn-web`, `pn-widgets`).
* Twenty Shulni (`.sn`) modules (`10` `wave2/` modules and `10` `wave3/` packages) at `SRX_ABI_VERSION = 1u`. `specs/abi.md` reports `82,728 B` gzip across those `20` `.wasm` modules (`Measured` under `SHULNI_SHA=37fa051e06f499d3ae879c61de0e8c1b0a5a0129`). The `<= 2.0 MiB` gzip full browser bundle cap stays `Target`.
* One `100,000`-iteration `pn-wave3-soak` run across all `10` Wave 3 packages with `0` mismatches and `p99_us=34` against the `8,333 us` `Target` (`Measured`, documented in [wave3-oracle-retirement.md](./wave3-oracle-retirement.md)).
* An excluded `#![deny(unsafe_code)]` leaf crate (`crates/pn-ffi`) with `os_leaf.rs`, `rollback.rs`, and opt-in `link-wave2` / `link-wave3` features.
* Twenty-two live gates plus `8` roadmap gates (`.srx/gates.yaml`), `28` toolkit dossiers (`5` `Foundation`, `16` `Supersede`, `3` `Disqualified`, `4` `Interop`), and `12` read-only `third_party/` reference submodules.

Four decisions govern this design:

1. **Single-leaf desktop host boundary:** Add an opt-in `desktop-host` feature inside existing `crates/pn-ffi` with a scoped `crates/pn-ffi/deny.desktop-host.toml`. Keep the ten core crates zero-dependency and `#![forbid(unsafe_code)]`.
2. **Track A Sharbh stays native on `gpui 0.3.x`:** Do not place `SrxDisplayList` above GPUI. Do not copy multi-file `pn-widgets` `.rs` trees into Sharbh. Share future tokens and invariant micro-kernels in a deferred follow-on milestone after `e-pn09` lands.
3. **Stage 1 normative, Stage 2 gated:** Keep [ADR-0004](../adr/0004-shulni-evolution.md) normative through `v1.0`. Track Stage 2 native `.sn` OS, GPU, IME, and Web leaves as a gated future RFC requiring `SN-INTEROP-1..4` and measured per-leaf wins.
4. **Private preview until gates pass:** Keep all crates `publish = false` until `G14`, desktop `W1`–`W4`, and `VER-SURF-36` pass.

Next free governance identifiers on `origin/main` (`edc4030`) are **`ADR-0013`**, **`e-pn11`**, and **`PN-F-038`**.

---

## The Problem

Four engineering gaps block live native desktop verification on `origin/main`:

1. **No live desktop OS window loop:** The ten workspace crates run software compositors, `8x16` cells, and PPM diffs. They do not open OS windows, shape proportional or CJK text, or expose live `AccessKit` trees. `DEFERRED.md` still lacks measured desktop `W1`–`W4` and live `VER-SURF-36` proofs.
2. **Root `deny.toml` blocks desktop leaf crates:** Root `deny.toml` sets `[graph] all-features = true`, allows `8` SPDX licenses, and bans `zbus` globally ([ADR-0007](../adr/0007-airgap-proximity.md)). `winit`, `parley`, `harfrust`, `swash`, and `accesskit_unix` pull `Unicode-3.0`, `Zlib`, or `zbus` (via `accesskit_unix`).
3. **Baseline omissions inside `crates/pn-ffi`:** `crates/pn-ffi/Cargo.toml` has no `[workspace]` table and omits `publish = false`. Moving `pn-core` out of `[dev-dependencies]` without `optional = true` breaks default zero-dependency `pn-ffi`.
4. **Unlanded `e-pn09` prerequisites:** Symbols such as `pn-core::sanitize`, `EscPrecedence`, `modal_cooldown_ready`, `WidgetEvent`, `AriaMirrorSnapshot`, and `ComponentTokens` live in proposed `e-pn09` (`t-pn09-m1-primitives`, status `todo`), not on `origin/main`. `A11yRole` (`crates/pn-core/src/a11y.rs:8-18`) has `9` variants today, not `16`. Five private char-filter helpers currently diverge (`a11y.rs`, `overlay.rs`, `rollback.rs`, `safety.rs`, `pn_wave3_soak.rs`), alongside `clipboard.rs`.

---

## Goals

* **Deliver one minimal `e-pn11` spike (`pn-ffi --features desktop-host`):** Build one concrete `DesktopHost` struct wrapping existing Prangri modules (`os_leaf.rs`, `SoftwareCompositor`, `FramePacer::next_deadline_us`, `GpuRecoveryController`, `UiTelemetryEvent`, `SecurityCounters`, and `SRX_GUI_BACKEND`).
* **Keep default `pn-ffi` and core crates isolated:** Keep `default = []` zero-dependency inside `crates/pn-ffi`, add `publish = false`, and keep root `deny.toml` unchanged for all ten workspace crates, `pn-sbc`, `pn-web`, and default `pn-ffi`.
* **Enforce scoped host supply-chain checks:** Add `crates/pn-ffi/deny.desktop-host.toml` (`[graph] all-features = false`, `features = ["desktop-host"]`, `wrappers = ["accesskit_unix"]` for `zbus`) and run Linux `VER-SURF-06` with `DBUS_SYSTEM_BUS_ADDRESS` unset.
* **Verify across three operating systems:** Add `ubuntu-latest`, `macos-latest`, and `windows-latest` CI jobs checking `cargo deny`, `cargo test`, `ldd` (Linux), `otool -L` (macOS), and `dumpbin /dependents` (Windows).
* **Preserve Band 2 `SafetyModal` sealing:** Reject `DisplayOp::CachedVectorTile` inside `is_sealed_safety_op_allowed` (fixed on branch in `crates/pn-core/src/display_list.rs`), require atomic whole-frame commit, and reuse `GpuRecoveryController` for `CUJ 2`.
* **Keep graduation gates explicit:** Separate Desktop Graduation (`W1`–`W4`, `VER-SURF-06`, `VER-SURF-30`, `VER-SURF-36`, `N >= 5` runs) from Web `W5` (`<= 2.0 MiB` gzip, `<= 1.5 s` failover, `Target`).

---

## Non-Goals

* Adding a four-trait `pn_host_spi` abstraction before a second concrete desktop host exists.
* Adding a synchronous `&str` `TextMetricsOracle` trait inside `pn-core` (it blocks Stage 1 `.sn` C11 ABI without post-`v1.0` `SN-INTEROP-1` callbacks).
* Bundling `DESKTOP_ARENA` v2 C11 ABI, `cargo xtask export-sharbh`, or `desktop-gpu-spike` inside `e-pn11`.
* Adding a second CPU vector rasterizer (`tiny-skia` or `vello_cpu`) when zero-dependency `pn-render::SoftwareCompositor` already matches `pn-diff`.
* Adding a duplicate `HostFrameTelemetry` struct or a duplicate `SRX_DESKTOP_HOST` env var.
* Depending on monolithic `gpui` or `rune` crates, placing `SrxDisplayList` above Track A `gpui 0.3.x`, or publishing `0.x` crates before beat-gates pass.
* Relaxing `<= 32 MiB` SBC `VmRSS` (`Target`), `<= 2.0 MiB` Web gzip (`Target`), `0 Hz` idle (`Target`), or Band 2 `SafetyModal` sealing (`INV-GUI-08`).

---

## Resolved Architecture Decisions

All three architecture decisions closed on `2026-12-26`:

* **Linux Accessibility IPC (`ADR-0007` amendment):** Prangri uses `accesskit_unix` through a non-BLE `zbus` allowance restricted via `wrappers = ["accesskit_unix"]` inside `crates/pn-ffi --features desktop-host`. `btleplug`, `bluer`, `libdbus-sys`, and `objc2-core-bluetooth` stay banned globally.
* **Initial desktop rasterizer:** `e-pn11` spikes CPU-first by driving `pn-render::SoftwareCompositor` over `softbuffer` (plus OS `GlyphRasterizer` fallback). A later benchmark compares `blade-graphics` against `wgpu` + `vello_hybrid` in a separate manifest outside `crates/pn-ffi/Cargo.lock`.
* **Track A Sharbh sharing (deferred out of `e-pn11`):** A follow-on milestone after `e-pn09` lands will emit `tokens.rs` from `brand/themes/prangri.toml` and `brand/tokens.toml` (reusing `pn-site`'s `theme_toml.rs`) plus one verbatim zero-dependency `invariants.rs` with plain SHA-256 `manifest.json`. It avoids Rust AST scraping so `P-06` deletion never breaks export.

---

## Critical User Journeys (CUJs)

### CUJ 1: Native Desktop Launch, CJK IME, `1x`-DPI, and `0 Hz` Dormancy

* **Given:** A developer launches the `srx-gui-desktop` example linked with `pn-ffi --features desktop-host` on macOS, Linux (Wayland/X11), or Windows with a `120 MB` file (`Target`: `<= 180 MiB` idle PSS, `p50 <= 8 ms` / `p99 <= 12 ms` typing latency, `120 Hz` `8.33 ms` frame interval).
* **When:** The user enters ASCII and CJK IME preedit text, switches between `1x` and `2x` DPI displays, and stays idle for `90 s`.
* **Then:** Local `pn-ffi` shaping (`parley` + `harfrust` + `swash`) caches runs by `run_id`, `os_leaf.rs` keeps `BufferRev` frozen during preedit (`VER-SURF-36`), Band 2 `SafetyModal` stays unoccludable, and outer-loop wake counters record `0 Hz` and `< 0.5%` CPU (`Target`).

### CUJ 2: GPU Device Loss, Flap-Breaker, and CPU Fallback

* **Given:** A desktop session displays an open document and an unminimized Band 2 `SafetyModal`.
* **When:** Surface creation fails or a GPU reset fires (`GpuRecoveryController` tracks events inside the `3`-in-`60 s` flap-breaker window from `design/renderer.md`).
* **Then:** `DesktopHost` flushes WAL drafts, commits the whole frame atomically over `SoftwareCompositor` + `softbuffer`, rejects `DisplayOp::CachedVectorTile` inside sealed Band 2, handles all three dual-failure outcomes from `design/renderer.md`, and logs the event through `UiTelemetryEvent` (`GpuBackend::Cpu` / `GpuBackend::Warp`).

### CUJ 3: One-Restart Backend Rollback

* **Given:** A user switches `SRX_GUI_BACKEND=gpui|srx-sbc|prangri` or `SRX_CORE_BACKEND=rust|shulni|dual`.
* **When:** The host restarts across backend switches or a simulated decode error in `ui-state.v1.json`.
* **Then:** `crates/pn-platform/src/state.rs` preserves `ui-state.v1.json` (rotating `.bak` per `VER-SURF-29`) and `rollback.rs` records backend provenance under `#[cfg(feature = "desktop-host")]`.

---

## Technical Plan (Architecture)

### 1. Separated Track A and Prangri Topologies

Track A Sharbh stays native on patched `gpui 0.3.x`. It never routes through `SrxDisplayList` or `pn-ffi`. The `e-pn11` spike lives exclusively on the Prangri desktop path:

```mermaid
flowchart TD
    TA["Sharbh Track A (gpui 0.3.x)"] --> SeamA["StranglerSeam (ViewModel/UiIntent)"]
    Exp["Deferred: export-sharbh"] -.-> TA
    App["Prangri App / srx-gui-desktop"] --> SeamB["StranglerSeam (ViewModel/UiIntent)"]
    SeamB --> Core["Pure Core (10 crates or .sn)"]
    Core --> IR["SrxDisplayList (SealedSafety)"]
    IR --> DH["pn-ffi DesktopHost (desktop-host)"]
    DH --> Os["os_leaf.rs (IME / 1x-DPI / A11y)"]
    DH --> Win["winit + quarantine_clipboard"]
    DH --> Ras["SoftwareCompositor + softbuffer"]
    DH --> Txt["Local parley + harfrust + swash"]
    DH --> A11y["accesskit_winit (non-BLE zbus)"]
```

### 2. Concrete `DesktopHost` Struct Reusing Existing Modules

`crates/pn-ffi/src/desktop_host/` implements one concrete `DesktopHost` struct behind `#[cfg(feature = "desktop-host")]` (unlike unconditional `pub mod wave3`). It wraps existing contracts instead of introducing a parallel four-trait SPI:

| Responsibility | Reused Existing Module | Added `desktop-host` Crate(s) |
| :--- | :--- | :--- |
| Window loop, IME, clipboard, sleep | `crates/pn-ffi/src/os_leaf.rs` (`WaylandTextInputV3`, `WindowsTsfComposition`, `MacOsTextInputClient`, `Dpi1xGridHint`, `EditableA11yThrottle`, `utf16_to_utf8_offset`), `pn-platform::quarantine_clipboard`, `pn-platform::KeybindingResolver`, `pn-render::FramePacer::next_deadline_us` | `winit` |
| CPU raster & `CUJ 2` failover | `pn-render::SoftwareCompositor` (`RenderBackend`), `pn-platform::GpuRecoveryController`, `pn-platform::GlyphRasterizer` fallback, `pn-platform::UiStateStore` | `softbuffer` |
| Proportional / CJK text shaping | Local to `crates/pn-ffi` (no `TextMetricsOracle` trait in `pn-core`) | `parley`, `harfrust`, `skrifa`, `swash` |
| OS accessibility tree | `pn-core::a11y` (`A11yRole` = `9` variants today, `A11yCoalescer`), `os_leaf::EditableA11yThrottle` | `accesskit`, `accesskit_winit`, `accesskit_unix` (`cfg(target_os = "linux")`) |
| Telemetry & rollback | `pn-core::telemetry` (`UiTelemetryEvent`, `SecurityCounters`, `GpuBackend::Cpu`/`Warp`, `scrub_k_inv_12`), `pn-render::CompositorStats`, `crates/pn-ffi/src/rollback.rs` (`SRX_GUI_BACKEND=gpui\|srx-sbc\|prangri`) | None |

* **Zero double-shaping and future Stage 1 `.sn` protocol:** `DesktopHost` caches shaped runs locally under `run_id: u64`. When Stage 1 `.sn` layout needs proportional metrics later, Prangri will push flat `MeasureRequest` / `ShapedMetricsSlab` arrays across the C11 seam (zero callbacks, also cutting JS-to-WASM round trips on `pn-web`).
* **Honest telemetry allocation rule:** `RingTelemetrySink` stores `String` fields (`adapter_name`, `note`). Record hot-path counters and loop-boundary dormancy (`sleep_enter_us`, `event_loop_wakes`, `noop_wakes`, `dormant_duration_us`) as plain `Copy` fields on `SecurityCounters` and `CompositorStats`. Note that `catch_unwind` maps Rust panics across C11 to `SRX_FFI_PANIC_STATUS`, except under `panic = "abort"`.
* **`crates/pn-ffi/Cargo.toml` hardening:** Add `publish = false`, note there is no `[workspace]` table in `crates/pn-ffi/Cargo.toml`, move `pn-core`, `pn-platform`, and `pn-render` to `[dependencies]` with `optional = true` wired via `dep:pn-core`, `dep:pn-platform`, `dep:pn-render`, target-gate `accesskit_unix` to Linux, mark `#[allow(unsafe_code)]` with `// SAFETY:` comments strictly on raw window/surface handles, and add `required-features = ["desktop-host"]` on `[[test]]`. Note that `cargo xtask sbom` reads `[package]` metadata only and ignores `[dependencies]` and `Cargo.lock`.

### 3. Scoped `deny.desktop-host.toml`, `ADR-0001`/`ADR-0007`, and Three-OS CI

* **Root CI collision fix:** Root `deny.toml` sets `[graph] all-features = true`. `.github/workflows/ci.yml:451-455` runs `cargo deny` on `crates/pn-ffi`. Scope that root step to `--no-default-features` so `desktop-host` does not fail root `supply-chain` CI.
* **`crates/pn-ffi/deny.desktop-host.toml`:** Set `[graph] all-features = false` and `features = ["desktop-host"]`. Root `deny.toml` keeps `8` SPDX licenses (`MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Unlicense`, `CC0-1.0`, `Apache-2.0 WITH LLVM-exception`). Scoped `deny.desktop-host.toml` adds `Unicode-3.0` and `Zlib` (with attributions in `NOTICE`), keeps `OFL-1.1`, `GPL`, `LGPL`, `AGPL`, and `MPL-2.0` excluded (system font discovery handles CJK fonts without bundling `OFL-1.1` assets), sets `wrappers = ["accesskit_unix"]` for `zbus`, and keeps `btleplug`, `bluer`, `libdbus-sys`, `objc2-core-bluetooth`, `srx-pqc-sys`, `cbindgen`, `uniffi`, `gtk4-sys`, `webkit2gtk-sys`, `fltk-sys`, `zlib-rs`, `openssl-sys`, `native-tls`, `aws-lc-rs`, and `aws-lc-sys` banned.
* **Three-OS dynamic-library verification:** Add `ubuntu-latest`, `macos-latest`, and `windows-latest` jobs (zero `windows-latest` jobs exist today). Install Linux dev libraries (`libxkbcommon-dev`, `libwayland-dev`, `libx11-dev`, `libxcb-*`, `libfontconfig1-dev`, `pkg-config`) and `xvfb-run`. Assert `cargo tree -e normal -i zbus`, run Linux `VER-SURF-06` with `DBUS_SYSTEM_BUS_ADDRESS` unset (private `AT_SPI_BUS_ADDRESS` only), verify `ldd` (`GLIBC <= 2.35`, zero `libdbus-1.so.3`, `libbluetooth*`, `libgtk*`, `libwebkit*`, `libssl*`), `otool -L` (zero `CoreBluetooth`), and `dumpbin /dependents` on the built `srx-gui-desktop` binary. Verify `crates/pn-ffi/build.rs` returns `Ok(())` when `link-wave2` and `link-wave3` are unset.
* **Required ADR amendments:** Amend Accepted [ADR-0001](../adr/0001-toolkit.md) (proactive `desktop-host` spike vs conditional Phase B2, and update stale `MIT` wording on line `23` to `Apache-2.0`) and Accepted [ADR-0007](../adr/0007-airgap-proximity.md) (scoped non-BLE `zbus` strictly for `accesskit_unix`). Note that [ADR-0004](../adr/0004-shulni-evolution.md) narrows [ADR-0003](../adr/0003-shulni-exclusive.md) for host leaves and `ADR-0003` still cites `20` gates instead of `22`.

### 4. Follow-On Milestones (Deferred Out of `e-pn11`)

* **Track A Sharbh exporter (`export-sharbh`):** Schedule after `e-pn09` (`t-pn09-m1-primitives`) lands canonical `pn-core::sanitize`, `EscPrecedence`, and `modal_cooldown_ready`. Generate `tokens.rs` from `brand/themes/prangri.toml` and `brand/tokens.toml` (`brand/tokens.toml` holds `8` anchors across `2` of `10` Trinity themes; reuse `pn-site`'s `theme_toml.rs`) plus one verbatim zero-dependency `invariants.rs` with plain SHA-256 `manifest.json` (`--out <dir>` and `--check`). Avoid Rust AST scraping so `P-06` deletion never breaks export.
* **`DESKTOP_ARENA` v2 C11 ABI (`SRX_ABI_VERSION = 2u`):** Schedule when `srx-sn` emits `v2` headers. `specs/abi.md` §6 keeps `DESKTOP_ARENA` Rust-authoritative today, and `crates/pn-xtask/src/abi.rs:240-256,287` plus `docs.rs:837-839,871-873` hardcode `SRX_ABI_VERSION 1u` / `srx_abi_version: 1`.
* **GPU backend benchmark (`desktop-gpu-spike`):** Compare `blade-graphics` against `wgpu` + `vello_hybrid` in a separate benchmark manifest outside `crates/pn-ffi/Cargo.lock`.
* **Stage 2 native `.sn` leaves RFC:** Post-`v1.0`, gated behind `SN-INTEROP-1..4` and measured per-leaf wins.

### 5. Clean-Room Pattern Summary (`third_party/`, `28` Dossiers)

Twelve upstream repositories sit read-only under `third_party/` (outside workspace compilation, `sbom`, and `pn-site` JS scanning). That covers `14` named toolkits because `gpui-kit` and `masonry` sit inside the `gpui` and `xilem` ecosystems:

* **`gpui` / `gpui-kit`:** `120 Hz` instanced batching and docking/table layout ideas.
* **`rune`:** `cpu-boot` software fallback (`CUJ 2`) and headless gate runner pattern.
* **`xilem` / `masonry`:** Modular rendering, shaping, and accessibility leaf separation.
* **`iced` / `floem`:** Single-queue command routing and fine-grained signal updates (`0 Hz` idle).
* **`makepad` / `vizia` / `ribir`:** Instanced SDF rendering, semantic token cascade, and headless state/view split.
* **`freya` / `dioxus` / `blitz` / `waterui`:** Structured `AccessKit` emission and DOM `sr-only` mirror ideas.

---

## Risks and Mitigations

| Risk | Impact | Mitigation |
| :--- | :--- | :--- |
| **`zbus` reaches `org.bluez` on Linux** | Breaks [ADR-0007](../adr/0007-airgap-proximity.md) zero-BLE wall (invisible to `ldd`). | Enforce `wrappers = ["accesskit_unix"]`, run `cargo tree -e normal -i zbus`, and run `VER-SURF-06` with `DBUS_SYSTEM_BUS_ADDRESS` unset. |
| **Root `deny.toml` fails CI on `pn-ffi`** | Immediate `supply-chain` CI failure (`all-features = true`). | Pass `--no-default-features` on the root `pn-ffi` check; validate `desktop-host` exclusively with `deny.desktop-host.toml`. |
| **Heavy GPU crates bloat `pn-ffi/Cargo.lock`** | Expands audited FFI lockfile from `99` lines to hundreds of crates. | Keep `blade-graphics` / `wgpu` / `vello_hybrid` in a separate `desktop-gpu-spike` manifest outside `crates/pn-ffi`. |
| **Band 2 `SafetyModal` occluded on failover** | Violates `INV-GUI-08` during GPU reset or driver loss. | Reject `DisplayOp::CachedVectorTile` in `is_sealed_safety_op_allowed`, commit frames atomically, and reuse `GpuRecoveryController`. |
| **Phantom `e-pn09` dependencies block `e-pn11`** | Compile errors or rework on unlanded `sanitize`/`EscPrecedence`. | Defer `export-sharbh` until `e-pn09` lands; keep `e-pn11` strictly against live `origin/main` APIs (`A11yRole` = `9`). |
| **`panic = "abort"` bypasses `catch_unwind`** | Panic aborts process instead of returning `SRX_FFI_PANIC_STATUS`. | Document profile requirement; keep host spike in unwinding builds and assert `srx_ffi_invoke_guarded` tests. |
| **Windows CI regressions go unnoticed** | Zero `windows-latest` jobs run today. | Add `windows-latest` matrix job running `cargo test`, `cargo deny`, and `dumpbin /dependents`. |

---

## Alternatives Considered

### Alternative A: Building Prangri Directly on Monolithic `gpui`
* **Pros:** Mature `120 Hz` desktop stack and `Apache-2.0` licensing.
* **Cons:** Reported `~23 MB` compressed WASM (`> 10x` the `<= 2.0 MiB` Web cap, `Target`), `MPL-2.0` `cbindgen` patch burden, observer-leak hazards (`VER-SURF-26`), and no `<= 32 MiB` SBC path (`Target`).
* **Rejection:** Rejected to preserve the Web and SBC budgets; Track A stays on patched `gpui 0.3.x`.

### Alternative B: Building Prangri Directly on `anomalyco/rune`
* **Pros:** ADE design with `cpu-boot` fallback under `MIT`.
* **Cons:** `76`-crate workspace, git-pinned deps failing `unknown-git = "deny"`, and `25–60 min` / `10 GB` fat-LTO builds (`Reported`, `dossiers/rune/README.md`).
* **Rejection:** Rejected due to build cost and supply-chain conflicts; only clean-room fallback patterns transfer.

### Alternative C: Relaxing Zero-Dependency and SBC/Web Budgets Globally
* **Pros:** Fast short-term crate adoption inside existing `pn-*` crates.
* **Cons:** Breaks the `<= 32 MiB` SBC floor (`Target`), `<= 2.0 MiB` Web cap (`Target`), and `22/22` live gates.
* **Rejection:** Rejected to protect Prangri's Misery-Floor wedge.

### Alternative D: Importing `pn-widgets` into Sharbh via Cargo Dependency
* **Pros:** Shares Rust types directly with zero exporter code.
* **Cons:** Couples Sharbh's Cargo graph to unstable oracle crates before graduation and blocks Stage 1 `.sn` cutover.
* **Rejection:** Rejected to keep Sharbh decoupled from Prangri crates until desktop beat-gates pass.

### Alternative E: `SrxDisplayList -> GPUI` Adapter with Multi-File `.rs` Widget Export
* **Pros:** Targets widget reuse inside Track A `gpui 0.3.x`.
* **Cons:** Breaks Band 2 sealing (`INV-GUI-08`), fails dependency closure, doubles layout, adds lossy UTF-16 IME translation, and blocks `P-06` deletion.
* **Rejection:** Rejected because it breaks safety sealing and single visual authority.

### Alternative F: Exporting GPUI-Native `.rs` Components
* **Pros:** Quick short-term integration with `gpui 0.3.x`.
* **Cons:** Creates a second visual authority and requires a full rewrite for `desktop-host` and `.sn`.
* **Rejection:** Rejected to keep `SrxDisplayList` as the single visual authority.

### Alternative G: Separate Excluded `crates/pn-host-desktop` Crate
* **Pros:** Separates crates.io dependencies from `crates/pn-ffi/Cargo.lock`.
* **Cons:** Duplicates `os_leaf.rs` and `rollback.rs`, violating the single `#![deny(unsafe_code)]` leaf rule (`ADR-0004`, `ADR-0006`, `P-02`).
* **Rejection:** Rejected to keep one auditable leaf crate; GPU spike deps move to a separate bench manifest instead.

### Alternative H: Committing Stage 2 Native `.sn` OS Leaves Onto `v1.0`
* **Pros:** Removes Rust OS leaves earlier.
* **Cons:** Adds an estimated `2–4` person-years of Objective-C/COM/Wayland/GPU work (`ADR-0004`, `design/renderer.md`) and stalls desktop delivery on `SN-INTEROP-1..4`.
* **Rejection:** Rejected to keep `v1.0` achievable; Stage 2 remains a gated future RFC.

### Alternative I: Immediate Public `0.x` `crates.io` Preview
* **Pros:** Early external visibility.
* **Cons:** Adds SemVer drag on oracle crates slated for Stage 1 `.sn` replacement and conflicts with [GTM](./gtm.md) §1 sequencing.
* **Rejection:** Rejected until `G14`, `W1`–`W4`, and `VER-SURF-36` pass.

### Alternative J: Custom AT-SPI2 Unix-Socket Adapter or Deferred Linux A11y
* **Pros:** Keeps `zbus` banned even under `desktop-host`.
* **Cons:** Hand-rolling D-Bus wire framing carries high security and distro risk; deferring AT-SPI2 blocks `VER-SURF-06`.
* **Rejection:** Rejected in favor of `wrappers = ["accesskit_unix"]` and unset `DBUS_SYSTEM_BUS_ADDRESS`.

### Alternative K: Starting Directly with `wgpu` or `blade-graphics`
* **Pros:** Exercises GPU shaders on day one.
* **Cons:** Delays IME (`VER-SURF-36`), `1x`-DPI, and `0 Hz` checks behind shader debugging and heavy builds.
* **Rejection:** Rejected; spike CPU-first over `SoftwareCompositor` and `softbuffer`.

### Alternative L: Exporting `brand/tokens.toml` Constants Only to Sharbh
* **Pros:** Minimal generated surface.
* **Cons:** Duplicates `sanitize`, `EscPrecedence`, and `300 ms` cooldown security logic in Track A.
* **Rejection:** Rejected for the follow-on `export-sharbh` milestone; emit both `tokens.rs` and verbatim `invariants.rs`.

---

## Non-Functional Requirements

* **Security:** Clipboard bytes pass `INV-GUI-02` quarantine before entering core state. Telemetry scrubs secrets via `scrub_k_inv_12`. Band 2 `SafetyModal` stays unoccludable across CPU fallback (`INV-GUI-08`). Core crates stay `#![forbid(unsafe_code)]`; `crates/pn-ffi` stays `#![deny(unsafe_code)]`.
* **Performance & Budgets (`Target` until measured on hardware):** Desktop idle `<= 180 MiB` PSS (`W1`), typing latency `p50 <= 8 ms` / `p99 <= 12 ms` (`W3`), `120 Hz` frame interval `8.33 ms`, dormant idle `0 Hz` / `< 0.5%` CPU (`VER-SURF-28`, `PN-AF-007`), incremental compile `<= 5 s`, release LTO peak RAM `<= 6 GiB`. SBC stays `<= 32 MiB` `VmRSS` (`G14`); Web stays `<= 2.0 MiB` gzip (`W5`).
* **Hard Fail Thresholds (per [renderer.md](./renderer.md)):** Fail desktop graduation if idle PSS exceeds `250 MiB`, `p99` exceeds `16 ms`, `SafetyModal` occludes, `VER-SURF-26` leaks observers, or `VER-SURF-36` fails on any of the three OSes.
* **Supply Chain & Rollback:** Root `deny.toml` stays unchanged; `deny.desktop-host.toml` governs `--features desktop-host`. `SRX_GUI_BACKEND=gpui|srx-sbc|prangri` and `SRX_CORE_BACKEND=rust|shulni|dual` preserve `ui-state.v1.json` (`.bak` rotation per `VER-SURF-29`).

---

## Glossary

| Term | Definition |
| :--- | :--- |
| **`Sharbh` / `Shulni` / `Track A`** | Center ADE (`Sharbh`), Right Wing language (`Shulni`, `.sn`), and Sharbh's desktop release track on patched `gpui 0.3.x`. |
| **`StranglerSeam`** | Semantic `ViewModel` / `UiIntent` boundary isolating host UIs from domain logic. |
| **Bands `0` / `1` / `2` / `SafetyModal`** | Compositor layers: Chrome (`0`), Viewports (`1`), and unoccludable safety/overlays (`2`, `INV-GUI-08`). |
| **`INV-GUI-02` / `INV-GUI-08`** | Clipboard/input quarantine invariant and unoccludable `SafetyModal` invariant. |
| **`W1`–`W5`** | Benchmark workloads: cold start/idle (`W1`), keystroke isolation (`W2`), PTY flood (`W3`), atlas soak (`W4`), Web failover (`W5`). |
| **`G13` / `G14`** | SBC visual/contrast gate (`G13`) and physical `512 MiB` ARM SBC memory/frame gate (`G14`). |
| **`VER-SURF-06`/`26`/`28`/`29`/`30`/`36`** | `AccessKit` throttle (`06`), zero morph leaks (`26`), `0 Hz` idle (`28`), `ui-state.v1.json` rotation (`29`), desktop parity (`30`), CJK IME + `1x`-DPI (`36`). |
| **`SN-PREREQ-1..3` / `SN-INTEROP-1..4`** | Stage 1 `.sn` compiler prerequisites (closed on `SBC_SLAB` v1) and post-`v1.0` Stage 2 OS/GPU interop prerequisites. |
| **`wave2/` vs `wave3/`** | Ten Wave 2 POD modules and ten Wave 3 runtime packages mirroring the ten Rust crates at `SRX_ABI_VERSION = 1u`. |
| **Zero-dependency** | Uses Rust `std` only with zero external Cargo dependencies. |

---

## Additional Resources

* Repository docs: [architecture.md](./architecture.md), [roadmap.md](./roadmap.md), [component-architecture.md](./component-architecture.md), [renderer.md](./renderer.md), [gtm.md](./gtm.md), [wave3-oracle-retirement.md](./wave3-oracle-retirement.md).
* Normative records: [ADR-0001](../adr/0001-toolkit.md), [ADR-0003](../adr/0003-shulni-exclusive.md), [ADR-0004](../adr/0004-shulni-evolution.md), [ADR-0005](../adr/0005-namespace-and-governance.md), [ADR-0006](../adr/0006-os-leaf-ime-dpi-a11y.md), [ADR-0007](../adr/0007-airgap-proximity.md), [ADR-0008](../adr/0008-abi-parity-and-snapshot-replay.md), [ADR-0009](../adr/0009-morph.md), [ADR-0010](../adr/0010-component-architecture.md), [ADR-0011](../adr/0011-adaptive-fidelity-unification.md), [ADR-0012](../adr/0012-testing.md).
* Research: `28` dossiers under [dossiers/](../dossiers/README.md) and `12` read-only submodules under `third_party/`.

## Future Improvements

* **Track A `export-sharbh` milestone:** Emit `tokens.rs` and verbatim `invariants.rs` after `e-pn09` lands.
* **`DESKTOP_ARENA` v2 C11 ABI:** Add growable caller-owned slabs once `srx-sn` emits `v2` headers (updating `crates/pn-xtask/src/abi.rs` and `docs.rs`).
* **Separate GPU benchmark manifest:** Compare `blade-graphics` against `wgpu` + `vello_hybrid` outside `crates/pn-ffi/Cargo.lock`.
* **Stage 2 native `.sn` leaves RFC:** Evaluate `SRX_LEAF_<NAME>=rust|sn` after `SN-INTEROP-1..4` close.
* **`PnDisplayList` alias cleanup:** Add the portable alias per [ADR-0005](../adr/0005-namespace-and-governance.md) at `v0.3.0`.

---

## Detailed Implementation Plan

Scope below is trimmed strictly to `e-pn11` (CPU-first `pn-ffi --features desktop-host` spike).

### Target Files to Create or Modify

#### 1. `adr/0013-desktop-host-and-staged-shulni.md` (Create), `adr/README.md`, `adr/0001-toolkit.md`, `adr/0007-airgap-proximity.md`, `.agents/` (Modify)
* **Scope:** Governance records (`ADR-0013`, next free ID after `ADR-0012` testing).
* **Changes:** Record the four decisions in `ADR-0013` (initial status `Proposed`). Register it in `adr/README.md`. Amend `ADR-0001` (proactive spike; `MIT` -> `Apache-2.0` on line `23`). Amend `ADR-0007` (scoped `zbus` strictly for `accesskit_unix`). Update `.agents/` rules and run `cargo xtask agents render`.

#### 2. `plan/epics/e-pn11-desktop-host.md`, `plan/tasks/t-pn11-*.md`, `features/freeze.md`, `features/ledger.yaml` (Create / Modify / Sync)
* **Scope:** Backlog DAG and feature ledger (`e-pn11`, `PN-F-038`–`PN-F-039`, updating `features/freeze.md` header count `37 -> 39`).
* **Changes:** Add three task files with `id`, `title`, `status`, `priority`, `epic`, `milestone`, and `depends_on` TOML keys:
  * `plan/tasks/t-pn11-deny-and-manifest.md`
  * `plan/tasks/t-pn11-desktop-host-spike.md`
  * `plan/tasks/t-pn11-three-os-ci.md`
  Run `cargo xtask plan sync`.

#### 3. `crates/pn-ffi/deny.desktop-host.toml` (Create) & `NOTICE` (Modify)
* **Scope:** Scoped host supply-chain allowlist.
* **Changes:** Set `[graph] all-features = false` and `features = ["desktop-host"]`. Add `Unicode-3.0` and `Zlib` under `[licenses]` while keeping `OFL-1.1`, `GPL`, `LGPL`, `AGPL`, and `MPL-2.0` excluded. Add `wrappers = ["accesskit_unix"]` for `zbus`. Keep all BLE and TLS crate bans (`openssl-sys`, `native-tls`, `aws-lc-rs`, `aws-lc-sys`). Record exact `Unicode-3.0` and `Zlib` notices in `NOTICE`. Leave root `deny.toml` untouched.

#### 4. `crates/pn-ffi/Cargo.toml` (Modify)
* **Scope:** Excluded leaf manifest (`#![deny(unsafe_code)]`, no `[workspace]` table).
* **Changes:** Add `publish = false`. Keep `default = []` zero-dependency. Move `pn-core`, `pn-platform`, and `pn-render` to `[dependencies]` with `optional = true` and `dep:pn-core`, `dep:pn-platform`, `dep:pn-render` inside `desktop-host`. Pin `winit`, `softbuffer`, `parley`, `harfrust`, `skrifa`, `swash`, `accesskit`, and `accesskit_winit`; target-gate `accesskit_unix` to `cfg(target_os = "linux")`. Declare `[[example]] name = "srx-gui-desktop"` and `[[test]] name = "desktop_host_contract" required-features = ["desktop-host"]`.

#### 5. `crates/pn-ffi/src/desktop_host/mod.rs` & `crates/pn-ffi/src/lib.rs` (Create / Modify)
* **Scope:** One concrete `DesktopHost` struct behind `#[cfg(feature = "desktop-host")]`.
* **Changes:** Wrap `os_leaf.rs`, `SoftwareCompositor` + `softbuffer`, `FramePacer::next_deadline_us`, `GpuRecoveryController`, `GlyphRasterizer` fallback, `quarantine_clipboard`, `KeybindingResolver`, `UiStateStore`, local `parley`/`harfrust`/`swash` shaping cache, and `accesskit_winit`. Confine `#[allow(unsafe_code)]` with `// SAFETY:` comments strictly to raw window/surface handle calls. Keep `pub mod desktop_host` gated with `#[cfg(feature = "desktop-host")]`.

#### 6. `crates/pn-ffi/src/rollback.rs` (Modify)
* **Scope:** Unified backend rollback selector.
* **Changes:** Extend `SRX_GUI_BACKEND=gpui|srx-sbc|prangri` alongside `SRX_CORE_BACKEND=rust|shulni|dual`. Gate `RingTelemetrySink` calls behind `#[cfg(feature = "desktop-host")]`. Verify `ui-state.v1.json` `.bak` rotation (`crates/pn-platform/src/state.rs`).

#### 7. `crates/pn-ffi/tests/desktop_host_contract.rs` (Create)
* **Scope:** Integration tests (`required-features = ["desktop-host"]`).
* **Changes:** Test `CUJ 2` GPU-loss fallback with sealed Band 2 rejecting `CachedVectorTile`, `3`-in-`60 s` flap-breaker, `0 Hz` outer-loop dormancy counters, `VER-SURF-36` preedit freezing `BufferRev`, and `SRX_GUI_BACKEND=prangri` parsing/error sanitization.

#### 8. `.github/workflows/ci.yml` (Modify)
* **Scope:** Root isolation fix plus three-OS matrix (`ubuntu-latest`, `macos-latest`, `windows-latest`).
* **Changes:** Pass `--no-default-features` to the existing root `pn-ffi` `cargo deny` step (`lines 451-455`). Add `pn-ffi-desktop-host` running standalone `cargo fmt --manifest-path crates/pn-ffi/Cargo.toml -- --check`, `cargo clippy`, `cargo test`, `cargo deny`, `cargo tree -e normal -i zbus`, Linux dev libs (`libxkbcommon-dev`, `libwayland-dev`, `libx11-dev`, `libxcb-*`, `libfontconfig1-dev`, `pkg-config`) + `xvfb-run` with `DBUS_SYSTEM_BUS_ADDRESS` unset, `ldd` (Linux `GLIBC <= 2.35`, zero `libdbus-1.so.3`/`libbluetooth*`/`libgtk*`/`libwebkit*`/`libssl*`), `otool -L` (macOS zero `CoreBluetooth`), and `dumpbin /dependents` (Windows) on `srx-gui-desktop`. Confirm `crates/pn-ffi/build.rs` no-op on Windows.

#### 9. `CHANGELOG.d/20261226-desktop-host-spike.md` (Create) & Generated Sync
* **Scope:** Changelog fragment with required ASD-STE100 header fields (`docs.rs:197,440-445`) plus `cargo xtask docs sync` and `cargo xtask plan sync`.

### Verification Plan

* **Compilation & Formatting:** `cargo fmt --all -- --check`, `cargo fmt --manifest-path crates/pn-ffi/Cargo.toml -- --check`, `cargo check --workspace`, `cargo check --manifest-path crates/pn-ffi/Cargo.toml`, and `cargo check --manifest-path crates/pn-ffi/Cargo.toml --features desktop-host` on three OSes.
* **Tests:** `cargo test --workspace`, `cargo test --manifest-path crates/pn-site/Cargo.toml`, `cargo test --manifest-path crates/pn-ffi/Cargo.toml`, and `cargo test --manifest-path crates/pn-ffi/Cargo.toml --features desktop-host`.
* **Supply Chain:** `cargo deny check --config deny.toml` (root and default `pn-ffi` with `--no-default-features`); `cargo deny --manifest-path crates/pn-ffi/Cargo.toml --features desktop-host check --config crates/pn-ffi/deny.desktop-host.toml`; `cargo tree -e normal -i zbus`; `ldd` / `otool -L` / `dumpbin /dependents` on `srx-gui-desktop`.
* **Governance:** `cargo xtask docs check`, `cargo xtask plan check`, `cargo xtask agents check`, `cargo xtask gates check`, `cargo xtask changelog check`, `cargo xtask abi check`, `cargo xtask sbom --check`, `cargo xtask site check`, and `cargo xtask hook pre-commit` (note `gates.rs:7-8` hardcodes `22+8` and `agents check` / `hook pre-commit` delegate to `srx-flow`).
* **Runtime & Coverage:** `VER-SURF-36` and `VER-SURF-06` (`DBUS_SYSTEM_BUS_ADDRESS` unset on Linux), `CUJ 2` GPU-loss fallback, `0 Hz` idle (`90 s`), `W1`–`W4` (`N >= 5` runs, `p99 <= 12 ms` typing, `8.33 ms` `120 Hz` interval, `Target`), and `>= 80%` branch coverage via `cargo llvm-cov --branch` on new `crates/pn-ffi/src/desktop_host/` pure-Rust modules.
