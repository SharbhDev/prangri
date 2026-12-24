<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-05b"
key = "t-pn05-migrate-layout-core"
kind = "task"
title = "Migrate pn-layout and pn-core IR into .sn with parity"
status = "in_progress"
priority = "p1"
epic = "e-pn05-sn-core-migration"
depends_on = ["t-pn05-migrate-seam"]

[ext]
milestone = "v0.2.0"
```

# Task: Migrate pn-layout and pn-core IR into Shulni

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** In Progress
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Pass bit-exact dual-run parity on `G12`, `VER-SURF-36`, `VER-SURF-50`, and `INV-GUI-08`, then retire duplicate Rust core modules (`P-06`).

## Progress

* Landed multi-module `wave3/pn_core` (`G12`, `INV-GUI-08`, `VER-SURF-50`), `wave3/pn_layout` (`VER-SURF-36` UTF-8/UTF-16 offsets, complex classification, cell wrap, `O(log N)` `HeightIndex`, and `G12` multi-pane integer splits), `wave3/pn_render` (`FramePacerState`, `WebGpuFailoverState`, and `TileCache32` LRU cache), `wave3/pn_platform` (`GpuRecovery16`, `ShmReaderState`, clipboard quarantine, and `KeymapTable32`), `wave3/pn_diff` (`PixelDiffAcc`, binary `P6` `PpmBuf256`, and `44`-state `SwatchRectOp`), `wave3/pn_web` (`CameraGuard32`, `DomBridge256`, and `security.sn`), `wave3/pn_sbc` (`C8Palette256`, `DirtyGrid64`, `FocusRing8`, `AnsiBuf64`, `G14` budget, and `SbcSwapState`), and `wave3/pn_shell` (`PostureState`, `ShellModalState`, `WorkbenchState`, and `GateSuiteState`; `10/10` runtime crates hosted).
* Verified bit-exact dual-run parity (`pn_core_dual_run_matches_rust_oracle`, `pn_layout_dual_run_matches_rust_oracle`, `pn_render_dual_run_matches_rust_oracle`, `pn_platform_dual_run_matches_rust_oracle`, `pn_diff_dual_run_matches_rust_oracle`, `pn_web_dual_run_matches_rust_oracle`, `pn_sbc_dual_run_matches_rust_oracle`, `pn_shell_dual_run_matches_rust_oracle`) and 10-package `pn-wave3-soak` (`SRX_GUI_BACKEND` rollback switch, `500` iterations, `8,000` `layout_ops`, `6,500` `render_ops`, `6,000` `platform_ops`, `18,000` `diff_ops`, `6,500` `web_ops`, `8,500` `sbc_ops`, `7,000` `shell_ops`, `0` mismatches, `p99_us=134 < 8,333`). Duplicate Rust retirement stays deferred until soak sign-off.
