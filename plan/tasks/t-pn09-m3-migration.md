<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-09c"
key = "t-pn09-m3-migration"
kind = "task"
title = "Migrate existing widgets to PaintContext and seal Band 2"
status = "todo"
priority = "p1"
epic = "e-pn09-component-architecture"
depends_on = ["t-pn09-m2-core-controls"]

[ext]
milestone = "v0.2.0"
```

# Task: Migrate Existing Widgets to PaintContext and Seal Band 2

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Todo
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Migrate all 9 existing widgets across 8 modules onto `PaintContext` and optional `AriaMirrorBuilder`.
* Move `CodeEditorWidget` caret and `ImeUnderline` into `GlyphGrid` and `TileWallboardWidget` `STALE` into `Chrome`.
* Wire `PaintContext`, `HitMap`, `PointerCapture`, `FocusScope`, `EscPrecedence`, and `DirtyReason` in `workbench.rs`.
* Pass `wave3_dual_run_parity` with zero mismatches when `SRX_SN_BIN` is present.
