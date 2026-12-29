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
* **Epics:** 15 | **Tasks:** 39 (`29` done, `0` in progress, `0` in review, `0` blocked, `10` todo, `0` backlog, `0` cancelled)
* **Next Ready Task:** `t-pn14-hello-world-receipt` (Ship hello-world, pn-gui, and first-hour receipt)
<!-- srx:plan:end:summary -->

## Epics

<!-- srx:plan:start:epics -->
| Epic | Status | Priority | Milestone | Progress | Title |
| :--- | :--- | :--- | :--- | :--- | :--- |
| [`e-pn00-canon`](./epics/e-pn00-canon.md) | `done` | `p0` | `v0.0.1` | `2/2` | Canon, Principles, Brand, Dossiers, GTM, and Site Verifier |
| [`e-pn01-rust-oracle`](./epics/e-pn01-rust-oracle.md) | `done` | `p0` | `v0.0.1` | `2/2` | Ten-Crate Pure-Rust Oracle and 20-Gate Proof Harness |
| [`e-pn02-sbc-hardware`](./epics/e-pn02-sbc-hardware.md) | `todo` | `p1` | `v0.2.0` | `0/2` | Physical 512 MiB ARM SBC Hardware G14 and G13 Validation |
| [`e-pn03-shulni-prereqs`](./epics/e-pn03-shulni-prereqs.md) | `done` | `p1` | `v0.1.0` | `3/3` | Upstream Shulni Prerequisites and Flat-Slab C11 ABI |
| [`e-pn04-os-leaf-spike`](./epics/e-pn04-os-leaf-spike.md) | `done` | `p1` | `v0.2.0` | `2/2` | OS CJK IME, 1x-DPI, and AccessKit Spike |
| [`e-pn05-sn-core-migration`](./epics/e-pn05-sn-core-migration.md) | `todo` | `p1` | `v0.2.0` | `0/3` | Wave 3 Crate-by-Crate Shulni Core Migration |
| [`e-pn06-web-tv-graduation`](./epics/e-pn06-web-tv-graduation.md) | `todo` | `p2` | `v0.3.0` | `0/2` | Web Bundle, TV Soak, and Sharbh gpui Beat-Gates |
| [`e-pn07-standalone-ga`](./epics/e-pn07-standalone-ga.md) | `todo` | `p2` | `v1.0.0` | `0/2` | Standalone Shulni and Prangri Ecosystem and 1.0 ABI Freeze |
| [`e-pn08-hardening`](./epics/e-pn08-hardening.md) | `done` | `p1` | `v0.1.0` | `3/3` | Agentic UI Hardening, Dossier Batch 1, and ADR-0008 |
| [`e-pn09-component-architecture`](./epics/e-pn09-component-architecture.md) | `done` | `p1` | `v0.2.0` | `4/4` | Three-Layer Component Architecture and Single Visual Authority |
| [`e-pn10-adaptive-fidelity`](./epics/e-pn10-adaptive-fidelity.md) | `done` | `p1` | `v0.0.1` | `3/3` | Adaptive Fidelity Unification, SealedSafety, and Wave 3 Parity |
| [`e-pn11-desktop-host`](./epics/e-pn11-desktop-host.md) | `done` | `p1` | `v0.2.0` | `3/3` | Opt-In pn-ffi desktop-host Spike and Three-OS CI |
| [`e-pn12-design-system-substrate`](./epics/e-pn12-design-system-substrate.md) | `done` | `p1` | `v0.2.0` | `2/2` | Default Design System, DisplayOp v2 SDF AA, and Multi-Surface Studio |
| [`e-pn13-pn-kit-host-abi`](./epics/e-pn13-pn-kit-host-abi.md) | `done` | `p1` | `v0.3.0` | `2/2` | pn-kit Export Facade, GlyphAtlas, ThemePackV1, and Six-Surface Host ABI |
| [`e-pn14-desktop-preview`](./epics/e-pn14-desktop-preview.md) | `in_progress` | `p0` | `v0.1.0-alpha` | `3/4` | Public Unstable Desktop Preview |
<!-- srx:plan:end:epics -->

## Dependency Graph

<!-- srx:plan:start:dag -->
```mermaid
flowchart TD
    n_t_pn00_canon_suite["[DONE] t-pn00-canon-suite"]
    n_t_pn00_pn_site_verifier["[DONE] t-pn00-pn-site-verifier"]
    n_t_pn01_oracle_crates["[DONE] t-pn01-oracle-crates"]
    n_t_pn01_pn_diff_gates["[DONE] t-pn01-pn-diff-gates"]
    n_t_pn14_governance_canon["[DONE] t-pn14-governance-canon"]
    n_t_pn14_hello_world_receipt["[TODO] t-pn14-hello-world-receipt"]
    n_t_pn14_pn_desktop_leaf["[DONE] t-pn14-pn-desktop-leaf"]
    n_t_pn14_pn_kit_window["[DONE] t-pn14-pn-kit-window"]
    n_t_pn02_kms_g13_soak["[TODO] t-pn02-kms-g13-soak"]
    n_t_pn02_pi_zero_g14["[TODO] t-pn02-pi-zero-g14"]
    n_t_pn03_sn_prereq_1["[DONE] t-pn03-sn-prereq-1"]
    n_t_pn03_sn_prereq_2["[DONE] t-pn03-sn-prereq-2"]
    n_t_pn03_sn_prereq_3["[DONE] t-pn03-sn-prereq-3"]
    n_t_pn04_ime_dpi_spike["[DONE] t-pn04-ime-dpi-spike"]
    n_t_pn04_pn_ffi_leaf["[DONE] t-pn04-pn-ffi-leaf"]
    n_t_pn05_migrate_layout_core["[TODO] t-pn05-migrate-layout-core"]
    n_t_pn05_migrate_seam["[TODO] t-pn05-migrate-seam"]
    n_t_pn05_migrate_widgets["[TODO] t-pn05-migrate-widgets"]
    n_t_pn08_adr0008["[DONE] t-pn08-adr0008"]
    n_t_pn08_batch1["[DONE] t-pn08-batch1"]
    n_t_pn08_phase0["[DONE] t-pn08-phase0"]
    n_t_pn09_m1_primitives["[DONE] t-pn09-m1-primitives"]
    n_t_pn09_m2_core_controls["[DONE] t-pn09-m2-core-controls"]
    n_t_pn09_m3_migration["[DONE] t-pn09-m3-migration"]
    n_t_pn09_m4_verification["[DONE] t-pn09-m4-verification"]
    n_t_pn10_fidelity_core["[DONE] t-pn10-fidelity-core"]
    n_t_pn10_fidelity_gates["[DONE] t-pn10-fidelity-gates"]
    n_t_pn10_fidelity_wave3["[DONE] t-pn10-fidelity-wave3"]
    n_t_pn11_deny_and_manifest["[DONE] t-pn11-deny-and-manifest"]
    n_t_pn11_desktop_host_spike["[DONE] t-pn11-desktop-host-spike"]
    n_t_pn11_three_os_ci["[DONE] t-pn11-three-os-ci"]
    n_t_pn12_phase0_tokens_sdf["[DONE] t-pn12-phase0-tokens-sdf"]
    n_t_pn12_s1_studio_gates["[DONE] t-pn12-s1-studio-gates"]
    n_t_pn13_stage_a_pn_kit_atlas_pack["[DONE] t-pn13-stage-a-pn-kit-atlas-pack"]
    n_t_pn13_stage_b_host_abi_faults["[DONE] t-pn13-stage-b-host-abi-faults"]
    n_t_pn06_tv_soak_and_gpui_beat["[TODO] t-pn06-tv-soak-and-gpui-beat"]
    n_t_pn06_web_bundle_failover["[TODO] t-pn06-web-bundle-failover"]
    n_t_pn07_standalone_docs_gtm["[TODO] t-pn07-standalone-docs-gtm"]
    n_t_pn07_v10_abi_freeze["[TODO] t-pn07-v10-abi-freeze"]
    n_t_pn01_oracle_crates --> n_t_pn00_canon_suite
    n_t_pn01_pn_diff_gates --> n_t_pn00_pn_site_verifier
    n_t_pn01_oracle_crates --> n_t_pn01_pn_diff_gates
    n_t_pn13_stage_a_pn_kit_atlas_pack --> n_t_pn14_governance_canon
    n_t_pn14_pn_kit_window --> n_t_pn14_hello_world_receipt
    n_t_pn14_governance_canon --> n_t_pn14_pn_desktop_leaf
    n_t_pn11_three_os_ci --> n_t_pn14_pn_desktop_leaf
    n_t_pn14_pn_desktop_leaf --> n_t_pn14_pn_kit_window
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
    n_t_pn02_kms_g13_soak --> n_t_pn05_migrate_seam
    n_t_pn05_migrate_layout_core --> n_t_pn05_migrate_widgets
    n_t_pn08_batch1 --> n_t_pn08_adr0008
    n_t_pn08_phase0 --> n_t_pn08_batch1
    n_t_pn08_adr0008 --> n_t_pn09_m1_primitives
    n_t_pn09_m1_primitives --> n_t_pn09_m2_core_controls
    n_t_pn09_m2_core_controls --> n_t_pn09_m3_migration
    n_t_pn09_m3_migration --> n_t_pn09_m4_verification
    n_t_pn08_adr0008 --> n_t_pn10_fidelity_core
    n_t_pn10_fidelity_core --> n_t_pn10_fidelity_gates
    n_t_pn10_fidelity_gates --> n_t_pn10_fidelity_wave3
    n_t_pn04_pn_ffi_leaf --> n_t_pn11_deny_and_manifest
    n_t_pn11_deny_and_manifest --> n_t_pn11_desktop_host_spike
    n_t_pn11_desktop_host_spike --> n_t_pn11_three_os_ci
    n_t_pn09_m4_verification --> n_t_pn12_phase0_tokens_sdf
    n_t_pn10_fidelity_wave3 --> n_t_pn12_phase0_tokens_sdf
    n_t_pn12_phase0_tokens_sdf --> n_t_pn12_s1_studio_gates
    n_t_pn12_s1_studio_gates --> n_t_pn13_stage_a_pn_kit_atlas_pack
    n_t_pn13_stage_a_pn_kit_atlas_pack --> n_t_pn13_stage_b_host_abi_faults
    n_t_pn05_migrate_widgets --> n_t_pn06_tv_soak_and_gpui_beat
    n_t_pn06_web_bundle_failover --> n_t_pn06_tv_soak_and_gpui_beat
    n_t_pn03_sn_prereq_3 --> n_t_pn06_web_bundle_failover
    n_t_pn05_migrate_widgets --> n_t_pn06_web_bundle_failover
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
| [`t-pn14-governance-canon`](./tasks/t-pn14-governance-canon.md) | `done` | `p0` | `e-pn14-desktop-preview` | `v0.1.0-alpha` | - | t-pn13-stage-a-pn-kit-atlas-pack | Land ADR-0016 and retitle the first public tag |
| [`t-pn14-hello-world-receipt`](./tasks/t-pn14-hello-world-receipt.md) | `todo` | `p0` | `e-pn14-desktop-preview` | `v0.1.0-alpha` | - | t-pn14-pn-kit-window | Ship hello-world, pn-gui, and first-hour receipt |
| [`t-pn14-pn-desktop-leaf`](./tasks/t-pn14-pn-desktop-leaf.md) | `done` | `p0` | `e-pn14-desktop-preview` | `v0.1.0-alpha` | - | t-pn14-governance-canon, t-pn11-three-os-ci | Split published pn-desktop leaf from pn-ffi |
| [`t-pn14-pn-kit-window`](./tasks/t-pn14-pn-kit-window.md) | `done` | `p0` | `e-pn14-desktop-preview` | `v0.1.0-alpha` | - | t-pn14-pn-desktop-leaf | Add pn-kit window feature and closed 0.x exports |
| [`t-pn02-kms-g13-soak`](./tasks/t-pn02-kms-g13-soak.md) | `todo` | `p1` | `e-pn02-sbc-hardware` | `v0.2.0` | - | t-pn02-pi-zero-g14 | Verify physical C8/RGB565 KMS/DRM G13 1,000-frame soak |
| [`t-pn02-pi-zero-g14`](./tasks/t-pn02-pi-zero-g14.md) | `todo` | `p1` | `e-pn02-sbc-hardware` | `v0.2.0` | - | t-pn01-pn-diff-gates | Measure srx-sbc G14 RSS and CPU on Pi Zero 2 W |
| [`t-pn03-sn-prereq-1`](./tasks/t-pn03-sn-prereq-1.md) | `done` | `p1` | `e-pn03-shulni-prereqs` | `v0.1.0` | - | t-pn01-oracle-crates | Track upstream SN-PREREQ-1 arrays, writes, strings, modules |
| [`t-pn03-sn-prereq-2`](./tasks/t-pn03-sn-prereq-2.md) | `done` | `p1` | `e-pn03-shulni-prereqs` | `v0.2.0` | - | t-pn03-sn-prereq-1 | Freeze handle-indexed flat-slab C11 ABI (SN-PREREQ-2) |
| [`t-pn03-sn-prereq-3`](./tasks/t-pn03-sn-prereq-3.md) | `done` | `p1` | `e-pn03-shulni-prereqs` | `v0.3.0` | - | t-pn03-sn-prereq-1 | Gate native wasm32 sn-host emitter under 2.0 MiB |
| [`t-pn04-ime-dpi-spike`](./tasks/t-pn04-ime-dpi-spike.md) | `done` | `p1` | `e-pn04-os-leaf-spike` | `v0.2.0` | - | t-pn01-pn-diff-gates | Run OS CJK IME, 1x-DPI, and AccessKit spike |
| [`t-pn04-pn-ffi-leaf`](./tasks/t-pn04-pn-ffi-leaf.md) | `done` | `p1` | `e-pn04-os-leaf-spike` | `v0.2.0` | - | t-pn04-ime-dpi-spike | Scaffold isolated deny(unsafe_code) pn-ffi leaf crate |
| [`t-pn05-migrate-layout-core`](./tasks/t-pn05-migrate-layout-core.md) | `todo` | `p1` | `e-pn05-sn-core-migration` | `v0.2.0` | - | t-pn05-migrate-seam | Migrate pn-layout and pn-core IR into .sn with parity |
| [`t-pn05-migrate-seam`](./tasks/t-pn05-migrate-seam.md) | `todo` | `p1` | `e-pn05-sn-core-migration` | `v0.2.0` | - | t-pn03-sn-prereq-2, t-pn04-pn-ffi-leaf, t-pn02-kms-g13-soak | Migrate pn-seam arenas and intent queue into .sn |
| [`t-pn05-migrate-widgets`](./tasks/t-pn05-migrate-widgets.md) | `todo` | `p1` | `e-pn05-sn-core-migration` | `v0.3.0` | - | t-pn05-migrate-layout-core | Migrate pn-widgets into .sn and retire Rust duplicates |
| [`t-pn08-adr0008`](./tasks/t-pn08-adr0008.md) | `done` | `p1` | `e-pn08-hardening` | `v0.1.0` | - | t-pn08-batch1 | Wire SRX_CORE_BACKEND, accept ADR-0008, and implement SBC_SLAB parity and offline CLI |
| [`t-pn08-batch1`](./tasks/t-pn08-batch1.md) | `done` | `p1` | `e-pn08-hardening` | `v0.1.0` | - | t-pn08-phase0 | Add gpui-kit and libghostty Foundation dossiers (Batch 1) |
| [`t-pn08-phase0`](./tasks/t-pn08-phase0.md) | `done` | `p1` | `e-pn08-hardening` | `v0.1.0` | - | - | Phase 0 SafetyModal, scrubber, WGSL atlas, gate, and doc fixes |
| [`t-pn09-m1-primitives`](./tasks/t-pn09-m1-primitives.md) | `done` | `p1` | `e-pn09-component-architecture` | `v0.2.0` | - | t-pn08-adr0008 | Implement M1 widget primitives, sanitizer, tokens, and cell backend |
| [`t-pn09-m2-core-controls`](./tasks/t-pn09-m2-core-controls.md) | `done` | `p1` | `e-pn09-component-architecture` | `v0.2.0` | - | t-pn09-m1-primitives | Implement M2 core controls and pn-web ARIA shadow mirror |
| [`t-pn09-m3-migration`](./tasks/t-pn09-m3-migration.md) | `done` | `p1` | `e-pn09-component-architecture` | `v0.2.0` | - | t-pn09-m2-core-controls | Migrate existing widgets to PaintContext and seal Band 2 |
| [`t-pn09-m4-verification`](./tasks/t-pn09-m4-verification.md) | `done` | `p1` | `e-pn09-component-architecture` | `v0.2.0` | - | t-pn09-m3-migration | Add M4 showcase runner and VER-SURF-68 gate |
| [`t-pn10-fidelity-core`](./tasks/t-pn10-fidelity-core.md) | `done` | `p1` | `e-pn10-adaptive-fidelity` | `v0.0.1` | - | t-pn08-adr0008 | Unify allocation-free pn-core::morph, SealedSafety, VRR helpers, and widgets |
| [`t-pn10-fidelity-gates`](./tasks/t-pn10-fidelity-gates.md) | `done` | `p1` | `e-pn10-adaptive-fidelity` | `v0.0.1` | - | t-pn10-fidelity-core | Wire workbench fidelity, morph-probe, G17/G18 gates, and xtask morph |
| [`t-pn10-fidelity-wave3`](./tasks/t-pn10-fidelity-wave3.md) | `done` | `p1` | `e-pn10-adaptive-fidelity` | `v0.0.1` | - | t-pn10-fidelity-gates | Ship Wave 3 fidelity.sn, native VRR pacer, DualVerify, and pn-site proofs |
| [`t-pn11-deny-and-manifest`](./tasks/t-pn11-deny-and-manifest.md) | `done` | `p1` | `e-pn11-desktop-host` | `v0.2.0` | - | t-pn04-pn-ffi-leaf | Add scoped deny policies, NOTICE attributions, and desktop-host feature |
| [`t-pn11-desktop-host-spike`](./tasks/t-pn11-desktop-host-spike.md) | `done` | `p1` | `e-pn11-desktop-host` | `v0.2.0` | - | t-pn11-deny-and-manifest | Implement concrete DesktopHost spike, SRX_GUI_BACKEND, and contract tests |
| [`t-pn11-three-os-ci`](./tasks/t-pn11-three-os-ci.md) | `done` | `p1` | `e-pn11-desktop-host` | `v0.2.0` | - | t-pn11-desktop-host-spike | Isolate default pn-ffi deny check and add three-OS desktop-host CI |
| [`t-pn12-phase0-tokens-sdf`](./tasks/t-pn12-phase0-tokens-sdf.md) | `done` | `p1` | `e-pn12-design-system-substrate` | `v0.2.0` | - | t-pn09-m4-verification, t-pn10-fidelity-wave3 | Add pn_core theme, DisplayOp v2 SDF AA, and zero-alloc GlyphProvider |
| [`t-pn12-s1-studio-gates`](./tasks/t-pn12-s1-studio-gates.md) | `done` | `p1` | `e-pn12-design-system-substrate` | `v0.2.0` | - | t-pn12-phase0-tokens-sdf | Wire G13 builtin audit, showcase presets, DisplayListWireV1, and studio playback |
| [`t-pn13-stage-a-pn-kit-atlas-pack`](./tasks/t-pn13-stage-a-pn-kit-atlas-pack.md) | `done` | `p1` | `e-pn13-pn-kit-host-abi` | `v0.3.0` | - | t-pn12-s1-studio-gates | Implement ADR-0015, pn-kit facade, R8 GlyphAtlas, ThemePackV1, and Q16.16 LUTs |
| [`t-pn13-stage-b-host-abi-faults`](./tasks/t-pn13-stage-b-host-abi-faults.md) | `done` | `p1` | `e-pn13-pn-kit-host-abi` | `v0.3.0` | - | t-pn13-stage-a-pn-kit-atlas-pack | Implement OsSurfaceLeafV1 C11 header, FfiFaultRing, native fonts, and mobile/TV leaves |
| [`t-pn06-tv-soak-and-gpui-beat`](./tasks/t-pn06-tv-soak-and-gpui-beat.md) | `todo` | `p2` | `e-pn06-web-tv-graduation` | `v0.3.0` | - | t-pn05-migrate-widgets, t-pn06-web-bundle-failover | Complete 72 h TV soak and W1-W5 gpui graduation benchmarks |
| [`t-pn06-web-bundle-failover`](./tasks/t-pn06-web-bundle-failover.md) | `todo` | `p2` | `e-pn06-web-tv-graduation` | `v0.3.0` | - | t-pn03-sn-prereq-3, t-pn05-migrate-widgets | Measure browser <= 2.0 MiB Web bundle and GPUDevice.lost failover |
| [`t-pn07-standalone-docs-gtm`](./tasks/t-pn07-standalone-docs-gtm.md) | `todo` | `p2` | `e-pn07-standalone-ga` | `v0.4.0` | - | t-pn02-kms-g13-soak, t-pn06-tv-soak-and-gpui-beat | Publish standalone Rust/Shulni quickstart and Phase 3 GTM kit |
| [`t-pn07-v10-abi-freeze`](./tasks/t-pn07-v10-abi-freeze.md) | `todo` | `p2` | `e-pn07-standalone-ga` | `v1.0.0` | - | t-pn07-standalone-docs-gtm | Freeze PN_ABI_VERSION 1.0 golden tests and release attestations |
<!-- srx:plan:end:kanban -->
