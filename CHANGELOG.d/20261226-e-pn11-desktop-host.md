**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `adr/0013-desktop-host-and-staged-shulni.md` (`ADR-0013`) and backlog epic `e-pn11-desktop-host` with features `PN-F-038` and `PN-F-039`.
* Add `crates/pn-ffi/deny.default.toml`, `crates/pn-ffi/deny.desktop-host.toml`, and `NOTICE` notices for optional transitive `Unicode-3.0` and `Zlib` crates.
* Add opt-in `desktop-host` feature (`publish = false`) and concrete zero-`unsafe` `DesktopHost` spike inside `crates/pn-ffi/src/desktop_host/` wrapping `os_leaf.rs`, `SoftwareCompositor` + `softbuffer`, `FramePacer::next_deadline_us`, `GpuRecoveryController`, local `parley` + `swash` shaping, and `accesskit_winit`.
* Add `SRX_GUI_BACKEND` (`GuiBackend`) and `record_backend_provenance` in `crates/pn-ffi/src/rollback.rs`, `examples/srx_gui_desktop.rs` (`--headless-smoke`), and `tests/desktop_host_contract.rs`.
* Add three-OS `pn-ffi-desktop-host` matrix job (`ubuntu-latest`, `macos-latest`, `windows-latest`) in `.github/workflows/ci.yml` checking `cargo deny`, `cargo tree -i zbus`, `ldd`, `otool -L`, and `dumpbin /dependents`.

### Changed

* Amend `adr/0001-toolkit.md` (proactive `desktop-host` spike and `Apache-2.0` wording) and `adr/0007-airgap-proximity.md` (non-BLE `zbus` scoped to `wrappers = ["accesskit_unix", "atspi-common", "atspi-proxies"]` inside `desktop-host`).
* Point the root `cargo-deny` job for `pn-ffi` at `crates/pn-ffi/deny.default.toml`.
* Update `.agents/rules/prangri.md` and re-render `AGENTS.md`, `GEMINI.md`, and Core 6 rule files.
