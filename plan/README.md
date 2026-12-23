# Prangri Feature Backlog

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Backlog
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-22
* **References:** [Prangri Vision](../design/prangri.md) | [Roadmap](../design/roadmap.md) | [Feature Freeze](../features/freeze.md) | [Core Principles](../principles/README.md)

This dashboard summarizes the Git-native backlog under `plan/`. Both `cargo xtask plan check` and `crates/pn-site` parse every `<!-- srx:plan:meta -->` TOML block, verify unique keys, check foreign keys, and reject dependency cycles.

## Summary

<!-- srx:plan:start:summary -->
* **Epics:** 8 | **Tasks:** 18 (`9` done, `5` in progress, `0` in review, `0` blocked, `4` todo, `0` backlog, `0` cancelled)
* **Next Ready Task:** `t-pn02-pi-zero-g14` (Measure srx-sbc G14 RSS and CPU on Pi Zero 2 W)
<!-- srx:plan:end:summary -->

## Epics

<!-- srx:plan:start:epics -->
| Epic | Status | Priority | Milestone | Progress | Title |
| :--- | :--- | :--- | :--- | :--- | :--- |
| [`e-pn00-canon`](./epics/e-pn00-canon.md) | `done` | `p0` | `v0.0.1` | `2/2` | Canon, Principles, Brand, Dossiers, GTM, and Site Verifier |
| [`e-pn01-rust-oracle`](./epics/e-pn01-rust-oracle.md) | `done` | `p0` | `v0.0.1` | `2/2` | Ten-Crate Pure-Rust Oracle and 20-Gate Proof Harness |
| [`e-pn02-sbc-hardware`](./epics/e-pn02-sbc-hardware.md) | `todo` | `p0` | `v0.1.0` | `0/2` | Physical 512 MiB ARM SBC Hardware G14 and G13 Validation |
| [`e-pn03-shulni-prereqs`](./epics/e-pn03-shulni-prereqs.md) | `done` | `p1` | `v0.1.0` | `3/3` | Upstream Shulni Prerequisites and Flat-Slab C11 ABI |
| [`e-pn04-os-leaf-spike`](./epics/e-pn04-os-leaf-spike.md) | `done` | `p1` | `v0.2.0` | `2/2` | OS CJK IME, 1x-DPI, and AccessKit Spike |
| [`e-pn05-sn-core-migration`](./epics/e-pn05-sn-core-migration.md) | `in_progress` | `p1` | `v0.2.0` | `0/3` | Wave 3 Crate-by-Crate Shulni Core Migration |
| [`e-pn06-web-tv-graduation`](./epics/e-pn06-web-tv-graduation.md) | `in_progress` | `p2` | `v0.3.0` | `0/2` | Web Bundle, TV Soak, and Sharbh gpui Beat-Gates |
| [`e-pn07-standalone-ga`](./epics/e-pn07-standalone-ga.md) | `todo` | `p2` | `v1.0.0` | `0/2` | Standalone Shulni and Prangri Ecosystem and 1.0 ABI Freeze |
<!-- srx:plan:end:epics -->

## Dependency Graph

<!-- srx:plan:start:dag -->
```mermaid
flowchart TD
    n_t_pn00_canon_suite["[DONE] t-pn00-canon-suite"]
    n_t_pn00_pn_site_verifier["[DONE] t-pn00-pn-site-verifier"]
    n_t_pn01_oracle_crates["[DONE] t-pn01-oracle-crates"]
    n_t_pn01_pn_diff_gates["[DONE] t-pn01-pn-diff-gates"]
    n_t_pn02_kms_g13_soak["[TODO] t-pn02-kms-g13-soak"]
    n_t_pn02_pi_zero_g14["[TODO] t-pn02-pi-zero-g14"]
    n_t_pn03_sn_prereq_1["[DONE] t-pn03-sn-prereq-1"]
    n_t_pn03_sn_prereq_2["[DONE] t-pn03-sn-prereq-2"]
    n_t_pn03_sn_prereq_3["[DONE] t-pn03-sn-prereq-3"]
    n_t_pn04_ime_dpi_spike["[DONE] t-pn04-ime-dpi-spike"]
    n_t_pn04_pn_ffi_leaf["[DONE] t-pn04-pn-ffi-leaf"]
    n_t_pn05_migrate_layout_core["[WIP] t-pn05-migrate-layout-core"]
    n_t_pn05_migrate_seam["[WIP] t-pn05-migrate-seam"]
    n_t_pn05_migrate_widgets["[WIP] t-pn05-migrate-widgets"]
    n_t_pn06_tv_soak_and_gpui_beat["[WIP] t-pn06-tv-soak-and-gpui-beat"]
    n_t_pn06_web_bundle_failover["[WIP] t-pn06-web-bundle-failover"]
    n_t_pn07_standalone_docs_gtm["[TODO] t-pn07-standalone-docs-gtm"]
    n_t_pn07_v10_abi_freeze["[TODO] t-pn07-v10-abi-freeze"]
    n_t_pn01_oracle_crates --> n_t_pn00_canon_suite
    n_t_pn01_pn_diff_gates --> n_t_pn00_pn_site_verifier
    n_t_pn01_oracle_crates --> n_t_pn01_pn_diff_gates
    n_t_pn02_pi_zero_g14 --> n_t_pn02_kms_g13_soak
    n_t_pn01_pn_diff_gates --> n_t_pn02_pi_zero_g14
    n_t_pn01_oracle_crates --> n_t_pn03_sn_prereq_1
    n_t_pn03_sn_prereq_1 --> n_t_pn03_sn_prereq_2
    n_t_pn03_sn_prereq_1 --> n_t_pn03_sn_prereq_3
    n_t_pn01_pn_diff_gates --> n_t_pn04_ime_dpi_spike
    n_t_pn04_ime_dpi_spike --> n_t_pn04_pn_ffi_leaf
    n_t_pn05_migrate_seam --> n_t_pn05_migrate_layout_core
    n_t_pn03_sn_prereq_2 --> n_t_pn05_migrate_seam
    n_t_pn04_pn_ffi_leaf --> n_t_pn05_migrate_seam
    n_t_pn05_migrate_layout_core --> n_t_pn05_migrate_widgets
    n_t_pn05_migrate_widgets --> n_t_pn06_tv_soak_and_gpui_beat
    n_t_pn06_web_bundle_failover --> n_t_pn06_tv_soak_and_gpui_beat
    n_t_pn03_sn_prereq_3 --> n_t_pn06_web_bundle_failover
    n_t_pn02_kms_g13_soak --> n_t_pn07_standalone_docs_gtm
    n_t_pn06_tv_soak_and_gpui_beat --> n_t_pn07_standalone_docs_gtm
    n_t_pn07_standalone_docs_gtm --> n_t_pn07_v10_abi_freeze
```
<!-- srx:plan:end:dag -->

## Task Board

<!-- srx:plan:start:kanban -->
| Key | Status | Priority | Epic | Milestone | Gates | Depends On | Title |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| [`t-pn00-canon-suite`](./tasks/t-pn00-canon-suite.md) | `done` | `p0` | `e-pn00-canon` | `v0.0.1` | - | t-pn01-oracle-crates | Author principles, design, brand, features, dossiers, and ADRs |
| [`t-pn00-pn-site-verifier`](./tasks/t-pn00-pn-site-verifier.md) | `done` | `p0` | `e-pn00-canon` | `v0.0.1` | - | t-pn01-pn-diff-gates | Extend pn-site ingestion, DAG/header/token checks, and pin CI |
| [`t-pn01-oracle-crates`](./tasks/t-pn01-oracle-crates.md) | `done` | `p0` | `e-pn01-rust-oracle` | `v0.0.1` | - | - | Ship nine zero-dependency pure-Rust oracle crates |
| [`t-pn01-pn-diff-gates`](./tasks/t-pn01-pn-diff-gates.md) | `done` | `p0` | `e-pn01-rust-oracle` | `v0.0.1` | - | t-pn01-oracle-crates | Add pn-diff pixeldiff engine, swatches, and 20-gate suite |
| [`t-pn02-kms-g13-soak`](./tasks/t-pn02-kms-g13-soak.md) | `todo` | `p0` | `e-pn02-sbc-hardware` | `v0.1.0` | - | t-pn02-pi-zero-g14 | Verify physical C8/RGB565 KMS/DRM G13 1,000-frame soak |
| [`t-pn02-pi-zero-g14`](./tasks/t-pn02-pi-zero-g14.md) | `todo` | `p0` | `e-pn02-sbc-hardware` | `v0.1.0` | - | t-pn01-pn-diff-gates | Measure srx-sbc G14 RSS and CPU on Pi Zero 2 W |
| [`t-pn03-sn-prereq-1`](./tasks/t-pn03-sn-prereq-1.md) | `done` | `p1` | `e-pn03-shulni-prereqs` | `v0.1.0` | - | t-pn01-oracle-crates | Track upstream SN-PREREQ-1 arrays, writes, strings, modules |
| [`t-pn03-sn-prereq-2`](./tasks/t-pn03-sn-prereq-2.md) | `done` | `p1` | `e-pn03-shulni-prereqs` | `v0.2.0` | - | t-pn03-sn-prereq-1 | Freeze handle-indexed flat-slab C11 ABI (SN-PREREQ-2) |
| [`t-pn03-sn-prereq-3`](./tasks/t-pn03-sn-prereq-3.md) | `done` | `p1` | `e-pn03-shulni-prereqs` | `v0.3.0` | - | t-pn03-sn-prereq-1 | Gate native wasm32 sn-host emitter under 2.0 MiB |
| [`t-pn04-ime-dpi-spike`](./tasks/t-pn04-ime-dpi-spike.md) | `done` | `p1` | `e-pn04-os-leaf-spike` | `v0.2.0` | - | t-pn01-pn-diff-gates | Run OS CJK IME, 1x-DPI, and AccessKit spike |
| [`t-pn04-pn-ffi-leaf`](./tasks/t-pn04-pn-ffi-leaf.md) | `done` | `p1` | `e-pn04-os-leaf-spike` | `v0.2.0` | - | t-pn04-ime-dpi-spike | Scaffold isolated deny(unsafe_code) pn-ffi leaf crate |
| [`t-pn05-migrate-layout-core`](./tasks/t-pn05-migrate-layout-core.md) | `in_progress` | `p1` | `e-pn05-sn-core-migration` | `v0.2.0` | - | t-pn05-migrate-seam | Migrate pn-layout and pn-core IR into .sn with parity |
| [`t-pn05-migrate-seam`](./tasks/t-pn05-migrate-seam.md) | `in_progress` | `p1` | `e-pn05-sn-core-migration` | `v0.2.0` | - | t-pn03-sn-prereq-2, t-pn04-pn-ffi-leaf | Migrate pn-seam arenas and intent queue into .sn |
| [`t-pn05-migrate-widgets`](./tasks/t-pn05-migrate-widgets.md) | `in_progress` | `p1` | `e-pn05-sn-core-migration` | `v0.3.0` | - | t-pn05-migrate-layout-core | Migrate pn-widgets into .sn and retire Rust duplicates |
| [`t-pn06-tv-soak-and-gpui-beat`](./tasks/t-pn06-tv-soak-and-gpui-beat.md) | `in_progress` | `p2` | `e-pn06-web-tv-graduation` | `v0.3.0` | - | t-pn05-migrate-widgets, t-pn06-web-bundle-failover | Complete 72 h TV soak and W1-W5 gpui graduation benchmarks |
| [`t-pn06-web-bundle-failover`](./tasks/t-pn06-web-bundle-failover.md) | `in_progress` | `p2` | `e-pn06-web-tv-graduation` | `v0.3.0` | - | t-pn03-sn-prereq-3 | Measure browser <= 2.0 MiB Web bundle and GPUDevice.lost failover |
| [`t-pn07-standalone-docs-gtm`](./tasks/t-pn07-standalone-docs-gtm.md) | `todo` | `p2` | `e-pn07-standalone-ga` | `v0.4.0` | - | t-pn02-kms-g13-soak, t-pn06-tv-soak-and-gpui-beat | Publish standalone Rust/Shulni quickstart and Phase 3 GTM kit |
| [`t-pn07-v10-abi-freeze`](./tasks/t-pn07-v10-abi-freeze.md) | `todo` | `p2` | `e-pn07-standalone-ga` | `v1.0.0` | - | t-pn07-standalone-docs-gtm | Freeze PN_ABI_VERSION 1.0 golden tests and release attestations |
<!-- srx:plan:end:kanban -->
