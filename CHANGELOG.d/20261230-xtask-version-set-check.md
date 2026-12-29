# Version Bump Command in `pn-xtask`

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `cargo xtask version set <semver> [--dry-run]`. It updates `VERSION`, crate versions, path dependency versions, local lockfile entries, and doc headers in one pass.
* Add `cargo xtask version check`. It fails on any version site that disagrees with `VERSION`, and `hook pre-commit` runs it.
