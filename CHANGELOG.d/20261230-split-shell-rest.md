# Split `pn-shell` Gates, M3B Chrome, and Replay Modules

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Changed

* Split `crates/pn-shell/src/gates.rs`, `m3b_chrome.rs`, and `replay.rs` into module directories by domain. Each file has less than 800 lines.
* Moved the gate evidence paths in `.srx/gates.yaml` to `gates/mod.rs`.
* Changed `cargo xtask gates check` to read `gates/mod.rs` and `gates/platform.rs`.
* Kept all public paths, behavior, test names, and test count unchanged.
