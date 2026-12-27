# Shulni Flat-Slab ABI Research Brief

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Brief
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-23
* **References:** [Catalog](./catalog.yaml) | [ABI Spec](../specs/abi.md) | [ADR-0004](../adr/0004-shulni-evolution.md) | [P-06 Shulni](../principles/shulni.md)

This brief maps memory-management and polyglot-compilation research to Prangri's Wave 2 **Shulni (`.sn`)** C11 ABI modules (`sbc`, `runtime`, `layout`, `seam`, `render`, `web`, `platform`).

## Key Findings

* **Region-based allocation:** [Tofte & Talpin (1997)](https://doi.org/10.1006/inco.1996.2613) (`T1`) prove deterministic bulk deallocation without tracing garbage collection, directly guiding `FrameArena`, `PaneEpochArena`, and the 16-byte `srx_slice_t` flat-slab descriptor.
* **Explicit constrained grammars:** [Cassano et al. (2023)](https://doi.org/10.1109/TSE.2023.3267446) (`T1`) show small, strictly typed syntax boosts multi-language translation accuracy, supporting clean C11 code emission with `_Static_assert` verification.
* **Information hiding at ABI seams:** [Parnas (1972)](https://doi.org/10.1145/361598.361623) (`T1`) justifies versioning `SRX_ABI_VERSION = 1u` behind tracked headers with zero `cbindgen` (`MPL-2.0`) linkage.

## Operational Limits

Non-POD widget trees and dynamic slices remain gated on upstream `SN-PREREQ-1`..`SN-PREREQ-3` inside `Tantrh/shulni` ([DEFERRED.md](../DEFERRED.md)).
