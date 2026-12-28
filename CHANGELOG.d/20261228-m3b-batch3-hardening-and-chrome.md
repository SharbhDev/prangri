**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `hostile_m3b_batch3_widgets_enforce_bounds_sanitization_and_seal` to `crates/pn-ffi/tests/hostile_input_fuzz_smoke.rs` covering over-cap inputs, extreme rectangles, sanitizer invariants, and Band 2 sealing.
* Add `batch3_widgets_harden_extreme_bounds_overflow_shortcuts_and_o1_ring` to `crates/pn-widgets/tests/m3b_batch3_suite.rs`.
* Add `workbench_m3b_chrome_batch2_batch3_popups_close_on_safety_modal` to `crates/pn-shell/tests/shell_contract.rs`.

### Fixed

* Guard zero-width `GlyphSlab` emission across `NumericStepper`, `ChipGroup`, `ContextMenu`, `LogStreamViewer`, and `ShortcutHelpSheet` when bounds are narrow.
* Fix `ChipGroup` `cursor_x` overflow stall, negative availability cast, and double spaces on empty sanitized chip labels.
* Fix `ContextMenu` `u32::MAX` `menu_rect` clamping, inverted separator `HairlineRule` width guard, and empty sanitized shortcut `"()"` output.
* Maintain `LogStreamViewer` `filtered_count` in O(1) on ring push/eviction, cap painted rows at `256`, clamp short-height glyph slabs, and guard scrollbar dimensions.

### Changed

* Extend `WorkbenchM3bChrome` (`crates/pn-shell/src/m3b_chrome.rs`) with `BreadcrumbTrail`, `ProgressMeter`, `LogStreamViewer`, `ContextMenu`, `ShortcutHelpSheet`, and `close_popups()`.
* Re-export `M3B_BREADCRUMB_ID`, `M3B_PROGRESS_ID`, `M3B_LOG_STREAM_ID`, `M3B_CONTEXT_MENU_ID`, and `M3B_SHORTCUT_SHEET_ID` from `crates/pn-shell/src/lib.rs`.
* Call `chrome.close_popups()` on `OverlayLayer::SafetyModal` mount inside `PrangriWorkbench::open_overlay`.
