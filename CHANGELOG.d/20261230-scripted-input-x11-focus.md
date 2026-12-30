**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

- Fixed the Linux `--scripted-input` failure `PN-FH-ASCII-TIMEOUT` under `Xvfb` (`#301`). `Xvfb` runs without a window manager, so the X input focus stayed `PointerRoot`. `winit` then dropped key events because it never got `XI_FocusIn`.
- Added `pn_desktop::inject::ensure_keyboard_focus` and `x11_window_id`. Before it types, `LiveWindow::inject_os_ascii` gives an unfocused X11 window the input focus through the safe `x11rb` API.

### Changed

- Moved the scripted OS input steps to the end of the `pn-ffi-desktop-host` CI job. An input failure no longer skips the other checks in that job.
