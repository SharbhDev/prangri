**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Graduate `M2` `ActionList` roving focus and UTF-8 folded filtering into `wave3/pn_widgets/src/action_list.sn` (`ActionList32`, `ActionFilterOut32`, and `widgets_action_list_verify`).
* Add `wave3/pn_widgets/pn_widgets_cpp23_smoke.cpp` for strict C++23 header-interop verification.
* Add `SrxActionList32`, `SrxActionFilterOut32`, `SrxFoldedBuf64`, `sn_widgets` wrappers, ABI parity assertions, and `pn_widgets_action_list_dual_run_matches_rust_oracle` in `crates/pn-ffi`.

### Changed

* Emit updated `wave3/pn_widgets/abi/pn_widgets.h` and regenerate `.srx/abi-golden.yaml`.
* Expand `wave3/pn_widgets/pn_widgets_harness.c` and the `wave3/pn_widgets` CI block with strict C23 and C++23 UBSan checks.
