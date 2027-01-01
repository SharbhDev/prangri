**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

- Bound `pn-kit` `hello_world` and `theme_gallery` example OS arguments via `env::args_os`, reject duplicate flags, trailing help args, signed integers, and unsafe receipt paths.
- Route `pn-kit` example CLI error output through `pn_core::sanitize_bounded_ui_text` to block ANSI/C1 and `K-INV-12` leaks.
