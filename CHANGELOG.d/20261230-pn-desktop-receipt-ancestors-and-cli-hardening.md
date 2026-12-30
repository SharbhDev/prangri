# Harden `pn-desktop` Receipt Ancestors and `pn-gui` CLI Bounds

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Check all receipt ancestor directories before temp creation and rename in `crates/pn-desktop/src/receipt.rs`.
* Run double-pass `K-INV-12` secret scrubbing in receipt tokens, window titles, and `pn-gui` terminal output.
* Bound `pn-gui` CLI arguments with `env::args_os`, reject duplicate or conflicting flags, and block reserved path components.
