**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

- Added ASD-STE100 `--help` and `-h` usage output to `pn-gui` (`crates/pn-desktop/src/bin/pn_gui.rs`) and `hello_world` (`crates/pn-kit/examples/hello_world.rs`).
- Added `crates/pn-desktop/tests/pn_gui_cli.rs` covering `--version`, `--help`, `-h`, headless smoke receipts, secret and unsafe-character scrubbing, invalid argument rejection, and symlink receipt rejection.

### Fixed

- Bounded `--auto-close-ms` to `0..=600000` and rejected empty, leading-dash, or unsafe `--receipt` paths in both `pn-gui` and `hello_world`.
- Scrubbed CLI stdout and stderr tokens with `scrub_k_inv_12` and `strip_unsafe_ui_chars` in `pn-gui`, and restricted echoed unknown flags in `hello_world` to bounded ASCII `[A-Za-z0-9._-]`.
