# Prangri Feature Specifications

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Specification
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-22
* **References:** [Core Principles](../principles/README.md) | [Prangri Vision](../design/prangri.md) | [Roadmap](../design/roadmap.md) | [Specs Index](../specs/README.md) | [Feature Backlog](../plan/README.md)

This directory tracks every capability of **Prangri (`pn`)** across all six screens (Desktop, Web, Mobile, Tablet, TV, and `512 MiB` SBC), sensible defaults, the pre-`v0.1.0` feature freeze, and refused anti-features.

---

## 1. Feature Catalog

| Document | Scope |
| :--- | :--- |
| [matrix.md](./matrix.md) | Six-surface capability matrix mapped to `pn-*` crates, `.sn` waves, and gate IDs. |
| [defaults.md](./defaults.md) | Zero-config sensible defaults, fail-closed precedence, and environment respect rules. |
| [freeze.md](./freeze.md) | Feature freeze ledger (`PN-F-001`–`PN-F-033`) and refused anti-features (`PN-AF-001`–`PN-AF-010`). |
| [ledger.yaml](./ledger.yaml) | Machine-readable YAML mirror of the feature freeze and anti-feature ledger. |

---

## 2. Feature Architecture Map

```mermaid
flowchart TD
    S["6 Screens (Desktop, Web, Mob, Tab, TV, SBC)"] --> SM["StranglerSeam (pn-seam)"]
    SM --> LY["Layout and Signals (pn-layout)"]
    SM --> IR["Display List and Overlays (pn-core)"]
    IR --> WD["ADE Widgets and Capsules (pn-widgets)"]
    IR --> PL["Quarantine and Recovery (pn-platform)"]
    IR --> RN["3-Band Compositor (pn-render)"]
    IR --> SB["KMS/DRM Blitter (pn-sbc)"]
    IR --> WB["Zero-wgpu Web (pn-web)"]
    RN --> DF["Pixel Diff and Swatches (pn-diff)"]
```
