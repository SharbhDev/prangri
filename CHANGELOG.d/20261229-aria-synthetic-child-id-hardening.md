# Synthetic ARIA Child ID Hardening

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

- Add `synthetic_aria_child_id(parent_id: u64, slot: u16) -> u64` in `pn_widgets::primitives` to generate collision-free child IDs disjoint from sequential host `WidgetId`s.
- Add `synthetic_aria_child_id_is_disjoint_injective_and_handles_extremes` in `crates/pn-widgets/tests/primitives_suite.rs`.
- Add `workbench_m3b_chrome_emits_strictly_unique_aria_ids_with_all_popups_open` in `crates/pn-shell/tests/shell_contract.rs`.

### Fixed

- Migrate 13 `pn-widgets` controls and composites (`search_bar`, `tab_panel`, `empty_state`, `wizard`, `drawer_sheet`, `notification_center`, `bar_chart`, `kanban`, `calendar`, `color_swatch`, `pagination`, `select`, `dialog_sheet`) to `synthetic_aria_child_id`.
- Enforce strict ARIA node ID uniqueness inside `showcase.rs::finish_scene` and verify `WidgetId(u64::MAX)` uniqueness in `hostile_m3b_batch8_widgets_enforce_bounds_and_sanitization`.
