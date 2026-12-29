**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `PN-ASSURE-05` clean-twin and planted-positive liveness fixtures (`assurance_liveness.rs`) covering modal occlusion, focus hijack, BiDi/Tag/VS spoofing, `0x0008` extension stripping, and deterministic snapshot replay hashes.
* Wire `run_assurance_liveness_suite` into `INV-GUI-08-occlusion` inside `pn-shell` (`crates/pn-shell/src/gates.rs`) and add `check_assurance_liveness_wiring` to `cargo xtask gates check` returning `DetectorInert` on missing wiring.
* Add integration tests in `crates/pn-shell/tests/pn_assure_05_liveness.rs` and unit coverage in `crates/pn-xtask/src/gates.rs`.
