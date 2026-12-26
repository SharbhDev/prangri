<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-e-11"
key = "e-pn11-desktop-host"
kind = "epic"
title = "Opt-In pn-ffi desktop-host Spike and Three-OS CI"
status = "in_progress"
priority = "p1"

[ext]
milestone = "v0.2.0"
wave = "Wave 4"
```

# Epic: Opt-In `pn-ffi` `desktop-host` Spike and Three-OS CI

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** In Progress
* **Standard:** ASD-STE100 Issue 9

## Scope

Deliver the CPU-first `crates/pn-ffi --features desktop-host` spike reusing `os_leaf.rs`, `SoftwareCompositor`, `FramePacer::next_deadline_us`, `GpuRecoveryController`, `UiTelemetryEvent`, `SecurityCounters`, and `SRX_GUI_BACKEND=gpui|srx-sbc|prangri`, governed by `crates/pn-ffi/deny.desktop-host.toml` and three-OS CI per [ADR-0013](../../adr/0013-desktop-host-and-staged-shulni.md) and [rust-host-shulni-exit.md](../../design/rust-host-shulni-exit.md).
