# `pn-site` Verifier, Raw HTML, and SVG Hardening

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Hardened flagship, island, and arcade `<script>` verifiers against event-handler smuggling, external URLs, duplicate attributes, and substring spoofing (`Fixes #294`).
* Blocked protocol-relative URLs, leading-whitespace schemes, and external `srcset` candidates in `check_external_assets`.
* Rejected path traversal, backslashes, protocol-relative paths, and symlinked targets or ancestors in `check_internal_links` and `check_img_dimensions`.
* Applied quote-aware tag bounds across `sanitize_raw_html_line`, `sanitize_inline_hero_line`, and `extract_svg_attr` so multi-tag smuggled lines fail closed.
* Aligned `is_control_or_invisible` and `is_extended_invisible` with all eight `PN-ASSURE-03` Unicode `Cf` invisible-format ranges.
