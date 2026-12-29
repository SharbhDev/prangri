**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

- Added imperative `LiveWindow` (`open`, `poll`, `present`, `close_requested`, `dimensions`) and `DesktopHost::frame_fnv1a64` to `crates/pn-desktop` using `winit` pump events and `softbuffer`.
- Added pure-Rust `pn.first-hour.v1` receipt module (`FirstHourReceipt`, `FirstHourArtifact`, `FirstHourInput`, `FirstHourErrorClass`) rejecting `status = "ok"` for headless smoke runs and symlink targets.
- Added `button_bar_focus_then_pointer_down_emits_activated` unit test in `crates/pn-widgets` and receipt/digest contract tests in `crates/pn-desktop`.
