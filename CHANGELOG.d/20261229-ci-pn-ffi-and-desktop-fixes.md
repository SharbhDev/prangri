**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

- Aligned `pn_assure_04_os_leaf_throttle_strips_variation_selectors` in `crates/pn-ffi/tests/pn_assure_04_bounds.rs` with `PN-ASSURE-03` `TrustedChrome` stripping of `U+FE00..=U+FE0F`.
- Installed `libxkbcommon-x11-dev` in Linux desktop jobs in `.github/workflows/ci.yml` and `.github/workflows/release.yml` so `xkbcommon-dl` loads `libxkbcommon-x11.so`.
- Switched the non-Linux `pn-desktop` CI step to `shell: bash` with `${RUNNER_TEMP}` receipt paths and `trap` cleanup for Windows runners.
- Asserted `libxkbcommon-x11-dev` presence in `release_workflow_pins_shas_and_native_matrix` (`crates/pn-xtask/src/release.rs`).
