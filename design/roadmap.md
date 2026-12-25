# Prangri Release Roadmap (`v0.0.1` to `v1.0.0`)

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Roadmap
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-22
* **References:** [Prangri Vision](./prangri.md) | [Architecture](./architecture.md) | [GTM Strategy](./gtm.md) | [Feature Backlog](../plan/README.md) | [ADR-0003](../adr/0003-shulni-exclusive.md) | [ADR-0004](../adr/0004-shulni-evolution.md)

This roadmap charts Prangri's non-blocking evolution from a ten-crate pure-Rust oracle (`v0.0.1`) to a Shulni-native multi-surface GUI toolkit (`v1.0.0`). Every `.sn` migration and Sharbh `gpui` graduation step requires passing explicit deterministic gates.

---

## 1. Milestone Flow

```mermaid
flowchart LR
    V00["v0.0.1: Canon + 10-Crate Oracle"] --> W0["v0.1.0: SBC Hardware G14"]
    W0 --> PR["SN-PREREQ-1..3 + Flat Slab ABI"]
    PR --> SP["v0.2.0: IME + 1x-DPI Spike"]
    SP --> W3["v0.2.x: .sn Core Migration"]
    W3 --> W4["v0.3.0: Web, TV, gpui Beat"]
    W4 --> GA["v0.4-1.0: Standalone GA"]
```

---

## 2. Upstream Shulni Compiler Prerequisites (`SharbhDev/shulni`)

Prangri keeps the ten pure-Rust crates as the authoritative oracle until upstream Shulni closes these three compiler gaps:

| Prerequisite | Required `srx-sn` Capability | Blocks |
| :--- | :--- | :--- |
| **`SN-PREREQ-1`** | Mutable arrays/slices, struct field writes, non-zero string byte emission, and multi-module imports (replacing `"0u"` / `uint64_t` stubs in `c11.rs` and `ir.rs`). | Migrating `pn-core`, `pn-layout`, `pn-widgets`, and `pn-sbc` non-POD logic into `.sn`. |
| **`SN-PREREQ-2`** | Handle-indexed flat-slab arena C11 ABI (`u32` IDs, caller-owned contiguous slabs, `_Static_assert` ABI headers, zero per-frame `malloc`). | Migrating `pn-seam` and connecting `pn-ffi` leaf at `120 Hz` budgets. |
| **`SN-PREREQ-3`** | Native `wasm32` `sn-host` emitter whose compressed browser bundle stays at or below `2.0 MiB` gzip without `wgpu` or `naga`. | Compiling `.sn` core modules directly into `pn-web`. |

---

## 3. Release & Wave Partition

| Version / Wave | Scope & Deliverables | Hard Exit Gate | Status |
| :--- | :--- | :--- | :--- |
| **`v0.0.1` (Wave 0–2 Scaffold)** | 10 pure-Rust `pn-*` crates, `20` automated gates, `pn-diff` swatch/heatmap engine, `wave2/sbc/sbc.sn` POD core, `pn-site` governance verifier, 16 toolkit dossiers, principles, brand canon, GTM. | `cargo test --workspace`, `20/20` gates, `pn-site check`, `G16` UBSan ABI parity. | **Complete** |
| **`v0.1.0` (SBC Wedge)** | Physical `512 MiB` ARM SBC (Pi Zero 2 W) deployment of `srx-sbc` KMS/DRM (`C8` + `GAMMA_LUT` or `RGB565`). First external `Apache-2.0` Misery-Floor release. | `G14`: `<= 32 MiB` idle `VmRSS` (`Measured`), `< 0.5%` dormant CPU, `<= 300 LOC` probe, `1,000` tear-free frames (`G13`). | Planned (`e-pn02`) |
| **`v0.2.0-alpha` (IME + DPI Spike)** | `< 200 LOC` OS spike testing CJK IME (`zwp_text_input_v3`, `NSTextInputClient`, Windows IMM/TSF), `1x`-DPI glyph legibility, and `AccessKit` text sync; `pn-ffi` leaf crate scaffold. | `VER-SURF-36` passes on macOS, Linux, Windows; else stop desktop `gpui` replacement and re-evaluate `winit` fork. | Planned (`e-pn04`) |
| **`v0.2.0` (Wave 3 `.sn` Core)** | Migrate pure logic modules from Rust into `.sn` behind `pn-ffi` flat-slab ABI (`pn-seam` -> `pn-layout` -> `pn-core` -> `pn-widgets`). Delete each duplicate Rust core immediately after parity soak. | Bit-exact dual-run parity across all `20+` gates, zero `W1`–`W4` regression, one-restart rollback verified. | Planned (`e-pn05`) |
| **`v0.3.0` (Web, TV, Sharbh Graduation)** | Single-bundle `srx-web` (`<= 2.0 MiB` gzip, `Measured`), `72 h` TV kiosk soak (`VER-SURF-49`/`50`), and head-to-head `W1`–`W5` benchmarks against patched `gpui 0.3.x`. | Beats or ties `gpui` on `W1`–`W4`, passes `W5` failover (`<= 1.5 s`, `Measured`), opens Sharbh `P-12` amendment ADR. | Planned (`e-pn06`) |
| **`v0.4.0`–`v1.0.0` (Standalone GA)** | Self-hosted Shulni (`G8`) + standalone `pn-*` / `.sn` package release, external contributor docs, public benchmark suite, and frozen `SRX_ABI_VERSION` / `PN_ABI_VERSION` 1.0 contract. | Zero open Blocker issues, cross-OS release attestations, frozen ABI golden tests. | Planned (`e-pn07`) |

---

## 4. Crate-by-Crate Retirement & Rollback Matrix

Once a `.sn` module passes dual-run equivalence against its Rust oracle across all 20+ gates, Prangri executes a strict three-step cutover:

1. **Shadow parity (`1` release cycle):** Run both Rust oracle and `.sn` module under CI fixtures; assert bit-exact `SrxDisplayList` ops, layout rects, contrast audits, and FNV-1a frame digests.
2. **Default flip with rollback flag:** Switch default to `.sn` while keeping a one-restart fallback (`SRX_CORE_BACKEND=rust|shulni|dual` or Cargo feature flag) during soak.
3. **Retire duplicate Rust logic:** Delete the superseded Rust core implementation so every module has exactly **one authoritative source** (`P-06`). Keep thin host adapters and `pn-site` proof wiring intact.
