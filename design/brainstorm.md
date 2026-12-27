# Prangri Initial Brainstorm Brief — Shulni Evolution, Toolkits, and GTM

* **Author:** Sarvex ☠ Jatasra
* **Date:** 2026-12-22
* **Version:** `0.0.1`
* **Status:** Superseded by [prangri.md](./prangri.md)
* **Standard:** ASD-STE100 Issue 9
* **References:** [Vision](./prangri.md) | [Architecture](./architecture.md) | [Roadmap](./roadmap.md) | [GTM Strategy](./gtm.md) | [Design Index](./README.md) | [ADR-0004](../adr/0004-shulni-evolution.md) | [ADR-0005](../adr/0005-namespace-and-governance.md)

## Overview

> **Historical Record:** This document preserves the 2026-12-22 Pass-1 brainstorm synthesis moved into `design/`. Later work expanded the toolkit audit to 29 dossiers, standardized the `pn-*` namespace under [ADR-0005](../adr/0005-namespace-and-governance.md), and adopted `Apache-2.0` licensing across core crates. Current normative status lives in [prangri.md](./prangri.md).

**Prangri (`pn`)** is the Left Wing GUI toolkit of the Sharbh Trinity (`Sharbh` center ADE, `Shulni` Right Wing language, `Prangri` Left Wing GUI toolkit). At brainstorm time, `./prangri` shipped 10 pure-Rust runtime crates (`pn-core`, `pn-diff`, `pn-layout`, `pn-platform`, `pn-render`, `pn-sbc`, `pn-seam`, `pn-shell`, `pn-web`, `pn-widgets`), 20 live verification gates, a static zero-JS website (`crates/pn-site`, `prangri.dev`), and early Shulni (`.sn`) SBC artifacts (`probes/sbc/main.sn`, `wave2/sbc/sbc.sn`).

Compared to `SharbhDev/sharbh`, Prangri lacked foundational planning, constitutional principles, roadmap, development workflow, feature freeze, brand design canon, contemporary GUI toolkit dossiers, SWOT analysis, and Go-To-Market (GTM) strategy. Those foundations guide Prangri from a Rust bootstrap harness into a Shulni-native, multi-surface GUI toolkit behind `StranglerSeam`.

This brief synthesizes the anchored architecture, 2026 research across contemporary GUI toolkits, and deduplicated critiques from seven independent review lenses.

---

## Analysis

### 1. Deduplicated Findings from Seven Review Lenses

Seven fresh-context reviewers audited the anchored concept in parallel against the live repositories (`sharbh`, `prangri`, and `shulni`):

| Lens | Severity | Key Finding | Resolution Folded Into Architecture |
| :--- | :--- | :--- | :--- |
| `Codebase Details` | Blocker | `srx-sn` (`c11.rs`, `ir.rs`, `frontend.rs`) stubbed `Expr::Index` and `MethodCall` to `"0u"`, emitted zero string bytes, erased `[T; N]` and generics to `uint64_t`, and lacked field mutation or multi-module imports. | Gate every `.sn` migration wave explicitly on upstream Shulni compiler prerequisites (`SN-PREREQ-1..3`). Keep the 10 Rust `pn-*` crates as the live executable oracle until each prerequisite lands. |
| `Design Critic` and `Implementation Readiness` | Blocker | Workspace `Cargo.toml` enforces `unsafe_code = "forbid"`, and `pn-site` proofs link `pn-*` directly. Calling `.sn`-emitted C11 from Rust requires `extern "C"` (`unsafe`), and crossing C11 at `120 Hz` risks copy bloat or UB. | Isolate all C11 `.sn` FFI and OS windowing, IME, `AccessKit`, and SHM calls into one dedicated `#![deny(unsafe_code)]` leaf crate (`pn-ffi`). Use a handle-indexed flat-slab ABI benchmarked on `W1`–`W5`; exclude C11 `.sn` from `srx-web` until native `sn-host` (`wasm32`) clears `<= 2.0 MiB`. |
| `Inventive Catalyst` and `Design Critic` | Blocker | Maintaining `gpui`, 10 Rust `pn-*` crates, and `.sn` modules simultaneously creates triple maintenance and drift. | Enforce **one authoritative implementation per module**. Once a `.sn` module passes bit-exact dual-run parity across all 20+ gates, retire the duplicate Rust logic while retaining `SRX_GUI_BACKEND` rollback. |
| `Codebase Details` and `Scope Minimizer` | Blocker | Sharbh `P-12`, `ADR-0001`, `ADR-0009`, `prangri/adr/0001-toolkit.md`, and `shulni/design/shulni.md` conflicted on contingency-only `<= 3`-crate desktop fallback versus planned Shulni-native evolution. | Publish [ADR-0004](../adr/0004-shulni-evolution.md) to formalize Prangri graduation criteria (`W1`–`W5`, `<200 LOC` CJK IME plus `1x`-DPI spike, `AccessKit`). Keep Sharbh Track A (`v0.1.0`–`v0.4.0` on `gpui 0.3.x`) strictly non-blocking until Sharbh amends `P-12` by ADR. |
| `Implementation Readiness`, `Structural Validator`, and `Codebase Details` | Blocker | `pn-site` only ingested flat `design/`, `specs/`, and `adr/` (skipping `README.md` and nested `dossiers/<slug>/README.md` or `plan/`), failed on oversized gzip output, banned `.js`/`.mjs`, unguarded email tokens, duplicate `<title>`, and internal workflow terms, and clipped Mermaid labels. `ci.yml` clones unpinned `shulni` with no cache. | Extend `pn-site` (zero extra external crates) with recursive slug-safe ingestion, frontmatter stripping, plan-DAG cycle checks, ASD-STE100 header checks, dynamic crate/gate counts, and bounded `llms-full.txt`. Pin `shulni` commit SHA and cache in `ci.yml`. |
| `Naive Reader` | Blocker | Naming clashes (`pn-*` crates, `srx-*` binaries, `SrxDisplayList`, `PrangriWorkbench`, `Shulni`), unexplained gate codes, and unlabelled `0.0.1` target budgets versus measured competitor RAM hurt developer trust. | Lock a namespace boundary table (`pn-*` portable toolkit crates versus `srx-*` Sharbh host binaries). Standardize spelling to `Prangri` and `Shulni`, tag every metric `Target` or `Measured (hardware + command)`, and confine classical origin notes to brand docs. |
| `Structural Validator` and `Codebase Details` | Major | Adding `design/brand.md` duplicates [brand/DESIGN.md](../brand/DESIGN.md). Duplicating the full 22-theme `tokens.toml` creates split-brain drift and breaks the flat `theme_toml.rs` parser. | Keep brand docs strictly in [brand/DESIGN.md](../brand/DESIGN.md) and [brand/ICONOGRAPHY.md](../brand/ICONOGRAPHY.md). Keep `brand/themes/prangri.toml` intact for `theme_toml.rs`, and scope `brand/tokens.toml` to Prangri wing tokens, Safety Capsule, and `RGB565`/`C8` quantization. |
| `Scope Minimizer` and `Design Critic` | Major | Mirroring the 450-dossier scale onto a `0.0.1` toolkit wastes tokens and creates doc sprawl. External developers will not adopt a pre-self-hosted `.sn` GUI toolkit today. | Start with 16 high-signal toolkits across three evolutionary lineages (later expanded to 29 in [dossiers/README.md](../dossiers/README.md)). Stage GTM around falsifiable wedges: zero-JS proof renders and `512 MiB` SBC first, Sharbh graduation second, external Shulni plus Prangri ecosystem third. |

---

### 2. Contradictions and Ideal Final Result (IFR)

| Contradiction | Structural Transform | Resolution | Accepted Secondary Cost |
| :--- | :--- | :--- | :--- |
| Live 20-gate Rust proofs versus migrating logic into `.sn` without dual-codebase drift | Segmentation and Inversion | Split each crate into a pure-logic core and a thin `#![deny(unsafe_code)]` FFI/OS leaf. After a `.sn` module passes shadow-diff parity on all gates, delete duplicate Rust logic and run `pn-site` proofs against the `.sn` artifact. | Versioned flat-slab C11 ABI maintenance and cross-language stack traces. |
| Six-surface `gpui` replacement versus non-blocking Sharbh Track A delivery | Intermediary and Cushioning | Keep `gpui 0.3.x` as the Track A cushion behind `srx-kit` `StranglerSeam`. Graduate Prangri surface-by-surface (`SBC`, `Web`, `TV`, `Desktop`, `Mobile`) only after beating hard gates (`W1`–`W5`, CJK IME, `1x`-DPI, `AccessKit`). | Maintaining `StranglerSeam` adapters during overlap phases. |
| Sharbh-grade governance versus lean tooling | Extraction and Preliminary Action | Fold plan-DAG cycle checks, header/link/STE-100 validation, and token-parity checks directly into `pn-site check` (zero extra external crates). Governance enforces itself on every site build. | Slightly longer `pn-site check` runtime in CI. |
| Credible external GTM versus Stage 1 Shulni compiler immaturity | Inversion and Disposable Probes | Lead external positioning with verifiable pure-Rust `0 B JS` build-time framebuffer proofs and permissive `512 MiB` SBC displays (where `Slint` and `Qt` impose commercial or copyleft limits). Expose `.sn` kernels as benchmarked opt-in modules. | Public visibility of early `.sn` parity regressions in CI. |

**Ideal Final Result (IFR):** One authoritative implementation per Prangri module (Rust oracle initially, Shulni `.sn` once compiler prerequisites and dual-run parity pass) behind one `StranglerSeam`, guarded by 20+ automated visual and latency gates and one self-enforcing `pn-site check` CI gate.

---

### 3. Initial Contemporary GUI Toolkit Lineages (16 Toolkits)

* **Lineage A — Language / DSL + GUI Toolkit Co-Evolution (6):** `flutter`, `swiftui`, `compose-multiplatform`, `slint`, `qt-qml`, `makepad`.
* **Lineage B — Flagship IDE / Editor / Desktop-Driven Rust Toolkits (5):** `gpui`, `xilem-masonry`, `iced`, `floem`, `rune`.
* **Lineage C — Misery-Floor, Embedded, and Multi-Surface Toolkits (5):** `lvgl`, `clay`, `dear-imgui`, `egui`, `dioxus-blitz`.

---

### 4. Phased GTM Strategy and SWOT Summary

* **Phase 0 (`v0.0.x`):** Verifiable `0 B JS` visual proof wedge via `prangri.dev` and `pn-diff` 44-state swatch heatmaps.
* **Phase 1 (`v0.1.0`):** Permissive `512 MiB` SBC/embedded wedge (`srx-sbc` passing `G14` `<= 32 MiB` `VmRSS`) where `Slint` imposes a commercial fee and `Qt` carries LGPL/GPL burden.
* **Phase 2 (`v0.2.0`–`v0.3.0`):** Sharbh `StranglerSeam` graduation after passing `<200 LOC` CJK IME plus `1x`-DPI spike and head-to-head `W1`–`W5` benchmarks against `gpui 0.3.x`.
* **Phase 3 (`v0.4.0`–`v1.0.0`):** Standalone Shulni plus Prangri packages once Shulni self-hosts (`G8`) and clears `SN-PREREQ-1..3`.

---

## Goals vs. Non-Goals

* **In-Scope Goals:** Fast-forward `./prangri` to `origin/main`; create dedicated worktree; ship `adr/0003-0004`, [principles/](../principles/README.md) (`P-01`–`P-10`), `brand/` canon ([DESIGN.md](../brand/DESIGN.md), [ICONOGRAPHY.md](../brand/ICONOGRAPHY.md), `tokens.toml`), `design/` core docs, `features/` ledger, initial `dossiers/` catalog, `plan/` DAG, `.agents/`, `.githooks/`, `.srx/ste-glossary.toml`, updated `AGENTS.md`, `CONTRIBUTING.md`, `README.md`, extended `pn-site` governance verifier, and SHA-pinned `shulni` CI.
* **Out-of-Scope Non-Goals:** Modifying `SharbhDev/sharbh` or `SharbhDev/shulni` code in the bootstrap pass; duplicating Sharbh's 450 ADE dossiers or full 22-theme `tokens.toml`; introducing `.js`/`.mjs` files or extra external crates; publishing unlabelled performance targets as measurements.

## Alternatives Weighed

1. **Full `.sn` runtime rewrite immediately:** Rejected because `srx-sn` Stage 1 could not yet compile dynamic graphs or OS, GPU, and Web leaves.
2. **Keep `.sn` restricted to `srx-sbc` permanently:** Rejected because Prangri targets a Shulni-native core across surfaces.
3. **Contingency-only desktop forever or unconditional `gpui` replacement:** Rejected in favor of planned benchmark-gated graduation non-blocking to Sharbh Track A.
4. **Separate 7-tool `xtask` suite plus forked 22-theme table:** Rejected to avoid drift; `pn-site check` enforces governance with zero extra crates.
5. **Skip dossiers, GTM, and principles:** Rejected because Prangri required Sharbh-parity foundations; initially capped at 16 lineage-matched toolkits with honest `Target` vs. `Measured` discipline.

## Key Decisions and Staging for Next Steps

* One authoritative implementation per module behind `StranglerSeam`; `#![deny(unsafe_code)]` FFI leaf crate isolated from `#![forbid(unsafe_code)]` pure cores.
* Shulni compiler prerequisites (`SN-PREREQ-1..3`) gate Waves 3–4 `.sn` core migration.
* `pn-site check` enforces zero `.js`/`.mjs`, zero broken links, unique `<title>`, acyclic `plan/` DAG, required ASD-STE100 headers, brand token parity, and strict byte budgets.
* All commits remain SSH-signed atomic batches pushed from dedicated worktrees to `origin/main`.
