# ADR-0004: Layered Shulni Core Evolution and FFI Leaf Isolation

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-22
* **Scope:** Dual-track Rust-to-Shulni (`.sn`) migration, flat-slab C11 ABI, `pn-ffi` leaf isolation, and non-blocking Sharbh graduation

## Context

Prangri (`pn`) ships ten pure-Rust crates under workspace `unsafe_code = "forbid"` (`pn-core`, `pn-diff`, `pn-layout`, `pn-platform`, `pn-render`, `pn-sbc`, `pn-seam`, `pn-shell`, `pn-web`, `pn-widgets`). They run 20 automated verification gates and generate live proof PNGs on `prangri.dev`.

The long-term goal is to author Prangri's pure toolkit logic in **Shulni (`.sn`)** and graduate Prangri behind `StranglerSeam` to power Sharbh. However, three constraints block an immediate rewrite:

1. **Compiler readiness:** Stage 1 `srx-sn` (`Tantrh/shulni`) lowers flat POD scalar math (`wave2/sbc/sbc.sn`) today. It does not yet lower mutable arrays, field updates, string byte slices, or multi-module imports.
2. **FFI safety boundary:** Calling `.sn`-emitted ISO C11 objects from Rust requires `extern "C"` (`unsafe`), which fails workspace-wide `unsafe_code = "forbid"`.
3. **Track A continuity:** Sharbh Track A (`v0.1.0`–`v0.4.0`) ships on patched `gpui 0.3.x`. Halting Track A to rewrite a GUI engine risks two to four person-years of OS integration work.

> **Amendment (2026-12-30):** Constraint 1 records the compiler state on 2026-12-22. It is historical. `srx-sn` now lowers mutable arrays, struct field writes, string byte emission, and multi-module imports. `SN-PREREQ-1`, `SN-PREREQ-2`, and `SN-PREREQ-3` are closed for `SBC_SLAB` v1 ([ABI Spec](../specs/abi.md), [Roadmap](../design/roadmap.md), `plan/epics/e-pn03-shulni-prereqs.md`). The ten Wave 3 `.sn` packages under `wave3/` use these features. Desktop `.sn` scale-up waits for the `DESKTOP_ARENA` v2 ABI ([ADR-0013](./0013-desktop-host-and-staged-shulni.md)). The Decision section stays in force.

## Decision

1. **Layered `.sn` core with thin host leaves:** Migrate pure logic (scene IR, layout, reactive signals, widgets, Safety Capsules, software/SBC blitter) into Shulni (`.sn`). Keep OS windowing, CJK IME, `AccessKit`, Metal/Vulkan/DX12 drivers, and Web DOM/WebGPU bridges in thin Rust or C host leaves.
2. **Ten-crate Rust oracle until prerequisites pass:** Keep the ten existing Rust `pn-*` crates as the live executable oracle. Block Waves 3–4 `.sn` core migration on three upstream Shulni prerequisites:
   * `SN-PREREQ-1`: Mutable arrays/slices, struct field writes, string byte emission, and multi-module imports in `srx-sn`.
   * `SN-PREREQ-2`: Handle-indexed flat-slab arena C11 ABI (zero per-frame pointer chasing or heap aliasing across the seam).
   * `SN-PREREQ-3`: Native `wasm32` `sn-host` emitter whose compressed browser bundle stays at or below `2.0 MiB` gzip.
3. **Isolated `#![deny(unsafe_code)]` FFI leaf:** When `.sn` migration crosses beyond SBC parity, place all `extern "C"` bindings and OS platform shims inside one dedicated leaf crate (`pn-ffi`). Keep all pure logic crates under `#![forbid(unsafe_code)]`.
4. **One authoritative implementation per module:** After a `.sn` module passes bit-exact dual-run parity across all 20+ gates and a rollback soak, delete the duplicate Rust logic immediately. Keep one-restart rollback (`SRX_CORE_BACKEND=rust|shulni|dual` / feature switch) during the transition cycle.
5. **Planned benchmark-gated Sharbh graduation:** Position Prangri to replace `gpui 0.3.x` inside Sharbh behind `StranglerSeam` without blocking Track A. Graduation requires passing a `< 200 LOC` CJK IME and `1x`-DPI legibility spike, beating `gpui` on `W1`–`W5` and `AccessKit`, and a subsequent ADR amendment to Sharbh `P-12`.

## Consequences

* The 20-gate Rust suite and `pn-site` proof pipeline stay green throughout Shulni compiler development.
* No module stays permanently duplicated across Rust and Shulni.
* Every future `unsafe` boundary is confined to one auditable leaf crate (`pn-ffi`).
* Sharbh Track A releases remain unblocked.

## Cross-References

* [ADR Index](./README.md)
* [ADR-0001](./0001-toolkit.md)
* [ADR-0002](./0002-sbc-architecture.md)
* [ADR-0003](./0003-shulni-exclusive.md)
* [Prangri Architecture](../design/architecture.md)
* [Prangri Roadmap](../design/roadmap.md)
* [Principle P-06: Shulni Evolution](../principles/shulni.md)
* [Sharbh P-12: Toolkit](https://github.com/Tantrh/sharbh/blob/main/principles/toolkit.md)
