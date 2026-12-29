# Full ABI Header Set in Release Bundles

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Ship all 20 C11 ABI headers from `.srx/abi-golden.yaml` (`wave2` and `wave3`) under `include/prangri/` in release bundles. Bundles shipped only the 10 `wave2` headers before.
* Make `cargo xtask release smoke` require the exact 20-header set and reject unexpected entries. The Homebrew formula test now asserts the header count.
* Make `cargo xtask release dist` fail closed when a shipped header is missing.
