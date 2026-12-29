**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Set `Cache-Control: public, max-age=31536000, immutable` on `/assets/site.*`, `/assets/themes.*`, `/assets/nx.*`, and `/assets/flagship.*` in `crates/pn-site/src/core/edge.rs` so content-hashed CSS assets serve immutable headers from `_headers`.
