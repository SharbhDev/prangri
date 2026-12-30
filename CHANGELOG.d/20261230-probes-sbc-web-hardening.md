**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

- Hardened `write_report_json` in `probes/sbc/src/lib.rs` with step-by-step `ensure_safe_dir_nofollow`, control-character path rejection, and pre-rename symlink/non-regular target checks.
- Added bounded non-panicking CLI argument parsing, sole-argument `--help`/`-h`, duplicate-flag rejection, and ANSI/BiDi/secret-scrubbed stderr to `pn-sbc-g13-soak`, `pn-sbc-g14-bench`, and `pn-web-bundle-check`.
- Hardened `pn-web-bundle-check` with symlink-ancestor checks in `read_regular_file_capped` and JSON escaping for DEL, C1 controls, `U+2028`, and `U+2029`.
