**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

- Added ASD-STE100 `--help` and `-h` usage output to `pn-example-rust`, `pn-tv-soak`, and `pn-w1-w5-bench`.
- Added CLI integration tests in `examples/rust/tests/starter_contract.rs` and `probes/graduation/tests/graduation_contract.rs` verifying help output, valid `--out`, hostile secret/ESC/BiDi stderr scrubbing, and invalid `--out` rejection.

### Fixed

- Hardened `write_ppm_atomic_nofollow` in `examples/rust/src/main.rs` with symlink-ancestor checks, `O_NOFOLLOW | O_NONBLOCK`, unique temp-file retry allocation, and pre-rename target re-validation.
- Scrubbed CLI stderr tokens with `scrub_k_inv_12` and `strip_unsafe_ui_chars` across `pn-example-rust`, `pn-tv-soak`, and `pn-w1-w5-bench`.
