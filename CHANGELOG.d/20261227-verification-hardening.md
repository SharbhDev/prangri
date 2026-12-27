**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add deterministic integer foreground-mask IoU fields (`fg_left_pixels`, `fg_right_pixels`, `fg_iou_ppm`), `PixelDiffReport::passed_with_min_fg_iou`, and `diff_surfaces_with_bg` in `pn-diff`.
* Add `SettleReport`, `WorkbenchError::FailedToSettle`, `PrangriWorkbench::is_dirty`, `settle_with`, and `settle` in `pn-shell`.
* Add `CountingAlloc` zero-allocation integration test in `crates/pn-ffi/tests/steady_state_zero_alloc.rs` (`ADR-0004`).
* Add offline two-profile `cargo xtask consumer check` in `crates/pn-xtask/src/consumer.rs` verifying SBC (`0 B` vector tiles) and full ten-crate desktop builds.

### Changed

* Reuse `PrangriWorkbench::settle` inside `gate_w1_dormant_0hz` to verify two consecutive clean `0 Hz` idle ticks.
* Run `steady_state_zero_alloc --release` and `cargo xtask consumer check` inside the `xtask-check` CI job (`.github/workflows/ci.yml`).
