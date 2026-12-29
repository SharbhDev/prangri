# Prangri Release Roadmap (`v0.0.1` to `v1.0.0`)

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Roadmap
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-26
* **References:** [Prangri Vision](./prangri.md) | [Architecture](./architecture.md) | [Rust Host & Shulni Exit](./rust-host-shulni-exit.md) | [Component Architecture](./component-architecture.md) | [GTM Strategy](./gtm.md) | [Feature Backlog](../plan/README.md) | [ADR-0003](../adr/0003-shulni-exclusive.md) | [ADR-0004](../adr/0004-shulni-evolution.md)

This roadmap charts Prangri evolution from a ten-crate pure-Rust oracle (`v0.0.1`) to a Shulni-native multi-surface GUI toolkit (`v1.0.0`). Every `.sn` migration and Sharbh `gpui` graduation step requires passing explicit deterministic gates. [ADR-0016](../adr/0016-desktop-preview.md) names `v0.1.0-alpha.N` as the first public unstable desktop preview. Keep `VERSION` at `0.0.1` until that preview crate and window exist. Later beat-gates still block GA and `1.0` freeze.

---

## 1. Milestone Flow

```mermaid
flowchart LR
    V00["v0.0.1: Oracle + 33 Dossiers"] --> W0["v0.1.0-a: Desktop preview"]
    W0 --> DH["v0.2.0: SBC G14 and desktop"]
    DH --> W3["v0.2.x: Stage 1 .sn Core v2"]
    W3 --> W4["v0.3.0: Web, TV, gpui Beat"]
    W4 --> GA["v0.4-1.0: Standalone GA"]
    GA -.-> S2["Future RFC: SN-INTEROP-1..4"]
```

---

## 2. Shulni Compiler Prerequisites (`Tantrh/shulni`)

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
| **`v0.0.1` (Wave 0–3 Scaffold)** | `10` zero-dep `pn-*` crates, `22` live gates, `pn-diff`, `10` Wave 2 + `10` Wave 3 `.sn` packages, `pn-ffi` (`os_leaf` + rollback), `pn-site`, `33` dossiers, `12` `third_party/` reference submodules. | `cargo test --workspace`, `22/22` gates, `pn-site check`, `G16` UBSan ABI parity. | **Complete** |
| **`v0.1.0-alpha.N` (Desktop Preview)** | Public unstable Rust desktop toolkit. Author installs `pn-kit` with feature `window`, runs one hello-world, and sees a live window on macOS, Linux, and Windows. Packaged `pn-gui` is the labeled follow-up. Closed `0.x` API. Local first-hour receipt. | Live window, visible widget, pointer click, ASCII keys, and `pn.first-hour.v1` receipt. CJK IME and full AccessKit stay later. | Source-build complete (`e-pn14`). Public tag pending. |
| **`v0.2.0` (SBC Hardware and desktop host)** | Physical `512 MiB` ARM SBC (Pi Zero 2 W) `G14`/`G13` plus the existing `desktop-host` spike path. Track A Sharbh stays native `gpui 0.3.x`. | `G14` per the [ADR-0002](../adr/0002-sbc-architecture.md) table (`Target` until `Measured`): `<= 32 MiB` idle `VmRSS`, `<= 0.5%` dormant CPU, `<= 5.0%` CPU at `30 Hz` flood. Hard Fail (stop-loss): `> 32 MiB` or `> 5.0%` CPU. `G13`: `1,000` tear-free frames. Desktop `VER-SURF-36` stays on this later tag. | Planned (`e-pn02`, `e-pn11`) |
| **`v0.2.0` (Stage 1 `.sn` Core v2)** | Migrate desktop pure core into `.sn` using `DESKTOP_ARENA` (`SRX_ABI_VERSION = 2u`) behind `DesktopHost` while keeping Rust/C leaves replaceable. Delete each duplicate Rust core immediately after parity soak. | Bit-exact dual-run parity (`N >= 10,000` frames, `0` digest mismatches), zero `W1`–`W4` regression, one-restart rollback verified. | Planned (`e-pn05`) |
| **`v0.3.0` (Web, TV, Sharbh Graduation)** | Separate Desktop Graduation (`W1`–`W4`, `VER-SURF-06`, `VER-SURF-30`, `VER-SURF-36` across `3` OSes, `N >= 5` runs) from Web `W5` (`<= 2.0 MiB` gzip, `<= 1.5 s` failover, `Target`) and `72 h` TV soak (`VER-SURF-49`/`50`). | Beats or ties `gpui 0.3.x` on desktop gates; passes `W5` independently; opens Sharbh `P-12` amendment ADR. | Planned (`e-pn06`) |
| **`v0.4.0`–`v1.0.0` (Standalone GA)** | Self-hosted Shulni (`G8`), remaining unpublished crates, external docs, and frozen `SRX_ABI_VERSION` / `PN_ABI_VERSION` `1.0` contract. The `0.x` `pn-kit` facade stays the author import path. | Zero open Blocker issues, cross-OS release attestations, frozen ABI golden tests. | Planned (`e-pn07`) |
| **Post-`v1.0` (Stage 2 RFC)** | Optional replacement of individual `pn_host_spi` Rust leaves with native `.sn` bindings (`SRX_LEAF_<NAME>=rust|sn`). `ADR-0004` stays normative until measured wins justify an amendment. | `SN-INTEROP-1..4` closed plus per-leaf measured win over Rust leaf oracle. | Gated Future RFC |

---

## 4. Crate-by-Crate Retirement & Rollback Matrix

Once a `.sn` module passes dual-run equivalence against its Rust oracle across all `22+` gates, Prangri executes a strict three-step cutover:

1. **Shadow parity (`1` release cycle):** Run both Rust oracle and `.sn` module under CI fixtures; assert bit-exact `SrxDisplayList` ops, layout rects, contrast audits, and FNV-1a frame digests.
2. **Default flip with rollback flag:** Switch default to `.sn` while keeping a one-restart fallback (`SRX_CORE_BACKEND=rust|shulni|dual` and `SRX_GUI_BACKEND=gpui|srx-sbc|prangri`) with identical `ui-state.v1.json` persistence during soak.
3. **Retire duplicate Rust logic:** Delete the superseded Rust core implementation so every module has exactly **one authoritative source** (`P-06`). Keep thin host adapters and `pn-site` proof wiring intact.
