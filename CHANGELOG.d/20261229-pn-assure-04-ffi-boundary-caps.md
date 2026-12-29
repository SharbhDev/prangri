**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `PN-ASSURE-04` boundary cap constants and fail-closed validators (`validate_bounds`, `validate_display_list_ops`, `validate_glyph_atlas_upload`, `validate_glyph_atlas_total_bytes`) in `crates/pn-ffi/src/host_abi.rs`.
* Add `check_assurance_ffi_boundary` in `crates/pn-xtask/src/gates.rs` verifying `#![forbid(unsafe_code)]` across the ten runtime crates and zero default dependencies in `pn-ffi`.
* Add integration tests in `crates/pn-ffi/tests/pn_assure_04_bounds.rs` with zero `.unwrap()` or `.expect()` calls.

### Changed

* Enforce pre-call and post-call surface, stride, display-op, `R8` glyph atlas, and accessibility payload caps across `crates/pn-ffi/src/host_abi.rs` and `crates/pn-ffi/src/kit_driver.rs`.
* Strip `PN-ASSURE-03` non-VS16 variation selectors and invisible format characters inside `crates/pn-ffi/src/os_leaf.rs`.
