**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Graduate `pn-diff` foreground IoU (`fg_iou_ppm`) into `wave3/pn_diff/src/fg_iou.sn` (`FgIouAcc`, `FgIouReportPod`, `fg_iou_init`, `fg_iou_step`, `fg_iou_finish`, `fg_iou_passed`, and `diff_fg_iou_verify`).
* Add `wave3/pn_diff/pn_diff_cpp23_smoke.cpp` for strict C++23 header-interop verification.
* Add `SrxFgIouAcc`, `SrxFgIouReportPod`, safe `sn_diff` wrappers, ABI parity assertions, and `pn_diff_fg_iou_dual_run_matches_rust_oracle` in `crates/pn-ffi`.

### Changed

* Emit updated `wave3/pn_diff/abi/pn_diff.h` and regenerate `.srx/abi-golden.yaml`.
* Expand `wave3/pn_diff/pn_diff_harness.c` and the `wave3/pn_diff` CI block with strict C23 and C++23 UBSan checks.
