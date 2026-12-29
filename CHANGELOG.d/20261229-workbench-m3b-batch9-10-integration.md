# Workbench M3B Batches 9–10 Integration

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

- Wire `CommandBar`, `AvatarBadge`, `MeterGauge`, `MarkdownViewer`, `FileDropZone`, and `TimelineFeed` into `WorkbenchM3bChrome` (`28` controls) with spaced IDs (`7100..=7600`).
- Add `workbench_m3b_chrome_batch9_to_10_wiring_aria_and_safety_seal` in `crates/pn-shell/tests/shell_contract.rs`.
- Add `host_renders_m3b_batch9_to_10_widgets_across_six_surfaces_with_seal` in `crates/pn-kit/src/session.rs` and expand `sharbh_six_surface_export`.

### Changed

- Update `WorkbenchM3bChrome::demo` catalog labels to `68/68` and reset `last_markdown_rect` and `last_timeline_rect` at each `paint` call.
- Expand `workbench_m3b_chrome_emits_strictly_unique_aria_ids_with_all_popups_open` to assert all six new widget IDs appear uniquely.
