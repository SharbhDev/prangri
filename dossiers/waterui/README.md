# WaterUI — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** A — Language / DSL + GUI Co-Evolution
* **Canonical Verdict:** `Supersede`
* **License:** `Apache-2.0 OR MIT`
* **Upstream:** https://github.com/water-rs/waterui

## Overview and Evolutionary Lineage

**WaterUI** is an emerging declarative, state-driven GUI framework written in Rust under `Apache-2.0 OR MIT`. It explores lightweight reactive view bindings inspired by SwiftUI across multiple backends without heavy webview runtimes.

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | None | Graphical UI framework only. |
| TUI | None | Not supported. |
| Desktop GUI | Early | Focuses on lightweight native declarative views. |
| IDE | None | Lacks code editor, diff, PTY, and safety capsule primitives. |
| Web | Early / Planned | Multi-backend concept; lacks proven `<= 2.0 MiB` failover gates. |
| Mobile / Tablet | Early / Planned | Targets native platform backends over time. |
| TV | None | Lacks `10-foot` overscan and SCC focus engine. |
| SBC / MCU | None | No `<= 32 MiB` KMS/DRM or `C8`/`RGB565` target (`Target`). |

## How Prangri Surpasses or Uses This

### 1. What Makes WaterUI Effective Today
WaterUI aims for minimal, readable state-driven view definitions in Rust under clean dual `Apache-2.0 OR MIT` licensing. It demonstrates how compact view bindings lower UI boilerplate compared to verbose retained-widget builders.

### 2. How Prangri Outperforms or Uses It
Prangri monitors WaterUI's compact state-binding ergonomics as an inspiration for future declarative Shulni (`.sn`) UI syntax. Today, Prangri delivers ten zero-dependency pure-Rust oracle crates, `20` Shulni modules/packages (`wave2/` + `wave3/`), `22` live verification gates, sealed `44`-state `CVD` Safety Capsules, and explicit six-surface budgets (`<= 32 MiB` SBC, `<= 2.0 MiB` Web, `Target`).

### 3. Structural Weaknesses Prangri Refuses to Inherit
Early ecosystem immaturity, absent formal verification or pixel-diff regression gates, no hostile OS input quarantine (`INV-GUI-02`), and no flat-slab C11 ABI path for deterministic Shulni execution.

## SWOT Analysis

* **Strengths:** Clean `Apache-2.0 OR MIT` dual license, concise SwiftUI-like reactive view API, native-first posture.
* **Weaknesses:** Early maturity, small contributor base, unverified performance and accessibility budgets, no SBC or TV surfaces.
* **Opportunities:** Supplies clean-room ergonomic ideas for declarative Shulni (`.sn`) view composition above `pn-seam`.
* **Threats:** Rapid community experimentation could attract developers seeking simple declarative Rust prototypes.

## STRIDE Threat Model

* **Supply chain:** Early-stage APIs and transitive backend dependencies require strict `cargo deny` audits before any production use.
* **Spoofing / Tampering:** Lacks built-in clipboard quarantine, Lane B sanitization, `K-INV-12` redaction, and sealed Band 2 `SafetyModal` guarantees.

## Competitive Positioning and TCO

Zero license fee under `Apache-2.0 OR MIT`. High long-term engineering TCO for ADE or embedded products due to missing verification gates and multi-surface coverage.

## Jobs-to-be-Done, Personas, and Switching Costs

Targets early-adopter Rust developers experimenting with concise reactive UI APIs. Prangri protects app logic behind `StranglerSeam`, keeping future syntax migrations contained.

## Failure-Mode and Effects Analysis (FMEA)

* **API churn risk:** Early-stage frameworks frequently break view APIs. Prangri isolates app state behind versioned `StranglerSeam` and `SRX_ABI_VERSION` golden locks.
* **Unmeasured budgets:** Missing idle and bundle tests hide regressions. Prangri enforces automated gates and tags every number `Target` or `Measured`.

## Go-to-Market (GTM) Strategy

* **Rival wedge:** WaterUI appeals to Rust developers wanting clean SwiftUI-style authoring.
* **Prangri counter-wedge:** Lead with verified six-surface architecture, zero-dependency core crates, `Apache-2.0` licensing, and automated security/contrast gates.
* **Adoption hook:** Publish auditable `srx-sbc` and `srx-gui` gate proofs alongside deterministic `pn-diff` captures.
