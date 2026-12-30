# Unpublished Crate Boundary for `pn-diff` and `pn-shell`

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Set `publish = false` in `crates/pn-diff/Cargo.toml` and `crates/pn-shell/Cargo.toml`. `design/usability.md` keeps these crates off crates.io.
* Added the `cargo xtask gates check` rule `check_unpublished_boundary`. The rule fails when `pn-ffi`, `pn-diff`, `pn-shell`, `pn-site`, or `pn-xtask` does not keep `publish = false`.
