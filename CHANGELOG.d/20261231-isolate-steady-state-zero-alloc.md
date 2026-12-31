# Isolate `steady_state_zero_alloc` Under One Test

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Run both zero-allocation checks under one `#[test]` in `crates/pn-ffi/tests/steady_state_zero_alloc.rs` to eliminate cross-thread `libtest` allocation bleed.
