**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

- Added shared `ThemeGallery` and `GalleryPreset` (`dark`, `light`, `cvd-dark`, `cvd-light`) in `crates/pn-desktop/src/gallery.rs`, re-exported under `pn_kit::internal` with `#[cfg(feature = "window")]` while preserving the closed `0.x` crate root (`ADR-0016`).
- Added `--gallery` and `--theme <preset>` modes to `pn-gui` (`crates/pn-desktop/src/bin/pn_gui.rs`) with CLI validation and integration tests in `crates/pn-desktop/tests/pn_gui_cli.rs`.
- Added `crates/pn-kit/examples/theme_gallery.rs` and updated `learn/cookbook-pn-kit.md` with theme gallery commands while keeping `VERSION` at `0.0.1`.
