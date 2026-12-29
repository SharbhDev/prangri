# Pre-Push Hook Coverage in `pn-xtask`

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Add `cargo xtask hook pre-push`. It runs Clippy and tests for the workspace and every standalone manifest, then runs `pn-site check`.
* Change `.githooks/pre-push` to a POSIX trampoline to `cargo xtask hook pre-push`. Excluded crates, probes, examples, and `fuzz` now get Clippy before each push.
* Add `crates/pn-desktop` and `crates/pn-kit` to the `pre-commit` `cargo fmt` set.
* Fix the `chunks_exact_with_const_size` and `implicit_saturating_sub` Clippy errors in two `fuzz` targets.
* Skip `probes/graduation` tests in `pre-push` until issue #325 closes. Clippy still runs on that manifest.
