**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Harden `wave3/pn_sbc/src/input.sn` (`ansi_decode_keys`) with private `@no_trap` helpers matching `crates/pn-sbc/src/input.rs::decode_ansi_keys` across 7-bit and C1 OSC/DCS/SOS/PM/APC string-escape swallowing, C1 CSI/SS3 handling, `ESC[17~` (`F6`, code `16`), and invisible/Bidi/Unicode tag stripping with zero ABI change to `wave3/pn_sbc/abi/pn_sbc.h`.
* Add C23, C++23, and `wave3_dual_run_parity` regression coverage across adversarial ANSI and Unicode control streams.
