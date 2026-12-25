# ADR-0010: Trika TDD Adoption, OverlayDispatcher Hit-Tests, and Shulni Lock

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Proposed
* **Standard:** ASD-STE100 Issue 9
* **Date:** `2026-12-26`
* **Scope:** `pn-shell` `OverlayDispatcher` hit-tests against `pn-render::SoftwareCompositor` and `pn-diff`, `prangri/.srx/shulni.lock`, and `pn-xtask` isolation.
* **References:** [Sharbh ADR-0028](https://github.com/SharbhDev/sharbh/blob/main/adr/0028-testing.md) | [Sharbh ADR-0026](https://github.com/SharbhDev/sharbh/blob/main/adr/0026-tdd.md) | [ADR-0008](./0008-abi-parity-and-snapshot-replay.md) | [ADR-0009](./0009-morph.md)

## Context

`SharbhDev/sharbh` [ADR-0028](https://github.com/SharbhDev/sharbh/blob/main/adr/0028-testing.md) amends [ADR-0026](https://github.com/SharbhDev/sharbh/blob/main/adr/0026-tdd.md) across the Trika repositories.
[ADR-0026](https://github.com/SharbhDev/sharbh/blob/main/adr/0026-tdd.md) referenced `prangri/adr/0008-testing.md`, but `0008` and `0009` are already accepted as [ADR-0008](./0008-abi-parity-and-snapshot-replay.md) and [ADR-0009](./0009-morph.md).
This record adopts the Trika testing contract as `prangri/adr/0010-testing.md` without altering accepted ADRs.

## Decision

1. **Adopt `sharbh/adr/0028-testing.md` under `prangri/adr/0010-testing.md`:**
   * Preserve [ADR-0008](./0008-abi-parity-and-snapshot-replay.md) and [ADR-0009](./0009-morph.md) intact.
   * Keep `crates/pn-xtask` strictly `std`-only with zero shared cross-repository Rust dependencies and sole `Apache-2.0` licensing.
   * Do not duplicate a headless-browser CDP client inside `pn-xtask`.

2. **`OverlayDispatcher` hit-test and occlusion suite:**
   * Add `crates/pn-shell/tests/hittest_and_overlay.rs` in Phase 1.
   * Verify modal scrim click absorption, Band 2 focus ownership, and occlusion ordering against `pn-render::SoftwareCompositor` and `pn-diff`.

3. **Canonical Shulni pin file (`.srx/shulni.lock`):**
   * Store the pinned `SharbhDev/shulni` commit in `.srx/shulni.lock` as one line: `sha=<40-hex-commit>`.
   * Phase 0A initializes `.srx/shulni.lock` with the current CI pin (`f862131b1d23de52f130b46531195398a8a47bf7`) for zero CI disruption.
   * Phase 1 updates `.github/workflows/ci.yml` to read `.srx/shulni.lock` and remove duplicate cache keys.

4. **Protected ledgers unchanged:**
   * Keep `.srx/gates.yaml` (`20` core and `8` adoption gates) unchanged.

## Consequences

* **Positive:** Preserves accepted `ADR-0008` and `ADR-0009` numbering while establishing a single source of truth for the pinned Shulni SHA.
* **Trade-off:** Updating `.github/workflows/ci.yml` to consume `.srx/shulni.lock` waits for Phase 1.

## Cross-References

* [ADR Index](./README.md)
* [ADR-0008: ABI Parity and Snapshot Replay](./0008-abi-parity-and-snapshot-replay.md)
* [ADR-0009: Adaptive Fidelity and Morph Policy Integration](./0009-morph.md)
* [Renderer Spec](../specs/renderer.md)
* [Sharbh ADR-0028](https://github.com/SharbhDev/sharbh/blob/main/adr/0028-testing.md)
