**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add optional `window` feature to `crates/pn-kit/Cargo.toml` backed by `pn-desktop` and export `PnWindow` with `open`, `poll`, `present`, `close_requested`, and symlink-safe `write_receipt` (`pn.first-hour.v1`).
* Add `crates/pn-kit/src/button_bar.rs` wrapping horizontal `pn_widgets::ActionList` so callers construct `ButtonBar` using only closed `0.x` exports.
* Add `KitError::WindowFeatureDisabled`, `KitError::WindowFailed`, `PnKitHost::check_window_feature`, and `crates/pn-kit/tests/window_contract.rs`.

### Changed

* Remove `pub use pn_widgets::*;` and non-allowlist root exports from `crates/pn-kit/src/lib.rs`, keeping internal SPI exports under `#[doc(hidden)] pub mod internal`.
* Update `pn-ffi`, `sharbh_six_surface_export`, `crates/pn-xtask/src/consumer.rs`, and `.github/workflows/ci.yml` to enforce headless default `pn-kit` and test `--features window` on three OSes.
