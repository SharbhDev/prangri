**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `PaintContext::is_safety_sealed` and `VirtualViewport::emit_scrollbar_with_context`.
* Add `paint_with_context` with optional `AriaMirrorBuilder` and `HitMap` registration across all 9 existing widgets (`CodeEditorWidget`, `UnifiedDiffWidget`, `CommandPaletteWidget`, `SafetyCapsuleCard`, `TileWallboardWidget`, `PlanChecklistWidget`, `ThreadTimelineWidget`, `AmbientUsageBadge`, `FidelityControlWidget`).
* Re-export all 9 migrated widgets from `pn_widgets::composites`.
* Add `crates/pn-widgets/tests/migration_suite.rs` verifying single-frame `PaintContext` composition and sealed Band 2 behavior.
* Add `hit_map`, `pointer_capture`, `focus_scope`, `last_aria_snapshot`, and `allow_modal_confirm` on `PrangriWorkbench`.

### Changed

* Move `CodeEditorWidget` caret and `DisplayOp::ImeUnderline` (plus `workbench.rs` `ImeUnderline`) from `RenderBand::Overlay` into `RenderBand::GlyphGrid`.
* Move `TileWallboardWidget` `STALE` `GlyphSlab` from `RenderBand::Overlay` into `RenderBand::Chrome`, pushing `"STALE"` once per frame.
* Wire `PaintContext`, `OverlayPaintToken`, `HitMap`, `PointerCapture`, `FocusScope`, `EscPrecedence`, and `DirtyReason` inside `crates/pn-shell/src/workbench.rs`.
* Sync `crates/pn-ffi/tests/wave3_dual_run_parity.rs` to match moved `Chrome` and `GlyphGrid` bands.
* Mark `t-pn09-m3-migration` done.
