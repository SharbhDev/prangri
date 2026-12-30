# Wave 3 FFI Module Split

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Changed

* Split `crates/pn-ffi/src/wave3.rs` into the `wave3/` module directory with one file for each Wave 3 package. Public paths, `#[repr(C)]` layouts, C11 imports, and feature gates do not change.
