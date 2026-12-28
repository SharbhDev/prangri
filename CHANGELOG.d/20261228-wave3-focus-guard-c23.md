**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Graduate `LocalEditGuard` validation into `wave3/pn_core/src/a11y_guard.sn` (`LocalEditGuardPod`, `validate_local_edit`, and `core_a11y_guard_verify`).
* Graduate six-surface `FocusModality` ring policy into `wave3/pn_widgets/src/focus.sn` (`focus_ring_visible` and `widgets_focus_verify`).
* Add `SrxLocalEditGuardPod`, safe `sn_core` and `sn_widgets` wrappers, ABI parity assertions, and exhaustive dual-run parity tests (`640` guard states and `3,456` focus states) in `crates/pn-ffi`.

### Changed

* Emit updated `wave3/pn_core/abi/pn_core.h` and `wave3/pn_widgets/abi/pn_widgets.h`, and regenerate `.srx/abi-golden.yaml`.
* Expand C23 and C++23 UBSan harnesses and `.github/workflows/ci.yml` format checks for both Wave 3 packages.
