<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-05c"
key = "t-pn05-migrate-widgets"
kind = "task"
title = "Migrate pn-widgets into .sn and retire Rust duplicates"
status = "in_progress"
priority = "p1"
epic = "e-pn05-sn-core-migration"
depends_on = ["t-pn05-migrate-layout-core"]

[ext]
milestone = "v0.3.0"
```

# Task: Migrate pn-widgets into Shulni and Retire Duplicates

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** In Progress
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Port `VirtualViewport`, `CodeEditor`, `UnifiedDiff`, `CommandPalette`, `SafetyCapsuleCard`, and `TileWallboard` with bit-exact `pn-diff` frame parity, then remove duplicate Rust logic.

## Progress

* Landed `6/6` widgets in `wave3/pn_widgets` (`VirtualViewport128`, `UnifiedDiff64`, `Palette32`, `SafetyCapsuleState`, `TileWallboard`, and `CodeEditor128`) linked in `crates/pn-ffi --features link-wave3`.
* Verified `wave3/pn_widgets` by `pn-wave3-soak` (`500` iterations, `19,500` widget ops, `8,000` layout ops, `0` mismatches, `p99_us=337 < 8,333`), bit-exact `wave3_widgets_pn_diff_frame_parity` (`0` differing pixels via `pn-diff`), and `wasm32` emit (`34,339 B` raw / `11,798 B` gzip).
* Completed `100,000`-iteration post-cutover `DualVerify` soak (`66da8a2`, `Measured (macOS, SRX_CORE_BACKEND=dual SRX_SN_BIN=/opt/homebrew/bin/srx-sn cargo run --release --manifest-path crates/pn-ffi/Cargo.toml --features link-wave3 --bin pn-wave3-soak -- --iters 100000)`): `3,900,000` `widget_ops`, `1,600,000` `layout_ops`, `0` mismatches, `p99_us=34 < 8,333 us` `Target`.
* Landed `srx-sbc` and `srx-gui` shadow cutovers (`125f561`, `04086aa`); duplicate Rust widget deletion stays gated on shadow soak per [wave3-oracle-retirement.md](../../design/wave3-oracle-retirement.md).
