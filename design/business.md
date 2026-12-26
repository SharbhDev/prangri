# Prangri Business Model and Commercial Boundary

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-23
* **Version:** `0.0.1`
* **Status:** Proposed (Pre-Revenue)
* **Standard:** ASD-STE100 Issue 9
* **References:** [Vision](./prangri.md) | [Architecture](./architecture.md) | [Roadmap](./roadmap.md) | [GTM Strategy](./gtm.md) | [SBC Design](./sbc.md) | [Governance](../GOVERNANCE.md) | [Trademarks](../TRADEMARKS.md) | [Sharbh Business Model](https://github.com/SharbhDev/sharbh/blob/main/design/business.md) | [Sharbh Enterprise Architecture](https://github.com/SharbhDev/sharbh/blob/main/design/enterprise.md) | [Venture Readiness](https://github.com/SharbhDev/sharbh/blob/main/design/venture.md) | [Diligence Guide](https://github.com/SharbhDev/sharbh/blob/main/design/diligence.md) | [ADR-0020](https://github.com/SharbhDev/sharbh/blob/main/adr/0020-commercial.md)

> [!NOTE]
> All revenue, pricing, margin, and deal-count figures in this document represent a **Target Model — Pre-Revenue Hypothesis**. Prangri claims zero revenue, zero customers, and zero paid SLAs during pre-`v0.1.0` work.

---

## Overview

**Prangri (`pn`, `SharbhDev/prangri`)** forms the Act-2 gated R&D wing (`10%` of Sharbh Labs R&D focus and budget under the `90/10` rule) of the Sharbh Trinity. On the target `$200M` ARR `Regime 2` revenue mix in [Sharbh Enterprise Architecture](https://github.com/SharbhDev/sharbh/blob/main/design/enterprise.md), Act-2 regulated add-ons (`Shulni` plus `Prangri`) carry `<= 8%` (`$10M–$15M` ARR). Track A **Sharbh** stays permanently in pure Rust with zero Cargo dependency edges into Prangri (`K-INV-15`). UI runtime code targets Shulni (`.sn`) exclusively per [ADR-0003](../adr/0003-shulni-exclusive.md).

Commercial embedded and kiosk offerings wait for a `Measured` pass on `G13`/`G14` (`512 MiB` Raspberry Pi Zero 2 W) and `M4`. Desktop `srx-gui` stays conditional on the `P-12` Hard Fail escalation ladder; Prangri sells zero pre-trigger desktop `srx-gui` LTS contracts.

This repository stays `100% Apache-2.0` (`DCO` sign-off on pull requests). Unlike mandatory dual-license embedded toolkits, Prangri charges **zero per-device embedded royalties**, **zero per-screen fees**, and **zero closed widget paywalls**.

Post-`G14` commercial offerings live exclusively inside private `SharbhDev/sharbh-enterprise`. Enterprises pay for signed KMS/DRM LTS bundles, compliance packs generated from Prangri's `20` automated verification gates, security SLAs, indemnity, and escrow.

---

## Open-Source and Commercial Boundary

```mermaid
flowchart LR
    subgraph Open["Public Apache-2.0 (SharbhDev/prangri)"]
        Crates["10 pn-* Crates + StranglerSeam + srx-sbc"]
        Gates["20-Gate Verifier (WCAG / CVD / CSP / SHM)"]
    end

    subgraph Commercial["Private Commercial (SharbhDev/sharbh-enterprise)"]
        Sign["HSM Signer + Reproducible Packager"]
        SbcLts["Signed KMS/DRM srx-sbc LTS + SBOM"]
        Comp["DSSE Accessibility & Safety Capsule Packs"]
        Sign --> SbcLts
        Sign --> Comp
    end

    subgraph Customer["Customer Embedded or Air-Gap HMI"]
        Fleet["Kiosks, SBC HMIs, Air-Gap Displays (Zero Royalties)"]
        Audit["Accessibility / Security Auditor Evidence"]
    end

    Crates -->|"One-way versioned import"| SbcLts
    Gates -->|"One-way versioned import"| Comp
    SbcLts --> Fleet
    Comp --> Audit
```

* **Zero entitlement code:** Do not add license checks, account gates, royalty counters, or telemetry inside `pn-*` crates, `srx-sbc`, or `.sn` UI runtimes. CI enforces this boundary automatically via `cargo xtask gates check` (`check_zero_entitlement_boundary`, mirroring [Sharbh ADR-0020](https://github.com/SharbhDev/sharbh/blob/main/adr/0020-commercial.md)).
* **First-party patent grant:** Restrict commercial MSA patent grants and IP indemnity strictly to Sharbh first-party code inside `SharbhDev/sharbh-enterprise`.
* **Upstream contribution rule:** Funded board, display, or accessibility work merges upstream under `Apache-2.0`.

---

## Act-2 Commercial Packaging (`Target Model`, Post-`G14`)

| Tier / SKU | Price (`Target Model`) | Gate | Deliverables |
| :--- | :--- | :--- | :--- |
| **Community (`Apache-2.0`)** | `$0` | Open now | Full `pn-*` crates, `srx-sbc`, `pn-web` (`<= 2.0 MiB` gzip), `20`-gate verifier, zero per-device royalties forever. |
| **Embedded & Kiosk `srx-sbc` LTS Add-On** | `+$20k–$50k/yr` on Sharbh Enterprise (or `$35k–$75k/yr` standalone, zero per-unit royalties) | `G14` `Measured` pass | HSM-signed reproducible KMS/DRM bundles, CycloneDX 1.6 SBOMs, `SLSA` provenance, `CVSS >= 7.0` security SLA (`1` branch pre-`v1.0.0`). |
| **Regulated HMI / Air-Gap Compliance Tier** | `$100k+/yr` floor | `G14` + `M4` | Signed `DSSE` compliance packs from all `20` gates (`44`-state `WCAG 2.1`/`CVD`, clipboard quarantine, SHM seqlock, Safety Capsule non-occlusion, Web CSP), escrow, indemnity. |
| **Funded Display / Board Qualification** | `$50k–$150k+` sponsorship | Pilot LOI | Target KMS/DRM panel tuning and `1,000`-frame test harness merged upstream under `Apache-2.0`. |

* **Global horizon alignment:** Canonical `H1–H5` SKU codes (`PN-SBC` gated on `G14`; `PN-HMI` gated on `G14 + M4` per [Sharbh ADR-0020](https://github.com/SharbhDev/sharbh/blob/main/adr/0020-commercial.md)), `Regime 2` gating, and custody rules live in [Sharbh Enterprise Architecture](https://github.com/SharbhDev/sharbh/blob/main/design/enterprise.md).
* **Embedded LTS, UI OTA, and `G2` fallback (`OQ-E1`):** Post-GA embedded bundles target `3–5+` year frozen `LTS` plus optional extended-support/escrow coverage. Future `H4` signed Layer-1 `A/B` userspace UI slot swaps use an OS-UI ABI compatibility matrix and post-boot health-ACK watchdog rollback (full OS OTA stays in `RAUC`/`Mender` `Interop`). Fallback policy if `Shulni` fails `G2` at `M4` (archive alongside `Shulni` per [ADR-0003](../adr/0003-shulni-exclusive.md) vs. amending for a pure-Rust SBC fallback) remains open as `OQ-E1`.
* **Seat/org enforcement:** Use annual purchase orders (`POs`) and private download credentials for Customers `#1–#25`. Zero per-device metering or DRM exists.
* **Paid moat vs. free toolkit:** All widgets, layouts, themes, `pn-web`, and `20` gates stay free under `Apache-2.0`. Buyers pay for reproducible signed LTS delivery, formal accessibility/security evidence packs, SLA turnaround, indemnity, and escrow.

---

## Strategic Analysis

### SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | `Apache-2.0` across all tiers with zero embedded royalties; `20` automated verification gates (`WCAG`/`CVD`, `0 Hz` idle, Safety Capsule, CSP); `<= 32 MiB` SBC target and `<= 2.0 MiB` Web gzip target; `unsafe_code = "forbid"` bootstrap oracle crates. |
| **Weaknesses** | Pre-`v0.1.0` status; Shulni-exclusive runtime (`ADR-0003`) depends on `Shulni` compiler milestones; desktop `srx-gui` intentionally unbuilt pending `P-12` triggers; solo-maintainer bandwidth shared behind Act-1 `Sharbh`. |
| **Opportunities** | Embedded Linux teams seeking relief from mandatory `Slint` commercial embedded licensing and `Qt` LGPL compliance; kiosk/medical/industrial buyers needing auditable `WCAG`/`CVD` and anti-spoofing Safety Capsule evidence. |
| **Threats** | Mature `Slint`, `Qt`, `LVGL 9`, and `GPUI` ecosystems; `G14` hardware risk on `512 MiB` boards; upstream `Shulni` `G2` stop-loss halting `.sn` execution; temptation to start premature desktop toolkit rewrites. |

### Competitive Positioning and TCO

| Toolkit | Core License | Embedded / Device Royalty | Idle Memory Class | Primary Gap Prangri Targets |
| :--- | :--- | :--- | :--- | :--- |
| **Prangri (`pn`)** (`Target`) | `Apache-2.0` | **None (`$0`)** | `<= 32 MiB` SBC; `<= 180 MiB` Desktop | Zero-royalty SBC + `22`-gate security/accessibility evidence + CSP Web. |
| **Slint** | GPLv3 / Royalty-free / Commercial | Mandatory commercial license on embedded systems | `< 300 KiB` MCU (`Measured` vendor) | Removes per-device embedded royalty and legal friction. |
| **Qt / QML** | GPL / LGPL / Commercial | LGPL burden or per-seat/royalty fees | Tens of MiB + C++/JS runtime | Avoids C++/JS bridge, LGPL audits, and high license spend. |
| **GPUI (`Zed`)** | `Apache-2.0` | None | `176–234 MiB` Desktop (`Measured`) | Adds SBC/MCU target, `<= 2.0 MiB` Web, and hostile-input capsules. |
| **Electron** | `MIT` | None | `741–2,397 MiB` (`Measured`) | Order-of-magnitude lower RAM and zero Chromium CVE sprawl. |
| **LVGL 9** | `MIT` | None | `64–512 KiB` MCU (`Measured` vendor) | Adds memory safety, ADE widgets, `CVD`/`WCAG`, and Web parity. |

### Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Friction Today | Switching Cost & Reducer |
| :--- | :--- | :--- | :--- |
| **Embedded HMI / Kiosk Engineer** | Ship a `1080p` status/control panel on a `512 MiB` ARM board with zero royalties. | `Slint` requires embedded contracts; `Qt` demands LGPL/seat budgets; `LVGL` is unsafe C. | **Medium:** Clean `Apache-2.0` `srx-sbc` stack plus `1,000`-frame KMS/DRM harness. |
| **Regulated Product Compliance Lead** | Produce reproducible proof of `WCAG 2.1`/`CVD` contrast and un-occluded prompts. | Manual screenshot audits rot after every UI update. | **Low:** Automated `DSSE`-signed packs from Prangri's `20` gates. |
| **Sharbh ADE Architect** | Preserve swap freedom across Desktop, Web, TV, and SBC. | Framework types leak into domain code and block exits. | **Low:** `StranglerSeam` isolates view hosts behind `ViewModel`/`UiIntent`. |

### Go-to-Market (GTM) Strategy

Full wedge phases and channels live in [GTM Strategy](./gtm.md). Commercial activation obeys strict proof gates:

1. **Before `G14`:** Zero paid Prangri SKUs, zero embedded SLAs, zero paid ads.
2. **At `G14` pass (`512 MiB` Pi Zero 2 W):** Publish reproducible power/RSS logs and offer `srx-sbc` LTS add-on to Sharbh Enterprise partners.
3. **Post-`v0.2.0`:** Expand Regulated HMI / Air-Gap Compliance Tier around `DSSE` `20`-gate evidence packs.
4. **Desktop `srx-gui`:** Offer commercial desktop LTS only if `P-12` triggers a genuine `gpui` Hard Fail migration.

### TRIZ Contradictions

| # | Contradiction | Pattern | Resolution | Trade-Off |
| :--- | :--- | :--- | :--- | :--- |
| 1 | Zero embedded royalties vs. revenue | Extraction | Keep `pn-*` and `srx-sbc` `Apache-2.0`; sell signed LTS, `20`-gate `DSSE` packs, indemnity, escrow. | Continuous release/compliance engineering. |
| 2 | Full 6-surface ambition vs. solo focus | Prior Action | Ship `srx-sbc` first; defer desktop `srx-gui` behind `P-12` Hard Fail gate. | Longer wait for unified desktop `.sn` UI. |
| 3 | Air-gap audits vs. zero telemetry | Inversion | Generate offline `DSSE` swatch/gate bundles inside customer CI with zero vendor phone-home. | Customer manages archive retention. |

---

## Risks and Mitigations

### STRIDE Threat Model

| Category | Commercial Threat | Control | Mitigation |
| :--- | :--- | :--- | :--- |
| **Spoofing** | Modified fork impersonates official `Prangri` or `srx-sbc`. | `TRADEMARKS.md` | Reserve `Prangri` mark; require distinct names on modified forks. |
| **Tampering** | Poisoned SBC release or forged gate report. | HSM + `DSSE` | Sign KMS/DRM bundles and `20`-gate compliance receipts with offline HSM keys. |
| **Repudiation** | Disputed `WCAG`/`CVD` or Safety Capsule pass claim. | Immutable `DSSE` | Bind `44`-state swatch digests and git commit OIDs in signed receipts. |
| **Information Disclosure** | Support bundle leaks customer kiosk screenshots or data. | Allowlist diagnostics | Emit numeric gate metrics, hashes, and enum codes only by default. |
| **Denial of Service** | Bespoke display requests stall maintainer roadmap. | Scope cap | Require funded upstream BSP sponsorship for custom panel targets. |
| **Elevation of Privilege** | Paid feature bug weakens Safety Capsule non-occlusion. | Zero-entitlement OSS | Zero license code in `Apache-2.0` crates; Safety Capsule always enforced. |

### Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection Gate | Recovery |
| :--- | :--- | :--- | :--- | :--- |
| **`G14` fails on `512 MiB` board** | High | Medium | Physical Pi Zero 2 W harness | Pause SBC commercial SKU; refine blitter or archive per `ADR-0009`. |
| **Premature desktop rewrite** | Critical | Low | `P-12` Hard Fail gate | Stay on patched `gpui 0.3.x` until a real Hard Fail occurs. |
| **`Shulni` `G2` stop-loss triggers** | High | Medium | `M4` quarterly review | Evaluate fallback runtime strategy before any customer SLA is signed. |
| **Unfunded per-board drift** | Medium | High | Support hours (`>4` hrs/week) | Restrict LTS list to explicitly funded reference boards. |

---

## Non-Goals

* Prangri does not charge per-device, per-display, or per-unit embedded royalties.
* Prangri does not dual-license `srx-sbc` or paywall widgets, themes, or `20`-gate checks.
* Prangri does not embed license checks, royalty counters, or telemetry inside any toolkit crate.
* Prangri does not sell pre-`G14` embedded SLAs or pre-`P-12` desktop `srx-gui` LTS contracts.
