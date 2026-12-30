**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

- Added `boot_terminal` ANSI/BiDi stripping and K-INV-12 secret scrubbing modules to `pn-arcade-boot` and `pn-island-boot`, matching `pn-flagship-boot` hardening parity.
- Hardened `pn-arcade-boot` and `pn-island-boot` with bounded `args_os` collection, `MAX_BOOT_JS_BYTES` caps, Windows reserved device checks (including `CONIN$` and `CONOUT$`), Variation Selector rejection, and pre-rename `reject_symlink_dir` checks.
- Sanitized all `stderr` error messages in both boot CLIs through `sanitize_terminal_text` and added unit tests for CLI bounds, reserved names, and secret scrubbing.
