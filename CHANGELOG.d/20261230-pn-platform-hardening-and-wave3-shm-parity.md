# `pn-platform` Hardening and Wave 3 SHM Seqlock Parity

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Walked all ancestor directories in `UiStateStore` symlink checks, re-verified invariants before `.bak` rotation, and enforced JSON number delimiters (`Fixes #326`).
* Tracked nesting depth for active HTML block tags and handled self-closing `<svg/>` and `<math/>` tags in clipboard quarantine.
* Rejected Windows reserved device stems (`CON`, `PRN`, `AUX`, `NUL`, `CONIN$`, `CONOUT$`, `COM0..COM9`, `LPT0..LPT9`) in `sanitize_session_id`.
* Checked `gen_after != generation` and stale rollbacks before header validation in `PackedViewportReader::read_consistent` and `wave3/pn_platform/src/shm.sn`, with zero ABI drift.
