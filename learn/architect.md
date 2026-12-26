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
