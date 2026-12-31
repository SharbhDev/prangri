**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

- Added bounded UTF-8 `args_os` collection, full ANSI escape stripping, and K-INV-12 secret scrubbing across `pn-ffi-bench`, `pn-wave3-soak`, `srx-sbc-kms`, and `srx-sbc-supervise`.
- Added strict `--help` and unknown-argument validation with unit tests to `pn-ffi-bench` and rejected extra arguments with `--help` in `srx-sbc-supervise`.
