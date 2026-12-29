# Core Scrubbing, Theme Admission, SafetyModal, and Sealed-Band Hardening

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

- Hardened `pn-core` `scrub_k_inv_12` UTF-8 PEM truncation and secret-redaction patterns, required opaque `0xFF` theme ARGB channels and bounded `alpha_bps`, enforced `SafetyModal` layer/focus-trap/summary invariants, and restricted post-seal display-list writes to `RenderBand::Overlay`.
- Guarded `Combobox`, `SelectControl`, and `StatusToastBar` to emit zero non-overlay display operations and hit regions when Band 2 is safety-sealed.
- Refreshed `examples/shulni/abi/hello_sn.h` for ADR-0011 polyglot C/C++23 header parity.
