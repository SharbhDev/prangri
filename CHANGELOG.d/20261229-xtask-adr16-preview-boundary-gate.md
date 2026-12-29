**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

- Added `check_desktop_preview_boundary` to `cargo xtask gates check` (`crates/pn-xtask/src/gates.rs`) enforcing `ADR-0016` desktop preview invariants: `#![forbid(unsafe_code)]` and zero `allow(unsafe_code)` in `pn-desktop` and `pn-kit`, headless `default = []` with optional `pn-desktop` in `pn-kit`, `publish = false` while `VERSION` is `0.0.1`, and no root `pub use pn_widgets::*;` glob export in `pn-kit`.
- Added unit test `desktop_preview_boundary_passes_repo_and_flags_violations` covering the live repository and synthetic violations across every enforced rule.
