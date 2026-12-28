**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `crates/pn-shell/src/m3b_chrome.rs` bundling `TreeView`, `StatusToastBar`, `ThemeCvdPicker`, `SelectControl`, and `ToggleControl` for `PrangriWorkbench`.
* Add `set_m3b_chrome`, `m3b_chrome`, `m3b_chrome_mut`, `next_m3b_deadline_ms`, `prune_m3b_toasts`, and `dispatch_m3b_event` on `PrangriWorkbench`.
* Add `--m3b-chrome` flag to `srx-gui preview-ppm` and update `ref_catalog.rs` and `.srx/reference-facts.yaml`.
* Add `workbench_m3b_chrome_preserves_0hz_idle_theme_sync_and_safety_seal` and `srx_gui_cli_preview_ppm_m3b_chrome_exits_zero` tests in `shell_contract.rs`.

### Changed

* Close `backend_select` popups and collapse toast cards when a Band 2 `SafetyModal` mounts in `PrangriWorkbench`.
