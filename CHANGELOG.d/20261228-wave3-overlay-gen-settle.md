**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `overlay_mount_generation` and `OverlayErr::GenerationOverflow` (`3u`) to `wave3/pn_core` (`pn_core.h`) and expose `sn_core::overlay_mount_generation` in `crates/pn-ffi`.
* Add `SettleOut` (`24` bytes POD) and two-tick `0 Hz` `workbench_settle` to `wave3/pn_shell` (`pn_shell.h`), register `srx_workbench__SettleOut_t` in `abi_parity.rs`, and expose `sn_shell::workbench_settle` in `crates/pn-ffi`.
* Add C23 and C++23 UBSan harness checks plus `wave3_dual_run_parity` tests for monotonic overlay mount generations, `GenerationOverflow` fail-closed behavior, and `workbench_settle`.

### Fixed

* Pre-increment `next_order` in `wave3/pn_core` `overlay_push` so every mounted overlay has generation `>= 1` (`0` means unmounted) and `u64::MAX` exhaustion fails closed with `GenerationOverflow`, matching `crates/pn-core/src/overlay.rs`.
