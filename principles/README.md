# Prangri Core Principles

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** All 10 Normative
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-22
* **References:** [Prangri Vision](../design/prangri.md) | [Architecture](../design/architecture.md) | [ADR Index](../adr/README.md) | [Specs Index](../specs/README.md) | [Dossiers](../dossiers/README.md) | [Sharbh Principles](https://github.com/Tantrh/sharbh/blob/main/principles/README.md)

This directory is the normative constitution of **Prangri (`pn`)**. Each principle governs at least two crates, maps to live verification gates or planned roadmap milestones, and aligns with the Sharbh Trinity constitution (`P-01`–`P-15` in `Tantrh/sharbh`).

---

## 1. Document Role Map

| Directory or File | Normative Role | What Belongs There |
| :--- | :--- | :--- |
| `principles/` | Constitution | Durable invariants, conflict precedence, and gate bindings. |
| `adr/` | Technical choices | ABI decisions, language boundaries, namespace rules, and exit triggers (`ADR-0001`–`ADR-0016`, listed in the [ADR Index](../adr/README.md)). |
| `specs/` | Crate contracts | Scene IR, swapchain ABI, compositor rules, and verification thresholds. |
| `features/` | Surface behavior | Six-surface capability matrix, sensible defaults, freeze ledger, and anti-features. |
| `design/` | Strategy & plans | Vision, architecture, roadmap, GTM, workflows, journeys, and portal design. |
| `brand/` | Visual identity | Design tokens, quantized palettes, vector marks, and UI iconography. |
| `dossiers/` | Market evidence | Audits of 18 contemporary GUI toolkits across three evolutionary lineages. |
| `plan/` | Execution backlog | Git-native epics and acyclic task DAG with acceptance criteria. |
| `AGENTS.md` | Workflow rules | Clean-room rules, Git signing, worktrees, and CI verification commands. |

---

## 2. Normative Principles Index

| ID | Title | Precedence | Status | Scope |
| :--- | :--- | :--- | :--- | :--- |
| [P-01](./cleanroom.md) | Clean-Room Apache-2.0 and Permissive Dependency Boundary | Rank 1 — Hard Boundary | **Normative** | `Apache-2.0` core, closed SPDX allowlist, zero embedded commercial fees, zero copyleft links. |
| [P-02](./confinement.md) | Hostile-Boundary Confinement and Input Quarantine | Rank 1 — Hard Boundary | **Normative** | `INV-GUI-02` clipboard quarantine, `VER-SURF-67` CSP, `PROT_READ` SHM, `unsafe` leaf isolation. |
| [P-03](./capsules.md) | Unoccludable Safety Capsules and Risk Visibility | Rank 1 — Hard Boundary | **Normative** | `INV-GUI-08` non-occlusion, Band 2 focus trap, 48-state sealed WCAG/CVD capsule palettes. |
| [P-04](./determinism.md) | Deterministic Proofs and Honest Benchmarks | Rank 2 — Epistemic Integrity | **Normative** | 20+ automated gates, `pn-diff` heatmaps, `Target` vs. `Measured` reporting discipline. |
| [P-05](./seam.md) | Headless Semantic `StranglerSeam` Portability | Rank 2 — Epistemic Integrity | **Normative** | `ViewModel` / `UiIntent` separation, `SRX_GUI_BACKEND` switch, zero framework leakage. |
| [P-06](./shulni.md) | Prerequisite-Gated Shulni Core Evolution | Rank 3 — Runtime Architecture | **Normative** | `SN-PREREQ-1..3`, handle-indexed flat-slab C11 ABI, one authoritative implementation, rollback. |
| [P-07](./frugality.md) | Misery-Floor Frugality and `0 Hz` Dormancy | Rank 3 — Runtime Architecture | **Normative** | `<= 32 MiB` SBC `VmRSS`, `<= 180 MiB` desktop PSS, `<= 2.0 MiB` zero-`wgpu` Web, `0` idle timers. |
| [P-08](./surfaces.md) | Any-Screen Proportionality and Fault Cushioning | Rank 3 — Runtime Architecture | **Normative** | Surface-native Desktop, Web, Mobile, Tablet, TV, SBC adapters; CUJ 2 and `WebGPU` failover. |
| [P-09](./ergonomics.md) | Calm Tiling and Universal Accessibility | Rank 4 — Human Experience | **Normative** | `AccessKit` coalescing, `48`-state `CVD` `ΔE_OK >= 0.12`, CJK IME safety, `0 ms` reduced motion. |
| [P-10](./legibility.md) | Unambiguous Prose and ASD-STE100 Discipline | Rank 4 — Human Experience | **Normative** | ASD-STE100 Issue 9 across docs, CLI, and errors; plain-English gate labels; zero bundled dictionary. |

---

## 3. Two-Phase Conflict Precedence (`M-01`)

Prangri separates **design-time synthesis** from **runtime tie-breaking**:

1. **Runtime phase (fail-closed):** `Rank 1` overrides `Rank 2`, `Rank 2` overrides `Rank 3`, and `Rank 3` overrides `Rank 4`.
2. **Design phase (synthesize first):** Solve collisions structurally before relaxing a lower-ranked principle. Rank overrides require an ADR documenting a legal, physical, or mathematical invariant.
3. **Immutable IDs:** `P-01` through `P-10` stay monotonic. Append new principles sequentially; never renumber existing IDs.

```mermaid
flowchart TD
    R1["Rank 1: P-01, P-02, P-03 Hard Boundary"]
    R2["Rank 2: P-04, P-05 Integrity and Seam"]
    R3["Rank 3: P-06, P-07, P-08 Runtime"]
    R4["Rank 4: P-09, P-10 Experience"]
    R1 -->|"Strict runtime veto"| R2
    R2 -->|"Proof over speed"| R3
    R3 -->|"Budgets and seams"| R4
```

---

## 4. Cross-Principle Resolution Matrix

| Collision Pair | Structural Mechanism | Accepted Secondary Cost |
| :--- | :--- | :--- |
| **`P-01` vs. `P-06`** | Compile `.sn` to strict ISO C11 with zero external runtime; isolate `extern "C"` inside `pn-ffi` leaf. | Versioned flat-slab ABI upkeep and C11 cross-compiler matrix. |
| **`P-02` vs. `P-07`** | `PROT_READ` seqlock SHM (`MAX_SEQLOCK_RETRIES = 4`) drops stale frames rather than blocking or copying. | Occasional skipped frame under heavy writer contention. |
| **`P-03` vs. `P-08`** | Seal Safety Capsule slots `0..32` across both `RGB565`/`C8` hardware LUTs and `Web`/`Desktop` overlays. | Reduced free palette entries for non-critical theme accents. |
| **`P-04` vs. `P-07`** | Run pure-CPU `pn-render`, `pn-sbc`, and `pn-diff` proof suites in CI without resident GPUs. | Hardware timing metrics remain tagged `Target` until device runners attach. |
| **`P-05` vs. `P-06`** | Hide `.sn` vs. Rust module ownership behind `StranglerSeam`; retire Rust logic once parity passes. | Short overlap window during dual-run parity tests. |
| **`P-07` vs. `P-09`** | Coalesce streaming `AccessKit` updates to `10–15 Hz` while keeping interactive input flushes at `0 ms`. | Minor screen-reader lag during `100,000`-line build floods. |
| **`P-08` vs. `P-01`** | Keep `pn-web` zero-`wgpu` (static WGSL + `Canvas2D` + DOM); exclude `Stylo` (`MPL-2.0`) and `WebKitGTK` (`LGPL`). | Custom minimal layout and DOM bridge code. |
| **`P-10` vs. `P-04`** | Pair every internal gate ID (`G13`, `W2`, `VER-SURF-67`) with a plain-English capability label in public UI. | Slightly wider table headers on `prangri.dev`. |

---

## 5. Principle-to-Crate Map

```mermaid
flowchart LR
    R1["Rank 1: P-01 to P-03"] --> C1["deny.toml, pn-platform, pn-web, pn-sbc"]
    R2["Rank 2: P-04 to P-05"] --> C2["pn-diff, pn-shell, pn-seam, pn-site"]
    R3["Rank 3: P-06 to P-08"] --> C3["wave2/sbc, pn-ffi, pn-render, pn-layout"]
    R4["Rank 4: P-09 to P-10"] --> C4["pn-widgets, pn-core, brand, docs"]
```

---

## 6. Amendment Governance

To amend, suspend, or supersede any principle: open an ADR in [adr/README.md](../adr/README.md), complete a cold-context review, and record Lead Maintainer approval under [GOVERNANCE.md](../GOVERNANCE.md).

---

## 7. Cold-Reader Glossary

| Term | Meaning |
| :--- | :--- |
| `CVD` | Color-vision deficiency (protanopia, deuteranopia, tritanopia) tested via Machado (2009) `ΔE_OK >= 0.12`. |
| `Misery Floor` | Worst-case hardware target: `512 MiB` RAM Linux ARM SBC without GPU drivers or Mesa `Lavapipe`. |
| `Safety Capsule` | High-contrast, non-occludable risk badge locked across all 48 theme and `CVD` states. |
| `StranglerSeam` | Renderer-agnostic `ViewModel`/`UiIntent` trait boundary decoupling hosts from UI backends. |
| `Target` vs. `Measured` | Label distinguishing design budget caps from numbers timed on named hardware with a command. |
| `SN-PREREQ-1..3` | Upstream Shulni compiler capabilities required before migrating non-POD Prangri modules to `.sn`. |
