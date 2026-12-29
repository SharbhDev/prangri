# Wave 3 `PN-ASSURE-03` `Cf` Invisible-Format Parity

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Aligned `wave3/pn_platform/src/clipboard.sn` with the eight `Cf` invisible-format ranges from commit `e9d2189e` while keeping `U+FE0F` allowed.
* Aligned `wave3/pn_sbc/src/input.sn` with the same eight `Cf` ranges for ANSI key decoding while keeping `U+FE0F` allowed.
* Aligned `wave3/pn_layout/src/text.sn` with the eight `Cf` ranges and `U+FFF9..=U+FFFB` in zero-width classification.
* Extended C23/C++23 UBSan harnesses and `wave3_dual_run_parity.rs` with `Cf` boundary and neighbor regression checks, with zero ABI header drift.
