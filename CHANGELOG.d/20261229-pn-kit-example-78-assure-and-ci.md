**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Changed

- Updated `sharbh_six_surface_export` to remove stale `68/68` text, showcase Batch 11 and Batch 12 widgets, exercise `PN-ASSURE-01/02` and `render_bento`, and verify teardown reclamation.
- Added `cargo run --manifest-path crates/pn-kit/Cargo.toml --example sharbh_six_surface_export` to `.github/workflows/ci.yml` so CI executes the single-crate six-surface export example on every run.
