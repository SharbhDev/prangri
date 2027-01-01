**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

- Graduated the Phase-B `F5 Optical` Dual Kawase modal blur policy, scissor clip, checked quarter-res footprint, opaque scrim composite, and one-strike `ShaderFaultBreaker` control plane into pure `@no_trap` Shulni module `wave3/pn_render/src/optical.sn` (`OpticalScissorOut_t` `20 B`, `OpticalFootprintOut_t` `32 B`, `OpticalPipelineState_t` `120 B`, `OpticalPassPlanOut_t` `56 B`, `render_optical_verify`), passing `sn-verify --strict-no-trap` (`109/109` functions, `62/62` obligations).
- Updated `wave3/pn_render/abi/pn_render.h`, `.srx/abi-golden.yaml`, `pn_render_harness.c`, `pn_render_cpp23_smoke.cpp`, CI `fmt --check` steps, `specs/abi.md`, and `plan/tasks/t-pn05-migrate-layout-core.md`.
- Added safe `pn-ffi` bindings in `crates/pn-ffi/src/wave3/render_optical.rs` (keeping `render.rs < 800` lines), layout parity entries in `crates/pn-ffi/tests/abi_parity/wave3_render_layouts.rs`, bit-exact dual-run parity test `pn_render_optical_dual_run_bit_exact` in `crates/pn-ffi/tests/wave3_dual_run_parity/optical_cases.rs`, and zero-allocation `pn-wave3-soak` coverage while keeping `VERSION` at `0.0.1`.
