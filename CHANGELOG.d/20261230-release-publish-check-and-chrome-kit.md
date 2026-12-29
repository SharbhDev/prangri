**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

- Added pure-Rust `cargo xtask release publish-check [--package-list]` in `crates/pn-xtask/src/release.rs` to verify metadata, READMEs, `publish` guards, versions, and strict 10-crate topological publish order.
- Wired `cargo xtask release publish-check` into the `plan` job of `.github/workflows/release.yml`.
- Re-exported `pn_core::chrome` minimal chrome policy types and vectors under `pn_kit::internal` in `crates/pn-kit/src/lib.rs`.
