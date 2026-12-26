<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-11a"
key = "t-pn11-deny-and-manifest"
kind = "task"
title = "Add scoped deny policies, NOTICE attributions, and desktop-host feature"
status = "in_progress"
priority = "p1"
epic = "e-pn11-desktop-host"
depends_on = ["t-pn04-pn-ffi-leaf"]

[ext]
milestone = "v0.2.0"
```

# Task: Scoped `deny.toml` Policies, `NOTICE`, and `desktop-host` Manifest

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** In Progress
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Add `crates/pn-ffi/deny.default.toml` (`all-features = false`, `no-default-features = true`) and `crates/pn-ffi/deny.desktop-host.toml` (`features = ["desktop-host"]`, `Unicode-3.0`, `Zlib`, `zbus` behind `wrappers = ["accesskit_unix"]`).
* Record `Unicode-3.0` and `Zlib` attributions in `NOTICE`.
* Set `publish = false` and add optional `desktop-host` dependencies in `crates/pn-ffi/Cargo.toml` while keeping default `pn-ffi` zero-dependency.
