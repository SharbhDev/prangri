# SBC Kiosk Device Configuration

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `pn_sbc::SbcDeviceConfig`, a fail-closed on-device file for theme, CVD, resolution, and `C8` or `RGB565` scanout.

### Security

* Reject unknown keys, duplicate keys, non-printable bytes, oversize files, and non-regular paths in the device configuration.
