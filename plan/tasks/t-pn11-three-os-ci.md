<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-11c"
key = "t-pn11-three-os-ci"
kind = "task"
title = "Isolate default pn-ffi deny check and add three-OS desktop-host CI"
status = "done"
priority = "p1"
epic = "e-pn11-desktop-host"
depends_on = ["t-pn11-desktop-host-spike"]

[ext]
milestone = "v0.2.0"
```

# Task: Default `pn-ffi` Deny Isolation and Three-OS `desktop-host` CI

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Done
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Point the root `cargo-deny` job for `pn-ffi` at `crates/pn-ffi/deny.default.toml`.
* Add `pn-ffi-desktop-host` matrix job (`ubuntu-latest`, `macos-latest`, `windows-latest`) running `cargo deny`, `cargo fmt`, `cargo clippy`, `cargo test`, `--headless-smoke`, `cargo tree -e normal -i zbus`, and `ldd` / `otool -L` / `dumpbin /dependents` checks.
