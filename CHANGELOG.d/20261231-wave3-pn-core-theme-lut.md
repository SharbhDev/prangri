**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

- Graduated fixed-point `Q16.16` APCA-W3 and Machado OKLab LUTs (`3,660 B` ROM) from `crates/pn-core/src/theme_lut.rs` into `wave3/pn_core/src/theme.sn` (`OklabQ16Pod_t`, `16 B`, `core_theme_lut_verify`), passing `sn-verify --strict-no-trap` (`104/104` functions, `261/261` obligations).
- Updated `wave3/pn_core/abi/pn_core.h`, `.srx/abi-golden.yaml`, `pn_core_harness.c`, `pn_core_cpp23_smoke.cpp`, CI `fmt --check` steps, `specs/abi.md`, and `plan/tasks/t-pn05-migrate-layout-core.md`.
- Added safe `pn-ffi` bindings in `crates/pn-ffi/src/wave3/core.rs` and bit-exact dual-run parity tests (`pn_core_theme_lut_dual_run_bit_exact`) across `PRANGRI_DARK`, `PRANGRI_LIGHT`, all `24` `pn_sbc::ALL_THEMES` swatch pairs, and boundary colors while keeping `VERSION` at `0.0.1`.
