**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

- Added closed-`0.x` `crates/pn-kit/examples/hello_world.rs` (`required-features = ["window"]`) opening `Prangri Hello` with `ButtonBar` `Hello`, `TextField`, and `./pn-first-hour.json` (`t-pn14-hello-world-receipt`).
- Added packaged `pn-gui` binary (`crates/pn-desktop/src/bin/pn_gui.rs`) using `LiveWindow` and `FirstHourReceipt`.
- Added `crates/pn-kit/deny.default.toml` and `crates/pn-kit/deny.window.toml` and wired live Xvfb and headless smoke checks into `.github/workflows/ci.yml`.
- Documented `cargo add pn-kit --features window --vers <alpha>` in `learn/cookbook-pn-kit.md` and added five `pn.first-hour.v1` error-class cards to `learn/troubleshooting.md`.

### Changed

- Wired `pn_desktop::LiveWindow` (`open_live`) and `present_hello` into `PnWindow`, using `FirstHourReceipt::host_os()` for receipt OS names.
- Marked `t-pn14-hello-world-receipt` and `e-pn14-desktop-preview` as `done` and synced `plan/README.md`.
