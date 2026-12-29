# Wave 3 `pn_web` Reserved Pairing Slug Parity

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Added `is_windows_reserved_slug` to `wave3/pn_web/src/security.sn` to reject `CON`, `PRN`, `AUX`, `NUL`, `COM1..COM9`, and `LPT1..LPT9` case-insensitively, matching commit `7a54e65f`.
* Extended `web_security_verify`, C23/C++23 UBSan harnesses, and `wave3_dual_run_parity.rs` with reserved and neighboring slug checks, with zero ABI header drift.
