# ADR-0013: Opt-In `pn-ffi` `desktop-host` Leaf and Staged Shulni Evolution

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Proposed
* **Standard:** ASD-STE100 Issue 9
* **Date:** `2026-12-26`
* **Scope:** `crates/pn-ffi --features desktop-host`, scoped `deny.desktop-host.toml`, Track A Sharbh boundary, Stage 1/Stage 2 Shulni (`.sn`) gating, and `publish = false` policy.

## Context

Prangri keeps ten pure-Rust workspace crates zero-dependency under `#![forbid(unsafe_code)]` and keeps `crates/pn-ffi` zero-dependency by default (`default = []`).

To verify native desktop windows, CJK IME, `1x`-DPI legibility, and `AccessKit` trees (`VER-SURF-36`, `VER-SURF-06`) across macOS, Linux, and Windows, Prangri needs modular permissive desktop crates without weakening root `deny.toml` or blocking Sharbh Track A (`gpui 0.3.x`).

## Decision

1. **Opt-in `pn-ffi --features desktop-host` leaf:**
   * House one concrete `DesktopHost` struct inside existing `crates/pn-ffi` behind `--features desktop-host` and `#[cfg(feature = "desktop-host")]`.
   * Reuse `os_leaf.rs`, `pn-render::SoftwareCompositor`, `FramePacer::next_deadline_us`, `GpuRecoveryController`, `UiTelemetryEvent`, `SecurityCounters`, and `SRX_GUI_BACKEND=gpui|srx-sbc|prangri`.
   * Keep default `crates/pn-ffi` and all ten core crates zero-dependency.
   * Isolate `desktop-host` supply-chain checks in `crates/pn-ffi/deny.desktop-host.toml` (`[graph] all-features = false`, `features = ["desktop-host"]`, `Unicode-3.0`, `Zlib`, and `zbus` strictly behind `wrappers = ["accesskit_unix", "atspi-common", "atspi-proxies"]`).
2. **Track A Sharbh stays native on `gpui 0.3.x`:**
   * Do not place `SrxDisplayList` above GPUI or copy multi-file `pn-widgets` `.rs` trees into Sharbh.
   * Defer the `export-sharbh` token and invariant micro-kernel generator until `e-pn09` (`t-pn09-m1-primitives`) lands canonical primitives.
3. **Stage 1 normative, Stage 2 gated:**
   * Keep [ADR-0004](./0004-shulni-evolution.md) normative through `v1.0`.
   * Defer `DESKTOP_ARENA` v2 (`SRX_ABI_VERSION = 2u`) until `srx-sn` emits `v2` headers.
   * Keep Stage 2 native `.sn` OS, GPU, IME, and Web leaves behind a future RFC requiring `SN-INTEROP-1..4` and measured per-leaf wins.
4. **Private preview until beat-gates pass:**
   * Set `publish = false` on `crates/pn-ffi/Cargo.toml`.
   * Keep `pn-ffi` unpublished.
   * [ADR-0016](./0016-desktop-preview.md) lifts publication only for the named `v0.1.0-alpha.N` desktop artifacts: implementation crates, `pn-desktop`, and `pn-kit`.
   * Keep later beat-gates on their own tags.

## Consequences

* Root `deny.toml` stays unchanged for core, SBC, Web, and default `pn-ffi` builds (`crates/pn-ffi/deny.default.toml`).
* Desktop leaf dependencies stay isolated from default `pn-ffi`, preserving `#![forbid(unsafe_code)]` on all ten core crates.
* [ADR-0016](./0016-desktop-preview.md) moves the public desktop window leaf to published `pn-desktop`. `pn-kit` `window` depends on `pn-desktop`. This split avoids a cycle with `pn-ffi --features kit-driver`.
* Follow-on GPU backend benchmarks (`blade-graphics` versus `wgpu` + `vello_hybrid`) stay in a separate manifest outside `crates/pn-ffi/Cargo.lock`.

## Cross-References

* [ADR Index](./README.md) | [ADR-0001](./0001-toolkit.md) | [ADR-0004](./0004-shulni-evolution.md) | [ADR-0006](./0006-os-leaf-ime-dpi-a11y.md) | [ADR-0007](./0007-airgap-proximity.md)
* [Desktop Host Design](../design/rust-host-shulni-exit.md)
* [Epic e-pn11-desktop-host](../plan/epics/e-pn11-desktop-host.md)
