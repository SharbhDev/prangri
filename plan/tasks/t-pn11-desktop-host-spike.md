<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-11b"
key = "t-pn11-desktop-host-spike"
kind = "task"
title = "Implement concrete DesktopHost spike, SRX_GUI_BACKEND, and contract tests"
status = "done"
priority = "p1"
epic = "e-pn11-desktop-host"
depends_on = ["t-pn11-deny-and-manifest"]

[ext]
milestone = "v0.2.0"
```

# Task: Concrete `DesktopHost` Spike, `SRX_GUI_BACKEND`, and Contract Tests

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Done
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Implement `crates/pn-ffi/src/desktop_host/` wrapping `os_leaf.rs`, `SoftwareCompositor` + `softbuffer`, `FramePacer::next_deadline_us`, `GpuRecoveryController`, local `parley` + `swash` shaping, and `accesskit_winit`.
* Extend `crates/pn-ffi/src/rollback.rs` with `SRX_GUI_BACKEND=gpui|srx-sbc|prangri`.
* Add `examples/srx_gui_desktop.rs` (`--headless-smoke`) and `tests/desktop_host_contract.rs`.
