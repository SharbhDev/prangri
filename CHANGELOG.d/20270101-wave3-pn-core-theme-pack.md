**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

- Graduated `ThemePackV1` (`PNT1`) wire envelope parser, `FNV-1a` 64-bit checksum, untrusted anti-spoof admission gate, and integer sRGB basis-point compositor from `crates/pn-core/src/theme_pack.rs` into pure `@no_trap` Shulni module `wave3/pn_core/src/theme_pack.sn` (`ThemePackHeaderOut_t`, `24 B`, `core_theme_pack_verify`), passing `sn-verify --strict-no-trap` (`114/114` functions, `301/301` obligations).
- Updated `wave3/pn_core/abi/pn_core.h`, `.srx/abi-golden.yaml`, `pn_core_harness.c`, `pn_core_cpp23_smoke.cpp`, CI `fmt --check` steps, `specs/abi.md`, and `plan/tasks/t-pn05-migrate-layout-core.md`.
- Added safe `pn-ffi` bindings in `crates/pn-ffi/src/wave3/core.rs`, layout parity checks, and bit-exact dual-run parity tests (`pn_core_theme_pack_dual_run_bit_exact`) covering all error variants and anti-spoof rules while keeping `VERSION` at `0.0.1`.
