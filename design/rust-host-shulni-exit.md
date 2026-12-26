# Prangri Rust-First Desktop Host Leaf and Staged Shulni Evolution

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Proposed
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-26
* **References:** [Architecture](./architecture.md) | [Roadmap](./roadmap.md) | [Component Architecture](./component-architecture.md) | [Renderer](./renderer.md) | [Dossiers Index](../dossiers/README.md) | [ADR-0001](../adr/0001-toolkit.md) | [ADR-0003](../adr/0003-shulni-exclusive.md) | [ADR-0004](../adr/0004-shulni-evolution.md) | [ADR-0006](../adr/0006-os-leaf-ime-dpi-a11y.md) | [ADR-0007](../adr/0007-airgap-proximity.md)

---

## Overview

This design defines how **Prangri (`pn`)** delivers real native desktop rendering in Rust today without breaking its ten zero-dependency core crates, its six-surface budgets, or its Shulni (`.sn`) migration path.

Four architecture decisions are locked for this brief:

1. **Track A Sharbh integration:** Drop the `SrxDisplayList -> GPUI` paint adapter and multi-file `.rs` widget export. Keep Sharbh Track A native on patched `gpui 0.3.x` behind semantic `StranglerSeam`, sharing only generated `brand/tokens.toml` values and zero-dependency invariant micro-kernels (`sanitize`, `EscPrecedence`, `300 ms` modal cooldown) until Prangri's desktop host beats GPUI.
2. **Single-leaf desktop host boundary:** Host modular permissive Rust desktop leaf crates inside existing `crates/pn-ffi` behind an opt-in `desktop-host` Cargo feature with a scoped host `deny.toml` policy. Keep the ten workspace core crates zero-dependency and `#![forbid(unsafe_code)]`.
3. **Stage 1 normative, Stage 2 gated:** Keep [ADR-0004](../adr/0004-shulni-evolution.md) normative through `v1.0` (pure `.sn` core running on replaceable Rust or C platform leaves). Track Stage 2 native `.sn` OS, GPU, IME, and Web leaves as a gated future RFC requiring `SN-INTEROP-1..4` and measured per-leaf wins.
4. **Private preview until gates pass:** Keep all crates `publish = false` until `G14` SBC hardware gates and desktop `W1`–`W4` plus `VER-SURF-36` beat-gates pass.

---

## Glossary and Lifecycle Mapping

Canonical Trinity naming uses **Sharbh Trika** (`Sharbh` center ADE, `Shulni` Right Wing language, `Prangri` Left Wing GUI toolkit).

| Label | Meaning | Relation to This Design |
| :--- | :--- | :--- |
| `Track A` (`Phase B1`) | Sharbh desktop shell on patched `gpui 0.3.x` behind `StranglerSeam` | Stays native and unblocked until desktop graduation |
| `Wave 2` / `Wave 3` | Existing `.sn` modules (`10` `wave2/`, `10` `wave3/` packages, `SRX_ABI_VERSION = 1u`) | Closed `SN-PREREQ-1..3` on fixed `SBC_SLAB` caps |
| `DESKTOP_ARENA` | Proposed growable caller-owned slab ABI (`SRX_ABI_VERSION = 2u`) | Required for desktop `.sn` workloads alongside `v1` `SBC_SLAB` |
| `M0`–`M4` | Three-layer `pn-widgets` milestones in [Component Architecture](./component-architecture.md) | Upstream widget architecture consumed by this design |
| `pn_host_spi` | Bidirectional four-part flat-slab host contract | Connects pure core to `pn-ffi` `desktop-host`, SBC, Web, and future leaves |
| `TextMetricsOracle` | Zero-dependency text measurement interface in `pn-core` | Prevents shaping crates from leaking into zero-dep core |
| `Stage 1` | Pure `.sn` toolkit core on replaceable Rust or C leaves | Normative path through `v1.0` |
| `Stage 2` | Native `.sn` OS, GPU, IME, and Web leaves | Gated future RFC after `SN-INTEROP-1..4` |

---

## Modular Rust Leaf Crates and `deny.toml` Audit

Prangri does not depend on monolithic `gpui` or `rune` runtime crates inside its shipping toolkit. Instead, `crates/pn-ffi` (`desktop-host` feature) evaluates modular permissive leaf crates underneath the four-part `pn_host_spi`.

| Layer | Candidate Crate | Direct License | Scoped Host `deny.toml` Audit Note |
| :--- | :--- | :--- | :--- |
| Windowing & Events | `winit` | `Apache-2.0` | Transitive deps pull `Unicode-3.0` and `Zlib`; requires IME spike (`VER-SURF-36`) |
| CPU Surface | `softbuffer` | `MIT OR Apache-2.0` | Clean direct deps; proc-macro features pull `Unicode-3.0` under `all-features` |
| GPU 2D Vector | `vello` / `vello_hybrid` | `Apache-2.0 OR MIT` | Linebender sparse-strip and compute pipeline; inherits `wgpu` (`Unicode-3.0`, `Zlib`) |
| CPU 2D Vector | `vello_cpu` / `tiny-skia` | `Apache-2.0 OR MIT` / `BSD-3-Clause` | Deterministic CPU fallback renderers for `CUJ 2` and software lanes |
| Low-Level GPU | `wgpu` / `blade-graphics` | `MIT OR Apache-2.0` / `MIT` | Benchmark lean `blade-graphics` against `wgpu` for binary size and LTO RAM |
| Text Layout | `parley` / `harfrust` | `Apache-2.0 OR MIT` / `MIT` | Pure-Rust shaping adopted by Slint `1.14+`; pulls ICU4X (`Unicode-3.0`) |
| Font Scaling | `skrifa` / `swash` | `Apache-2.0 OR MIT` | `swash` passes direct allowlist; adding `fontdb` pulls `slotmap` (`Zlib`) |
| Accessibility | `accesskit` / `accesskit_winit` | `MIT OR Apache-2.0` / `Apache-2.0` | Linux `accesskit_unix` pulls **`zbus`**, banned by core `deny.toml` (`ADR-0007`) |

**Supply-chain rule:** Core `deny.toml` stays locked to its eight-license allowlist and zero-`zbus` BLE wall. Only `crates/pn-ffi` when compiled with `--features desktop-host` receives a scoped host `deny.toml` policy covering `Unicode-3.0`, `Zlib` (with `NOTICE` attributions), and an explicit Linux accessibility decision (scoped non-BLE `zbus` allowance for AT-SPI2 or a zero-`zbus` Unix-socket adapter). Both Linux `ldd`, macOS `otool -L`, and `windows-latest` CI jobs must audit that feature slice.

---

## Contemporary Full Rust GUI Frameworks — Pattern Matrix

All `12` upstream reference repositories (`gpui`, `rune`, `xilem`, `iced`, `floem`, `makepad`, `vizia`, `Ribir`, `freya`, `dioxus`, `blitz`, `waterui`) are forked under `SharbhDev` and pinned as read-only submodules in `third_party/`. None of them enter the workspace `Cargo.toml` dependency graph. Full evaluations live in the `22` dossiers under [dossiers/](../dossiers/README.md).

| Framework | Clean-Room Pattern Extracted | Target Prangri Surface | Refused Weakness |
| :--- | :--- | :--- | :--- |
| `gpui` | `120 Hz` instanced glyph/box batching (`Target`) | `GpuRasterLeaf` batch contract | `~23 MB` WASM (`Reported`), `cbindgen` patch burden, `Entity<T>` leaks |
| `rune` | `cpu-boot` software fallback and headless gate driver | `pn-ffi` CPU path and `srx-gui gates` | `76`-crate footprint, git-pinned deps, `10 GB` fat-LTO builds |
| `xilem` + `masonry` | Medium-grained view diffing and modular leaf layering | `pn-ffi` `desktop-host` and `pn_host_spi` | Pre-`1.0` churn and `Unicode-3.0` leakage into core |
| `iced` | Typed message queue blocking arbitrary widget mutation | `WidgetAction` -> `UiIntent` single queue | Elm full-tree diffing and monolithic `wgpu` coupling |
| `floem` | Fine-grained reactive signals avoiding full repaints | `pn-layout` `SignalGraph` and `0 Hz` idle | Tight `taffy` and `peniko` runtime coupling |
| `makepad` | Instanced SDF primitive batching | `GpuRasterLeaf` draw-call contract | Custom DSL lock-in and bundled `OFL-1.1` fonts |
| `vizia` | Reactive lens bindings and semantic token cascade | `brand/tokens.toml` -> `ComponentTokens` | Heavy Skia or `femtovg` renderer weight; no SBC floor |
| `ribir` | Non-intrusive separation of state and presentation | `pn-widgets::primitives` headless state | Heavy proc-macro compile times and `wgpu` lock-in |
| `freya` | Declarative hooks paired with structured `AccessKit` | `pn-core::a11y` `AriaMirrorNode` (`16` roles) | C++ Skia (`skia-safe`) binary and build weight |
| `dioxus` + `blitz` | Local state hygiene and native-DOM ARIA semantics | `pn-web` `sr-only` mirror (`style-src 'self'`) | `MPL-2.0` Stylo dependency (excluded from linkage) |
| `waterui` | Minimal state-driven view binding surface | Future Shulni `.sn` view API study | Early maturity; missing six-surface gates |

---

## Bidirectional `pn_host_spi` and `TextMetricsOracle`

`SrxDisplayList` covers outbound draw commands only. A real desktop host also supplies inbound events, IME geometry, accessibility queries, and text metrics before layout runs.

```mermaid
flowchart TD
    App["Sharbh Track A or Host App"] --> Seam["StranglerSeam (ViewModel/UiIntent)"]
    Seam --> Core["Pure Core (10 crates or .sn)"]
    Core --> Oracle["TextMetricsOracle (zero-dep)"]
    Core --> Spi["pn_host_spi (4 stateless leaves)"]
    Spi --> Win["WindowInputLeaf (winit + IME)"]
    Spi --> Gpu["GpuRasterLeaf (GPU + CPU)"]
    Spi --> Txt["TextShapeLeaf (parley/swash)"]
    Spi --> A11y["A11yLeaf (AccessKit/ARIA)"]
```

1. **Four stateless leaf sub-SPIs:** Partition `crates/pn-ffi` `desktop-host` behind `WindowInputLeaf`, `GpuRasterLeaf`, `TextShapeLeaf`, and `A11yLeaf`. Keep focus policy, `EscPrecedence`, `300 ms` modal cooldown, and `FramePacer` timers strictly inside the pure core.
2. **Zero-dependency `TextMetricsOracle`:** Define a minimal flat-slab-friendly interface in `pn-core` (`shape_and_measure -> run_id`, `caret_x`, `hit_test_x`).
   * `pn-sbc` and deterministic CI replay supply `FixedCellOracle` (`8x16` cells, `0 B` overhead, `Target`).
   * `pn-ffi` `desktop-host` supplies `TextShapeLeaf` and caches each shaped run by `run_id` to prevent double-shaping between layout and paint.
   * `pn-web` supplies monospace fast-path or browser measurement.
3. **Closed bidirectional payload:** Outbound carries `SrxDisplayList`, shared `glyph_buf`, `AriaMirrorSnapshot`, `ImeCandidateRect`, cursor kind, and `next_deadline_us`. Inbound carries `WidgetEvent`, quarantined clipboard payloads (`INV-GUI-02`), DPI changes, and caller-supplied `now_ms`.

---

## Track A Sharbh Integration and Staged Shulni Exit

### Track A (`gpui 0.3.x`) Posture

Do not place `SrxDisplayList` above `gpui 0.3.x` and do not copy multi-file `pn-widgets` `.rs` sources into Sharbh. Inside GPUI, a nested display-list element cannot seal Band 2 (`INV-GUI-08`, `VER-SURF-27`) against outer GPUI `deferred()` overlays, focus handles, or clipboard handlers. It also duplicates `taffy` layout, breaks UTF-16 `EntityInputHandler` IME sync, and omits `AccessKit` semantics.

Instead, Track A consumes:

* Generated design tokens derived from `brand/tokens.toml`.
* Optional zero-dependency pure invariant micro-kernels (`sanitize`, `EscPrecedence`, `300 ms` modal cooldown) emitted with a SHA-256 verification manifest via an explicit `--out <dir>` CLI flag (never hardcoded sibling paths).

### Stage 1 (Normative Through `v1.0`) and Stage 2 (Gated Future RFC)

* **Stage 1 (`DESKTOP_ARENA` v2 on `pn-ffi` leaves):** Keep `SBC_SLAB` frozen at `SRX_ABI_VERSION = 1u`. Introduce growable caller-owned `DESKTOP_ARENA` slabs (`SRX_ABI_VERSION = 2u`) for desktop `.sn` modules. Run dual-run parity (`SRX_CORE_BACKEND=rust|shulni|dual`, `N >= 10,000` soak frames, `0` display-list/digest mismatches, C11 UBSan clean, `p99 <= 8.33 ms` `Target`) before deleting duplicate Rust core modules (`P-06`).
* **Desktop Graduation Gates (Separate from Web `W5`):** Sharbh graduates from `gpui 0.3.x` to Prangri's desktop host only after beating or tying patched `gpui 0.3.x` on `W1`–`W4`, `VER-SURF-06`, `VER-SURF-30`, and `VER-SURF-36` across macOS, Linux, and Windows (`N >= 5` statistical runs), followed by a Sharbh `P-12` amendment ADR. Web `W5` (`<= 2.0 MiB` gzip, `<= 1.5 s` failover, `Target`) gates Web separately.
* **Stage 2 (Gated Future RFC, `SN-INTEROP-1..4`):** Rewriting Objective-C AppKit/Metal, Win32/COM/TSF/DX12/UIA, Wayland/AT-SPI2/Vulkan, and browser WebGPU bindings directly in `.sn` is deferred out of `v1.0`. Opening a Stage 2 RFC requires closing:
  * `SN-INTEROP-1`: Foreign C ABI imports, callback trampolines, thread affinity, and ASan/UBSan safety.
  * `SN-INTEROP-2`: Native GPU submission and `1x`-DPI shaping parity (`<= 5%` stem-contrast delta, `Target`).
  * `SN-INTEROP-3`: Native IME (`VER-SURF-36`) and accessibility (`VER-SURF-06`) across all three desktop operating systems.
  * `SN-INTEROP-4`: Native `wasm32` browser bindings within `<= 2.0 MiB` gzip (`Target`) and `<= 1.5 s` Canvas2D failover (`Target`).
  * Each Stage 2 leaf swaps independently behind `SRX_LEAF_<NAME>=rust|sn` with the Rust leaf serving as its live parity oracle.

---

## Observability, Telemetry, and Rollback

1. **Runtime provenance:** Emit active backend tag (`gpui` | `pn-host-rust` | `pn-host-sn-stage1` | `dual`) and token/micro-kernel manifest SHA-256 into `RingTelemetrySink`, scrubbed by `scrub_k_inv_12`.
2. **Zero-allocation `HostFrameTelemetry`:** Record `present_us`, `wake_reason` (to diagnose `0 Hz` idle regressions under `PN-AF-007`), `dropped_ops`, `glyph_buf_truncations`, `band2_ops_rendered`, and `device_lost_count`.
3. **One-restart rollback:** Preserve identical `ui-state.v1.json` (with `.bak` rotation per `VER-SURF-29`) and WAL draft recovery across `SRX_DESKTOP_HOST=gpui|prangri` and `SRX_CORE_BACKEND=rust|shulni|dual`. Surface `catch_unwind` / `SRX_FFI_PANIC_STATUS` faults without crashing the host daemon.

---

## Goals vs. Non-Goals

* **Goals:** Ship real native desktop windows via modular permissive Rust leaves behind `pn-ffi` (`desktop-host`); preserve zero-dep `#![forbid(unsafe_code)]` across all ten core crates; protect SBC (`<= 32 MiB` `VmRSS`, `Target`), Web (`<= 2.0 MiB` gzip, `Target`), and `0 Hz` idle budgets; formalize `pn_host_spi` and `TextMetricsOracle`; keep `third_party/` read-only outside compilation and site JS scans.
* **Non-Goals:** Embedding monolithic `gpui` or `rune` runtimes inside Prangri; placing `SrxDisplayList` above Track A `gpui 0.3.x`; copying multi-file `pn-widgets` `.rs` trees without Cargo imports; publishing `0.x` Rust crates before beat-gates pass; committing Stage 2 zero-Rust OS drivers onto the `v1.0` roadmap.

---

## Alternatives Considered

* **`SrxDisplayList -> GPUI` adapter with multi-file `.rs` widget export:** Rejected. Breaks Band 2 sealing (`INV-GUI-08`), contradicts [Renderer](./renderer.md), fails dependency closure (`pn-widgets` imports `pn-core`, `pn-layout`, `pn-sbc`), renders blank text before `PaintContext` lands, and deadlocks `P-06` Rust deletion during Stage 1.
* **Separate excluded `crates/pn-host-desktop` crate:** Rejected. Duplicates `crates/pn-ffi` (`os_leaf.rs`, `rollback.rs`) and violates the single-leaf rule in [ADR-0004](../adr/0004-shulni-evolution.md), [ADR-0006](../adr/0006-os-leaf-ime-dpi-a11y.md), and `P-02`.
* **Building Prangri directly on monolithic `gpui` or `rune`:** Rejected. `gpui` carries `~23 MB` WASM (`Reported`) and `Entity<T>` leak risk; `rune` carries `76` crates, git-pinned deps, and `10 GB` fat-LTO builds (`dossiers/rune/README.md`).
* **Committing Stage 2 zero-Rust OS leaves into `v1.0`:** Rejected. Adds an estimated `5`–`10` person-years of ObjC/COM/Wayland/GPU driver churn and breaks `sn-verify --strict-no-trap` TCB scope before Stage 1 proves value.
* **Publishing unstable `0.x` Rust crates immediately:** Rejected. Creates SemVer drag on oracle code before `G14` and desktop `W1`–`W4` beat-gates pass.

---

## Governance Amendment Checklist

Assign next-free `ADR-*`, `PN-F-*`, and `e-pn*` IDs at merge time on `main`. Update `.agents/` and run `cargo xtask agents render` instead of editing `AGENTS.md` or `GEMINI.md` directly.

* Amend [ADR-0001](../adr/0001-toolkit.md) for proactive `pn-ffi` `desktop-host` evaluation and `Apache-2.0` consistency.
* Confirm [ADR-0003](../adr/0003-shulni-exclusive.md) and [ADR-0004](../adr/0004-shulni-evolution.md) keep Stage 1 normative with Stage 2 gated by `SN-INTEROP-1..4`.
* Scope host `deny.toml` (`Unicode-3.0`, `Zlib`, and Linux AT-SPI2 `zbus` vs. Unix-socket policy) against [ADR-0007](../adr/0007-airgap-proximity.md).
* Align `principles/confinement.md` (`P-02`) and `principles/shulni.md` (`P-06`) with closed `SN-PREREQ-1..3` and `pn-ffi` `desktop-host`.
* Wire `crates/pn-ffi --features desktop-host` into CI on `ubuntu-latest`, `macos-latest`, and `windows-latest` with `cargo deny`, `ldd`/`otool -L`, and `W1`–`W4` checks.
