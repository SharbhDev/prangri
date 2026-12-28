**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `wave3/pn_platform/pn_platform_cpp23_smoke.cpp` for strict C++23 header-interop verification.
* Add torn-header SHM retry, stale-rollback retry, C1 CSI bracketed paste, and extended invisible-scalar parity tests in `crates/pn-ffi/tests/wave3_dual_run_parity.rs` and `wave3/pn_platform/pn_platform_harness.c`.

### Changed

* Harden `wave3/pn_platform/src/shm.sn` (`shm_reader_step`) to reject invalid mapping sizes first, retry torn generations before reading header fields, validate non-zero dimensions, and retry stale generation rollbacks.
* Harden `wave3/pn_platform/src/clipboard.sn` (`has_bracketed_paste` and `clip_quarantine_text`) to block C1 CSI bracketed-paste sequences and the full disallowed format/BiDi/tag Unicode set matching `crates/pn-platform`.
* Add strict C++23 UBSan interop checks to the `wave3/pn_platform` block in `.github/workflows/ci.yml`.
