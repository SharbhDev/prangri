**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

- Bound `pn-tv-soak` and `pn-w1-w5-bench` OS arguments via `env::args_os`, reject duplicate flags, trailing help args, and signed integers.
- Route graduation CLI error sanitization through `pn_core::sanitize_bounded_ui_text` to block ANSI/C1 and `K-INV-12` bypasses.
