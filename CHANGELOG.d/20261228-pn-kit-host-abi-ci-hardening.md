# Changelog Fragment: `pn-kit` and `pn-ffi` Stage B Hardening and CI Gates

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Validate pointer alignment and the 8-byte `PnVtableHeader` before copying `PnOsLeafVtableV1` in `validate_vtable_ptr`.
* Add unit tests that reject truncated vtable headers and misaligned pointers without out-of-bounds reads.

### Added

* Add `cargo xtask theme compile` and `cargo xtask theme verify` smoke checks to CI.
* Add Miri coverage for `pn-kit` and `pn-ffi` (`native-fonts,surface-leaves`).
