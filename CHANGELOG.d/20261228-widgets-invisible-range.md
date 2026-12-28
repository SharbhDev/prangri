**Author:** Rishav Kumar
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Extend `pn_core::is_unsafe_ui_char` to the deprecated invisible format controls `U+206A..=U+206F` and make `pn-widgets` delegate its label sanitizer to it. `TextField`, `ActionItem`, and `TabItem` labels now strip the same scalars as the command palette (`INV-GUI-02`, `DEG-SAFE-TEXT`).
