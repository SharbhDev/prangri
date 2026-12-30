# SBC G14 External Supervisor

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add the `srx-sbc-supervise` binary. It starts `srx-sbc-kms --run` on a `uinput` keyboard and samples the display process through `/proc/<pid>`.
* Measure `VmRSS`, CPU ticks, and the sum of `voluntary_ctxt_switches` over all threads in a dormant window of `60 s` or more.
* Flood the keyboard at `30 Hz` for `10 s` or more, and record the CPU of the display process during the flood.
* Print one `G14-HW-PI-ZERO` record on stdout. The supervisor writes no file.
* Add `ProcSample::from_texts`, `ProcSample::read`, `sbc_runtime::send_sigterm`, and `sbc_runtime::clock_ticks_per_sec`.
