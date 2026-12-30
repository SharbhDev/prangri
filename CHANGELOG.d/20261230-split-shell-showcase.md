# Split `pn-shell` Showcase Into Domain Modules

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Changed

* Split `crates/pn-shell/src/showcase.rs` into the `showcase/` module directory by domain. Each file has less than 800 lines.
* Moved the `VER-SURF-68-component-catalog-showcase` evidence path in `.srx/gates.yaml` to `showcase/mod.rs`.
* Kept all public paths, golden hashes, behavior, and tests unchanged.
