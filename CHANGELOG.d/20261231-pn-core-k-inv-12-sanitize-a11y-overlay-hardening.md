# Harden `pn-core` `K-INV-12` Scrubbing, Sanitization, A11y, and Overlay Restore

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Redact case-insensitive PEM blocks, chained `Bearer` headers, `SRX-PQC-*`, and vendor secret prefixes in `crates/pn-core/src/telemetry.rs`.
* Strip ANSI and C1 escapes without hiding OSC, DCS, or APC bodies in `sanitize_bounded_ui_text`.
* Route `a11y` text sanitizers through `sanitize_bounded_ui_text_impl` and filter zero restore targets in `OverlayDispatcher`.
