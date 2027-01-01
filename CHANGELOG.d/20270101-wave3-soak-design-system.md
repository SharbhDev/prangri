**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

- Wired `wave3/pn_core/src/theme.sn`, `wave3/pn_core/src/theme_pack.sn`, and `wave3/pn_render/src/sdf.sn` into `pn-wave3-soak` with zero heap allocation in the timed loop and verified `5,000` `SRX_CORE_BACKEND=dual` iterations (`265,000` `core_ops`, `85,000` `render_ops`, `0` mismatches, `p99_us=202 < 8,333 us`).
- Split `pn_core_theme_lut_dual_run_bit_exact` and `pn_core_theme_pack_dual_run_bit_exact` out of `seam_core_widgets_cases.rs` into `crates/pn-ffi/tests/wave3_dual_run_parity/theme_cases.rs` so both files stay below the `800`-line ceiling.
- Recorded the measured soak receipt in `plan/tasks/t-pn05-migrate-layout-core.md` while keeping `VERSION` at `0.0.1`.
