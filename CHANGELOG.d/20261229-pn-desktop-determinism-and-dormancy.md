**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Guarded `DesktopHost::next_wait_deadline_us` against clock skew and switched `submit_and_blit` to checked multiplication in `crates/pn-desktop/src/lib.rs`.
* Trimmed receipt tokens with `unknown` and `PN-FH-UNKNOWN` fallbacks, exported `MAX_RECEIPT_TOKEN_BYTES`, and escaped `U+2028`/`U+2029` in `crates/pn-desktop/src/receipt.rs`.
* Measured `ShapedRunCache` layouts with the quantized font size so cache hits stay deterministic across call orders.
* Used `host.clear_argb()`, checked `Instant::checked_add`, trimmed window titles, and committed `LiveWindow` hit maps only after present succeeds.
