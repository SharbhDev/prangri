# SHM Concurrent Writer Test

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Removed the scheduler dependency from `concurrent_writer_thread_never_yields_a_torn_frame` in `pn-ffi`. The writer now goes silent after each round, and each silent read must return the latest frame. Torn-frame assertions apply to every accepted frame.
