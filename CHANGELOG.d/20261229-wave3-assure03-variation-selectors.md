# Wave 3 PN-ASSURE-03 Variation Selector and Format Control Parity

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

- Rejected non-VS16 Variation Selectors (`U+FE00..=U+FE0E`, `U+E0100..=U+E01EF`) while preserving emoji VS16 (`U+FE0F`) in `wave3/pn_platform/src/clipboard.sn` and `wave3/pn_sbc/src/input.sn`, and added `U+206A..=U+206F` and `U+FFF9..=U+FFFB` stripping in `wave3/pn_sbc/src/input.sn` with zero ABI drift.
