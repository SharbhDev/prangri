# M3B Batches 7-8 Workbench and Kit Integration

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

- Wire `DrawerSheet`, `TerminalPane`, `NotificationCenter`, `MetricBarChart`, `HotkeyRecorder`, and `KanbanBoard` into `WorkbenchM3bChrome` (`16` to `22` controls) and export their `M3B_*` widget IDs from `pn-shell`.
- Add `workbench_m3b_chrome_batch7_to_8_wiring_aria_short_circuit_and_safety_seal` in `crates/pn-shell/tests/shell_contract.rs`.
- Add `host_renders_m3b_batch7_to_8_widgets_across_six_surfaces_with_seal` in `crates/pn-kit/src/session.rs`.

### Changed

- Update `sharbh_six_surface_export` to render `TerminalPane`, `NotificationCenter`, `MetricBarChart`, and sealed `DrawerSheet` with `58/58` catalog labels.
- Update `WorkbenchM3bChrome::demo` labels from `48/48` to `58/58` and close `drawer_sheet` and active `hotkey_recorder` capture inside `close_popups()`.
