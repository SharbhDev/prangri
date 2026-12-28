**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Advance `GlyphAtlas` epoch inside `CachedGlyphProvider::rasterize_into` so boxed providers execute true LRU eviction across pages `1..=3`.
* Reject oversized, untrimmed, dot-only, trailing-dot, colon-bearing, and empty-stem `FileDropZone` filenames before truncation or sanitization, and restrict allowlist entries to ASCII alphanumeric, `_`, and `-`.
* Sanitize `MarkdownViewer` lines with `scrub_k_inv_12` and `strip_unsafe_ui_chars` before code-fence and block classification.
