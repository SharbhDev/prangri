# Split `pn-core::morph` into Domain Modules

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Changed

* Split `crates/pn-core/src/morph.rs` into the `crates/pn-core/src/morph/` domain modules. Each file has fewer than 800 lines.
* Keep all public `pn_core::morph` paths, behavior, and tests unchanged.
