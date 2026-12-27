**Author:** Rishav Kumar
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Clamp `FramePacer::interval_us` for `PacingMode::InteractiveNative` through `RefreshRate::from_millihertz` (`1..=1_000 Hz`), so the microsecond and nanosecond paths agree.
