**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

- Added the opt-in `scripted-input` feature to `pn-desktop` and `pn-kit`. The feature uses `enigo` (`MIT`) to post real OS pointer and key events (`#301`).
- Added `pn_desktop::inject` with `OsInputInjector`, `window_to_screen`, and `validate_injection_text`.
- Added `LiveWindow::inject_os_click`, `LiveWindow::inject_os_ascii`, `PnWindow::inject_os_click`, `PnWindow::inject_os_ascii`, and `PnWindow::hello_layout`.
- Added the `--scripted-input` mode to `hello_world`. The mode clicks `Hello`, clicks the `TextField`, types `hi`, and checks the widget state and the frame digest.
- Added a CI step on Linux (`Xvfb`), macOS, and Windows that runs the scripted mode and checks for OS-sourced events in the `pn.first-hour.v1` receipt.

### Changed

- Changed `PnWindow::dimensions` to return the live surface size when a live window is open.
