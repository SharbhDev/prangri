# P-06: Prerequisite-Gated Shulni Core Evolution

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9
* **Precedence:** Rank 3 — Runtime Architecture
* **Scope:** `SN-PREREQ-1..3`, handle-indexed flat-slab C11 ABI, one authoritative implementation per module, and rollback safety.
* **References:** [Principles Index](./README.md) | [ADR-0003](../adr/0003-shulni-exclusive.md) | [ADR-0004](../adr/0004-shulni-evolution.md) | [Roadmap](../design/roadmap.md) | [Shulni Spec](https://github.com/SharbhDev/shulni/blob/main/specs/sn.md)

## 1. Normative Rule

Prangri evolves its pure logic (scene IR, layout, reactive signals, widgets, Safety Capsules, software/SBC blitter) into **Shulni (`.sn`)** progressively behind versioned C11 ABI seams. Thin OS, GPU, IME, `AccessKit`, and Web DOM/WebGPU leaves stay in Rust or C.

* **Prerequisite-gated migration:** Never start migrating a non-POD module into `.sn` before upstream Shulni passes the required compiler prerequisite (`SN-PREREQ-1`: mutable slices, field writes, string bytes, module imports; `SN-PREREQ-2`: handle-indexed flat-slab arena ABI; `SN-PREREQ-3`: native `wasm32` emitter under `2.0 MiB` gzip).
* **Single authoritative implementation:** Keep the ten Rust `pn-*` crates as the live oracle today. Once a `.sn` module passes bit-exact dual-run parity across all 20+ gates, delete the duplicate Rust logic immediately.
* **Rollback safety:** Maintain a one-restart fallback switch (`SRX_CORE_BACKEND=rust|shulni|dual` or Cargo backend feature) during the soak cycle after each module cutover.
* **Pinned compiler CI:** Pin `SharbhDev/shulni` to an exact commit SHA in `.github/workflows/ci.yml` so upstream compiler drift cannot break Prangri asynchronously.

## 2. Mechanism and Crate Bindings

* **Current `.sn` artifacts:** `probes/sbc/main.sn` (Wave 0 probe), `wave2/sbc/sbc.sn` (`SRX_ABI_VERSION = 1u` tracked header `wave2/sbc/abi/sbc.h`), and `wave2/runtime/runtime.sn` (`wave2/runtime/abi/runtime.h`).
* **Oracle crates slated for selective `.sn` migration:** `pn-seam`, `pn-layout`, `pn-core`, `pn-widgets`, and `pn-sbc` pure logic cores (all kept behind `pn-ffi` leaf once migrated).

## 3. Enforcement Gates

| Gate | Status | Check |
| :--- | :--- | :--- |
| `G16` byte-exact `sbc.h` ABI parity | Live | `sbc-parity` CI job (SHA-pinned `shulni` + UBSan) |
| Dual-run equivalence harness per migrated crate | Planned (`Wave 3`) | `plan/tasks/t-pn05-sn-core-migration.md` |
| Native `wasm32` `sn-host` `<= 2.0 MiB` gzip | Planned (`Wave 3–4`) | `SN-PREREQ-3` |

## 4. Refused Anti-Patterns

* Maintaining permanent parallel Rust and Shulni implementations of the same widget or layout engine.
* Copying per-frame pointer-rich scene graphs across a C11 FFI boundary at `120 Hz`.
* Linking C11-compiled `.sn` into `pn-web` `wasm32` before native `sn-host` proves bundle-size compliance.

## 5. Trade-Offs and Conflict Precedence

* **Accepted cost:** Versioned flat-slab ABI design and cross-language stack traces add upfront engineering work relative to pure Rust.
* **Conflict precedence:** Under `M-01`, `P-06` holds Rank 3. `P-01` (Apache-2.0/SPDX), `P-02` (`pn-ffi` isolation), and `P-04` (parity proof) gate every `.sn` migration step.

## 6. Cross-References

* [design/architecture.md](../design/architecture.md) · [design/roadmap.md](../design/roadmap.md) · [specs/sbc.md](../specs/sbc.md)

## 7. Evidence and Limits

| Role | Citation | Tier | Key Finding or Limit |
| :--- | :--- | :--- | :--- |
| Supporting | [Tofte & Talpin (1997)](https://doi.org/10.1006/inco.1996.2613) | `T1` | Region-based arenas support deterministic deallocation matching flat-slab ABI goals. |
| Supporting | [Cassano et al. (2023)](https://doi.org/10.1109/TSE.2023.3267446) | `T1` | Explicit, constrained language grammars improve automated multi-language translation fidelity. |
| Limit | [DEFERRED.md](../DEFERRED.md) | `T5` | Non-POD `.sn` widget migration stays blocked until upstream `SN-PREREQ-1..3` pass. |
