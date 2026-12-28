**Author:** Rishav Kumar
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Changed

* Deprecate `pn_core::morph::uncapped_interval_us`. Point callers to `RefreshRate::from_millihertz(mhz).interval_us()`.
* Record the clamped `1..=1_000 Hz` pacer path as an amendment to ADR-0009 decision 2.
