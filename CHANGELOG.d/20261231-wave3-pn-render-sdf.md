**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

- Graduated deterministic integer half-pixel SDF anti-aliasing, rounded shadow coverage, and single-pass non-overlapping fill+border pixel blending from `crates/pn-render/src/sdf.rs` into pure `@no_trap` Shulni module `wave3/pn_render/src/sdf.sn` (`SdfRectPod_t` `16 B`, `SdfInsetOut_t` `20 B`, `SdfBlendOut_t` `8 B`, `render_sdf_verify`), passing `sn-verify --strict-no-trap` (`54/54` functions, `48/48` obligations).
- Updated `wave3/pn_render/abi/pn_render.h`, `.srx/abi-golden.yaml`, `pn_render_harness.c`, `pn_render_cpp23_smoke.cpp`, CI `fmt --check` steps, `specs/abi.md`, and `plan/tasks/t-pn05-migrate-layout-core.md`.
- Added safe `pn-ffi` bindings in `crates/pn-ffi/src/wave3/render.rs`, layout parity checks, and bit-exact dual-run parity tests (`pn_render_sdf_dual_run_bit_exact`) while keeping `VERSION` at `0.0.1`.
