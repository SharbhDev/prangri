**Author:** Rishav Kumar
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Saturate the `delta_bp` sum in `SplitTabStrip::nudge_split` before the ratio clamp. Extreme deltas now pin the ratio to the nearest edge instead of an `i32` overflow panic in debug builds.
