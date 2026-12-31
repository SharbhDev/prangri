# SBC uinput Flood Window

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Wait out the last flood period in `UinputDevice::flood`, so the call lasts the full plan duration.
* Fix `srx-sbc-supervise`, which failed on each run because the `10 s` flood window ended after `9985 ms`.
* Add `sbc_uinput::pace_flood`, the host-independent flood schedule with contract tests.
