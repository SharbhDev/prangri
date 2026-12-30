# SHM Reader Loads on Read-Only Memory

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Made `ShmViewportReader` use only `Relaxed` atomic loads on its `PROT_READ` mapping, with `fence(Acquire)` for order. Rust does not guarantee stronger loads on read-only memory.
