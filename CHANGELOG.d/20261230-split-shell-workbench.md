# Split `pn-shell` Workbench Into Domain Modules

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Changed

* Split `crates/pn-shell/src/workbench.rs` into the `workbench/` module directory by domain. Each file has less than 800 lines.
* Kept all public paths, behavior, and tests unchanged.
