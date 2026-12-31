# Miri Crate and Borrow Model Matrix

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Changed

* Miri now runs one job for each crate and borrow model, and each job has a 6-hour limit.
* Miri shards `pn-shell`, `pn-widgets`, `pn-kit`, and the `pn-ffi` surface leaves with cargo-nextest.
* A `pn-xtask` test fails when the Miri matrix omits a crate or a shard.
