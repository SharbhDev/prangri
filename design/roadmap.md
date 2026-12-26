# Prangri Release Roadmap (`v0.0.1` to `v1.0.0`)

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Roadmap
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-26
* **References:** [Prangri Vision](./prangri.md) | [Architecture](./architecture.md) | [Rust Host & Shulni Exit](./rust-host-shulni-exit.md) | [Component Architecture](./component-architecture.md) | [GTM Strategy](./gtm.md) | [Feature Backlog](../plan/README.md) | [ADR-0003](../adr/0003-shulni-exclusive.md) | [ADR-0004](../adr/0004-shulni-evolution.md)

This roadmap charts Prangri's non-blocking evolution from a ten-crate pure-Rust oracle (`v0.0.1`) to a Shulni-native multi-surface GUI toolkit (`v1.0.0`). Every `.sn` migration and Sharbh `gpui` graduation step requires passing explicit deterministic gates. All crates remain `publish = false` until `G14` SBC and desktop `W1`–`W4` plus `VER-SURF-36` beat-gates pass.

---

## 1. Milestone Flow

```mermaid
flowchart LR
    V00["v0.0.1: Oracle + 28 Dossiers"] --> W0["v0.1.0: SBC Hardware G14"]
    W0 --> DH["v0.2.0-a: pn-ffi desktop-host"]
    DH --> W3["v0.2.x: Stage 1 .sn Core v2"]
    W3 --> W4["v0.3.0: Web, TV, gpui Beat"]
    W4 --> GA["v0.4-1.0: Standalone GA"]
    GA -.-> S2["Future RFC: SN-INTEROP-1..4"]
```

---

## 2. Shulni Compiler Prerequisites (`SharbhDev/shulni`)

Prangri closed `SN-PREREQ-1..3` on fixed `SBC_SLAB` caps (`10` Wave 3 packages, `SRX_ABI_VERSION = 1u`). Desktop `.sn` scale-up requires `DESKTOP_ARENA` v2. Stage 2 native `.sn` OS leaves stay gated behind a future RFC:

| Prerequisite | Required `srx-sn` Capability | Status / Gate |
| :--- | :--- | :--- |
| **`SN-PREREQ-1..3`** | Mutable arrays/slices, flat-slab C11 ABI, and `wasm32` emitter (`<= 2.0 MiB` gzip, `Target`) | **Closed** (`SBC_SLAB` v1) |
| **`DESKTOP_ARENA` v2** | Growable caller-owned flat-slab ABI (`SRX_ABI_VERSION = 2u`) coexisting with frozen `v1` `SBC_SLAB` | Required for Stage 1 desktop `.sn` cutover |
| **`SN-INTEROP-1..4`** | C ABI callbacks, GPU/shaping parity, OS IME/A11y, and `wasm32` WebGPU bindings | **Gated future RFC** (post-`v1.0` Stage 2) |

---

## 3. Release & Wave Partition

| Version / Wave | Scope & Deliverables | Hard Exit Gate | Status |
| :--- | :--- | :--- | :--- |
| **`v0.0.1` (Wave 0–3 Scaffold)** | `10` zero-dep `pn-*` crates, `22` live gates, `pn-diff`, `10` Wave 2 + `10` Wave 3 `.sn` packages, `pn-ffi` (`os_leaf` + rollback), `pn-site`, `28` dossiers, `12` `third_party/` reference submodules. | `cargo test --workspace`, `22/22` gates, `pn-site check`, `G16` UBSan ABI parity. | **Complete** |
| **`v0.1.0` (SBC Wedge)** | Physical `512 MiB` ARM SBC (Pi Zero 2 W) deployment of `srx-sbc` KMS/DRM (`C8` + `GAMMA_LUT` or `RGB565`). First external `Apache-2.0` Misery-Floor release. | `G14`: `<= 32 MiB` idle `VmRSS` (`Measured`), `< 0.5%` dormant CPU, `<= 300 LOC` probe, `1,000` tear-free frames (`G13`). | Planned (`e-pn02`) |
| **`v0.2.0-alpha` (`pn-ffi` `desktop-host`)** | Opt-in `desktop-host` feature inside `crates/pn-ffi` (concrete `DesktopHost` reusing `os_leaf.rs`, `SoftwareCompositor`, `FramePacer`, `GpuRecoveryController`, scoped `deny.desktop-host.toml`, three-OS CI). Modular leaves (`winit`, `softbuffer`, `parley`/`harfrust`/`swash`, `accesskit`). Track A Sharbh stays native `gpui 0.3.x` behind `StranglerSeam`; `export-sharbh` and `DESKTOP_ARENA` v2 follow after `e-pn09` and `srx-sn` v2. | `VER-SURF-36` IME/`1x`-DPI passes on macOS, Linux, and Windows; scoped `deny.toml`, `ldd`/`otool -L`/`dumpbin /dependents` clean. | Planned (`e-pn11`) |
| **`v0.2.0` (Stage 1 `.sn` Core v2)** | Migrate desktop pure core into `.sn` using `DESKTOP_ARENA` (`SRX_ABI_VERSION = 2u`) behind `DesktopHost` while keeping Rust/C leaves replaceable. Delete each duplicate Rust core immediately after parity soak. | Bit-exact dual-run parity (`N >= 10,000` frames, `0` digest mismatches), zero `W1`–`W4` regression, one-restart rollback verified. | Planned (`e-pn05`) |
| **`v0.3.0` (Web, TV, Sharbh Graduation)** | Separate Desktop Graduation (`W1`–`W4`, `VER-SURF-06`, `VER-SURF-30`, `VER-SURF-36` across `3` OSes, `N >= 5` runs) from Web `W5` (`<= 2.0 MiB` gzip, `<= 1.5 s` failover, `Target`) and `72 h` TV soak (`VER-SURF-49`/`50`). | Beats or ties `gpui 0.3.x` on desktop gates; passes `W5` independently; opens Sharbh `P-12` amendment ADR. | Planned (`e-pn06`) |
| **`v0.4.0`–`v1.0.0` (Standalone GA)** | Self-hosted Shulni (`G8`), public crate release gate lifted (`publish = false` removed only after `G14` + `W1`–`W4` + `VER-SURF-36`), external docs, and frozen `SRX_ABI_VERSION` / `PN_ABI_VERSION` `1.0` contract. | Zero open Blocker issues, cross-OS release attestations, frozen ABI golden tests. | Planned (`e-pn07`) |
| **Post-`v1.0` (Stage 2 RFC)** | Optional replacement of individual `pn_host_spi` Rust leaves with native `.sn` bindings (`SRX_LEAF_<NAME>=rust|sn`). `ADR-0004` stays normative until measured wins justify an amendment. | `SN-INTEROP-1..4` closed plus per-leaf measured win over Rust leaf oracle. | Gated Future RFC |

---

## 4. Crate-by-Crate Retirement & Rollback Matrix

Once a `.sn` module passes dual-run equivalence against its Rust oracle across all `22+` gates, Prangri executes a strict three-step cutover:

1. **Shadow parity (`1` release cycle):** Run both Rust oracle and `.sn` module under CI fixtures; assert bit-exact `SrxDisplayList` ops, layout rects, contrast audits, and FNV-1a frame digests.
2. **Default flip with rollback flag:** Switch default to `.sn` while keeping a one-restart fallback (`SRX_CORE_BACKEND=rust|shulni|dual` and `SRX_GUI_BACKEND=gpui|srx-sbc|prangri`) with identical `ui-state.v1.json` persistence during soak.
3. **Retire duplicate Rust logic:** Delete the superseded Rust core implementation so every module has exactly **one authoritative source** (`P-06`). Keep thin host adapters and `pn-site` proof wiring intact.
