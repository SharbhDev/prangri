# Split of the `pn-kit` Host Session

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Changed

* Split `crates/pn-kit/src/session.rs` into the `crates/pn-kit/src/session/` module directory by domain.
* Grouped the session tests by domain under `crates/pn-kit/src/session/tests/`.
* Kept behavior, public paths, and the test count unchanged.
