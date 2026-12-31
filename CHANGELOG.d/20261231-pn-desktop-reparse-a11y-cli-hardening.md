# Harden `pn-desktop` Reparse Checks, `AccessKit` Labels, and `pn-gui` Paths

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Reject Windows NTFS reparse points in `FirstHourReceipt::write_to_path` and scrub OS error text in `crates/pn-desktop/src/receipt.rs`.
* Reuse `pn_core::sanitize_bounded_ui_text` with pre- and post-pass `K-INV-12` scrubbing across `receipt.rs`, `pn_gui.rs`, and `a11y_bridge.rs`.
* Block `COM0`, `LPT0`, wildcard characters, and leading or padded spaces in `pn-gui --receipt` paths.
