# M3B Batch 6 Controls and Composites

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

- Add `SplitDivider` (`controls.split_divider`, `A11yRole::Splitter`) wrapping `SplitRatioKernel` with keyboard steps and drag preview rollback.
- Add `TabPanelContainer` (`composites.tab_panel`, `A11yRole::TabPanel`) binding `TabItem` headers to a `VirtualViewport` body.
- Add `StepperWizard` (`composites.stepper_wizard`), `SearchFilterBar` (`composites.search_filter_bar`), and `EmptyStateCard` (`composites.empty_state_card`).
- Add `m3b_batch6_suite.rs`, `hostile_m3b_batch6_widgets_enforce_bounds_and_sanitization`, and showcase scene `desktop-m3b-batch6`.

### Changed

- Expand `WIDGET_CATALOG` from `43` to `48` entries (`30` `M3B` widgets) and update `pn-kit`, `pn-xtask`, and `.srx/gates.yaml`.
