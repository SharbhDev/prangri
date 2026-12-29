**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

- Added `[profile.dist]` to `crates/pn-desktop/Cargo.toml` matching the root workspace distribution profile.
- Added `pn-gui` build and staging for non-musl targets in `cargo xtask release dist`, honoring `CARGO_TARGET_DIR`.
- Added `pn-gui --version` and `pn-gui --headless-smoke` receipt checks for non-musl archives in `cargo xtask release smoke`.
- Added Linux desktop development library installation steps to `build-linux-x64` and `build-linux-arm64` in `.github/workflows/release.yml`.

### Changed

- Updated Homebrew formulas to install `bin/pn-gui` and test `pn-gui --version`.
- Updated Scoop manifests to expose `pn-gui.exe`.
- Kept static `linux-musl` archives without `pn-gui` because `winit` and `softbuffer` require dynamic X11 or Wayland loading.
