# `pn-sbc` CLI, Atomic Output, and ECMA-48 Decoder Hardening

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Bounded `srx-sbc` CLI argument parsing with `args_os()`, stripped 7-bit/8-bit escape sequences from `stderr`, validated `--out` paths, and enforced strict ASCII digits (`Fixes #330`).
* Re-verified non-symlink ancestor and parent invariants immediately before atomic rename in `write_atomic_nofollow`.
* Bounded `decode_csi`, consumed ECMA-48 `nF` escapes cleanly, and guarded 7-bit/8-bit SS3 in `crates/pn-sbc/src/input.rs` and `wave3/pn_sbc/src/input.sn` with zero ABI drift.
