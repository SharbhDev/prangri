**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

- Bound `srx-gui` OS argument count, byte length, and UTF-8 decoding via `env::args_os` before allocation.
- Route `srx-gui` error sanitization through `pn_core::sanitize_bounded_ui_text` to strip ANSI/C1 sequences and block `K-INV-12` bypasses.
