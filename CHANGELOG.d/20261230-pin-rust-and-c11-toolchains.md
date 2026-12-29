# Exact Rust Pin and C11 Toolchain Records

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Changed

* Pin `rust-toolchain.toml` to Rust `1.101.0`, and pin every `dtolnay/rust-toolchain` workflow step to the same version.
* Mark every `.srx/c11-toolchains.yaml` target explicitly with `pin: "host-dev"`.

### Added

* Add `cargo xtask toolchain check`. It verifies the exact Rust pin, the workflow pins, the MSRV bound, and the C11 pin markers. CI and pre-commit run it.
* Add `cargo xtask toolchain record [--out <path>]`. It writes the actual `rustc`, `cargo`, and C11 compiler versions. CI logs the record.
* Write `TOOLCHAIN.txt` into each release bundle. `cargo xtask release smoke` requires it.
