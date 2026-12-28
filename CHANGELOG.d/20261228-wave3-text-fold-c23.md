**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Graduate `pn-core::text_fold` into `wave3/pn_core/src/text_fold.sn` with `TextFoldOut` (`16 B` POD), `text_fold_is_combining`, `text_fold_scalar`, and `core_text_fold_verify`.
* Add `wave3/pn_core/pn_core_cpp23_smoke.cpp` for strict C++23 header-interop verification.
* Add `SrxTextFoldOut`, `sn_core` wrappers, ABI parity assertions, and an exhaustive `63,488`-scalar BMP dual-run parity test in `crates/pn-ffi`.

### Changed

* Emit updated `wave3/pn_core/abi/pn_core.h` and regenerate `.srx/abi-golden.yaml`.
* Upgrade `wave3/pn_core/pn_core_harness.c`, the `wave3/pn_core` CI block, and `crates/pn-ffi/build.rs` to strict C23 (`clang -std=c23`) and C++23 (`clang++ -std=c++23`).
