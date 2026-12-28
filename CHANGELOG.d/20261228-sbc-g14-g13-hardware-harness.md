**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `pn-ffi --features sbc-kms` Linux KMS/DRM scanout with `C8` `GAMMA_LUT` and `RGB565` fallback.
* Add `G14` idle CPU, `30 Hz` flood CPU, and Raspberry Pi Zero 2 W identity checks to `pn-sbc-g14-bench`.
* Wire `pn-sbc-g13-soak --require-kms` to present `1,000` frames through the KMS leaf.
* Add `srx-sbc-kms` as the live Linux KMS/DRM host for the `srx-sbc` scene.
* Match `G13` soak dimensions to the active KMS connector mode when scanout is live.

### Changed

* Keep `G14-HW-PI-ZERO` and `G13-HW-KMS-SOAK` pending until a physical Pi Zero 2 W run records `Measured` receipts.
