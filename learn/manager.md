# Prangri Engineering Manager Guide

* **Author:** Sarvex Jatasra
* **Version:** `0.0.1`
* **Status:** Active Canon
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-26
* **References:** [Learn Index](./README.md) | [CONTRIBUTING.md](../CONTRIBUTING.md) | [Roadmap](../design/roadmap.md) | [GTM Strategy](../design/gtm.md) | [DEFERRED.md](../DEFERRED.md)

This guide tracks delivery governance, risk registers, licensing discipline, and phased go-to-market execution for **Prangri (`pn`)**.

## 1. Governance Ledgers

* **Backlog:** Track epics and acyclic task dependencies inside [plan/README.md](../plan/README.md) (`cargo xtask plan check`).
* **Gates:** Audit `22` live and `8` roadmap gates in [.srx/gates.yaml](../.srx/gates.yaml) (`cargo xtask gates check`).
* **Deferred enforcement:** Treat [DEFERRED.md](../DEFERRED.md) as strictly shrink-only; remove entries only when automated or physical device evidence lands.
* **Changelog hygiene:** Record parallel changes inside `CHANGELOG.d/` fragments and validate with `cargo xtask changelog check`.

## 2. Honesty and License Rules

* Label every RAM, CPU, latency, or bundle figure as **`Target`** or **`Measured (<hardware>, <command>)`**.
* Enforce closed-allowlist permissive `Apache-2.0` licensing via `deny.toml` and `about.toml`. Zero embedded commercial royalties.
* Accept external pull requests with DCO 1.1 `Signed-off-by:` trailers (zero CLA). Maintainers SSH-sign commits on `main` and release tags.

## 3. Four-Phase GTM Sequence

1. **Proof:** Zero-JS `prangri.dev` live proofs and `22/22` automated verification gates.
2. **`512 MiB` SBC:** Free `Apache-2.0` embedded UI against commercial embedded royalty fees.
3. **Sharbh Graduation:** Replace `gpui 0.3.x` strictly after beating `W1`–`W5` live gates.
4. **Standalone Ecosystem:** External Rust and Shulni developer adoption at `v1.0.0`.
