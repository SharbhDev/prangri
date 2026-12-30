# Split `pn-render` Optical, Cell Backend, and Glyph Atlas Modules

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Changed

* Split `crates/pn-render/src/optical.rs`, `cell_backend.rs`, and `glyph_atlas.rs` into module directories by domain. Each file has less than 800 lines.
* Kept all public paths, behavior, test names, and test count unchanged.
