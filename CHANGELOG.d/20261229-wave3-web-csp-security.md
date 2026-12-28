**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Graduate `security_validate_no_inline_style` into `wave3/pn_web` (`pn_web.h`) and expose `sn_web::security_validate_no_inline_style` in `crates/pn-ffi`, matching `pn_web::validate_no_inline_style_attr` including HTML comment-quote bypass blocking, unterminated tag/comment rejection, `<?xml-stylesheet`, namespace `<svg:style>`, NUL byte, and oversized length (`> 256`) fail-closed guards.
* Add C23, C++23, and `wave3_dual_run_parity` test coverage across clean and hostile HTML/CSP and relay URL vectors.

### Fixed

* Reject `#` (`0x23`) and `@` (`0x40`) in `wave3/pn_web` `security_validate_relay` to match `crates/pn-web/src/security.rs::validate_relay_dial`.
