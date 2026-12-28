**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Graduate `PointerCapture` and `EscPrecedence` into `wave3/pn_widgets/src/input.sn` (`PointerCapturePod`, `PointerEndOut`, `esc_precedence_resolve`, and `widgets_input_verify`).
* Graduate `SplitRatioKernel` and saturating ratio nudging into `wave3/pn_widgets/src/split_ratio.sn` (`SplitRatioPod`, `split_clamp_ratio_bp`, `split_ratio_nudge_bp`, and `widgets_split_ratio_verify`).
* Add `SrxPointerCapturePod`, `SrxPointerEndOut`, `SrxSplitRatioPod`, safe `sn_widgets` wrappers, ABI parity assertions, and dual-run parity tests in `crates/pn-ffi`.

### Changed

* Emit updated `wave3/pn_widgets/abi/pn_widgets.h` and regenerate `.srx/abi-golden.yaml`.
* Expand C23 and C++23 UBSan harnesses and `.github/workflows/ci.yml` format checks for `wave3/pn_widgets`.
