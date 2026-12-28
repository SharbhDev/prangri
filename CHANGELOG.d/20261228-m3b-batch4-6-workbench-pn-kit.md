# M3B Batches 4–6 Workbench and PnKitHost Integration

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

- Wire `AlertBanner`, `SearchFilterBar`, `KpiStatCard`, `TooltipPopover`, `SplitDivider`, and `TabPanelContainer` into `WorkbenchM3bChrome` (`crates/pn-shell/src/m3b_chrome.rs`).
- Re-export `M3B_ALERT_BANNER_ID`, `M3B_SEARCH_BAR_ID`, `M3B_KPI_CARD_ID`, `M3B_TOOLTIP_ID`, `M3B_SPLIT_DIVIDER_ID`, and `M3B_TAB_PANEL_ID` from `crates/pn-shell/src/lib.rs`.
- Add `workbench_m3b_chrome_batch4_to_6_wiring_aria_and_safety_seal` and `host_renders_m3b_batch4_to_6_widgets_across_six_surfaces_with_seal`.

### Changed

- Extend `WorkbenchM3bChrome::close_popups` to close `TooltipPopover` and revert active `SplitDivider` drags on `SafetyModal` mount.
- Upgrade `crates/pn-kit/examples/sharbh_six_surface_export.rs` to mount and render Batches 4–6 widgets across all six surfaces with sealed `TooltipPopover` suppression.
