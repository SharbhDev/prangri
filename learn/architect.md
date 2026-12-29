# Prangri Systems Architect Guide

* **Author:** Sarvex Jatasra
* **Version:** `0.0.1`
* **Status:** Active Canon
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-26
* **References:** [Learn Index](./README.md) | [CONTRIBUTING.md](../CONTRIBUTING.md) | [Architecture](../design/architecture.md) | [ADR Index](../adr/README.md) | [Principles](../principles/README.md)

This guide summarizes the permanent architectural boundaries governing Prangri's evolution from Rust oracles to **Shulni (`.sn`)**.

## 1. Principle Precedence

* **Rank 1 — Hard Boundary:** `P-01` (Clean-room `Apache-2.0`), `P-02` (Hostile-boundary confinement), `P-03` (Unoccludable Safety Capsules).
* **Rank 2 — Epistemic Integrity:** `P-04` (Deterministic proofs and honest metrics), `P-05` (`StranglerSeam` portability).
* **Rank 3 — Runtime Architecture:** `P-06` (Prerequisite-gated Shulni core), `P-07` (`0 Hz` Misery Floor), `P-08` (Any-screen proportionality).
* **Rank 4 — Human Experience:** `P-09` (`CVD`/`WCAG`/IME accessibility), `P-10` (ASD-STE100 prose).

## 2. Layered Evolution and `pn-ffi` Leaf

* Migrate pure toolkit logic (display lists, layout, signals, widgets, SBC blitter, Web policy) progressively into `.sn` behind `SRX_ABI_VERSION = 1u`.
* Keep OS windowing, CJK IME, `AccessKit`, GPU drivers, and DOM/WebGPU leaves inside one isolated `#![deny(unsafe_code)]` crate (`pn-ffi`).
* Maintain **one authoritative implementation per module**: delete duplicate Rust oracle code after parity and rollback soak pass.

## 3. Track A Non-Blocking Graduation

Sharbh Track A stays on `gpui 0.3.x` until Prangri clears live Metal/Vulkan/DX12 `W1`–`W4` benchmarks, the `< 200 LOC` native CJK IME / `1x`-DPI / `AccessKit` spike, and real browser `W5` bundle checks ([DEFERRED.md](../DEFERRED.md)).

## 4. Architecture Decision Records

Read every ADR before you change a crate boundary. The [ADR Index](../adr/README.md) is the source of truth for status.

| ADR | Decision | Status |
| :--- | :--- | :--- |
| [ADR-0001](../adr/0001-toolkit.md) | GPU GUI toolkit evolution and `StranglerSeam` | Accepted |
| [ADR-0002](../adr/0002-sbc-architecture.md) | `srx-sbc` core and `StranglerSeam` isolation | Accepted |
| [ADR-0003](../adr/0003-shulni-exclusive.md) | Shulni-exclusive runtime target | Accepted |
| [ADR-0004](../adr/0004-shulni-evolution.md) | Layered Shulni core evolution and `pn-ffi` leaf | Accepted |
| [ADR-0005](../adr/0005-namespace-and-governance.md) | Namespace boundary and site governance | Accepted |
| [ADR-0006](../adr/0006-os-leaf-ime-dpi-a11y.md) | OS leaf CJK IME, `1x`-DPI, and `AccessKit` contract | Accepted |
| [ADR-0007](../adr/0007-airgap-proximity.md) | Zero-RF air-gap UI and zero-BLE boundary | Accepted |
| [ADR-0008](../adr/0008-abi-parity-and-snapshot-replay.md) | `SBC_SLAB` Wave 3 parity, overlay ABI, and replay | Accepted |
| [ADR-0009](../adr/0009-morph.md) | Adaptive fidelity and morph policy | Accepted |
| [ADR-0010](../adr/0010-component-architecture.md) | Three-layer components and one visual authority | Accepted |
| [ADR-0011](../adr/0011-adaptive-fidelity-unification.md) | Fidelity unification, `SealedSafety`, and Wave 3 parity | Accepted |
| [ADR-0012](../adr/0012-testing.md) | Trika TDD, `OverlayDispatcher` hit tests, and Shulni lock | Proposed |
| [ADR-0013](../adr/0013-desktop-host-and-staged-shulni.md) | Opt-in `desktop-host` leaf and staged Shulni | Proposed |
| [ADR-0014](../adr/0014-design-system-and-display-op-v2.md) | Default design system and `DisplayOp` v2 | Accepted |
| [ADR-0015](../adr/0015-pn-kit-and-host-abi.md) | `pn-kit` facade, host ABI, `GlyphAtlas`, and `ThemePackV1` | Accepted |
| [ADR-0016](../adr/0016-desktop-preview.md) | Public unstable desktop preview as the first public tag | Accepted |
