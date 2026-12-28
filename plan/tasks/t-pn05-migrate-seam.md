<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-05a"
key = "t-pn05-migrate-seam"
kind = "task"
title = "Migrate pn-seam arenas and intent queue into .sn"
status = "todo"
priority = "p1"
epic = "e-pn05-sn-core-migration"
depends_on = ["t-pn03-sn-prereq-2", "t-pn04-pn-ffi-leaf", "t-pn02-kms-g13-soak"]

[ext]
milestone = "v0.2.0"
```

# Task: Migrate pn-seam Arenas and Intent Queue into Shulni

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Todo
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Pass dual-run equivalence on `G11` and `W4`, soak with rollback switch, then delete duplicate Rust logic (`P-06`).

## Progress

* Landed multi-module `wave3/pn_seam` package and opt-in `pn-ffi --features link-wave3` dual-run parity tests (`pn_seam_dual_run_matches_rust_oracle`) covering `G11`, `FrameArena`, and `W4` 50-morph reclamation. Duplicate Rust deletion stays gated on rollback soak.
* Added `SRX_CORE_BACKEND` rollback switch (`crates/pn-ffi/src/rollback.rs`) and `pn-wave3-soak` (`500` iterations, `p99=31 us < 8,333 us`, `0` mismatches in CI).
* Completed `100,000`-iteration post-cutover `DualVerify` soak (`66da8a2`, `Measured (macOS, SRX_CORE_BACKEND=dual SRX_SN_BIN=/opt/homebrew/bin/srx-sn cargo run --release --manifest-path crates/pn-ffi/Cargo.toml --features link-wave3 --bin pn-wave3-soak -- --iters 100000)`): `1,500,000` `seam_ops`, `0` mismatches, `p99_us=34 < 8,333 us` `Target`.
* Landed `srx-sbc` and `srx-gui` shadow cutovers (`125f561`, `04086aa`); post-soak Rust oracle deletion stays gated per [wave3-oracle-retirement.md](../../design/wave3-oracle-retirement.md).
