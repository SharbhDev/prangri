# SBC Kiosk Device Configuration

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `pn_sbc::SbcDeviceConfig`, a fail-closed on-device file for theme, CVD, resolution, and `C8` or `RGB565` scanout.
* Add `pn_ffi::sbc_kiosk` with the `KioskScreen` trait, so a safe application can use the KMS kiosk loop.
* Add `examples/sbc-kiosk/`, a forkable kiosk on `SbcHost` with a sample configuration.
* Add the Pi Zero 2 W quickstart `learn/quickstart-sbc.md`. No person has run it on hardware.
* Retry in `RGB565` when `format = auto` and a `C8` scanout operation fails.

### Changed

* Move the `srx-sbc-kms --run` loop into `pn_ffi::sbc_kiosk`.

### Security

* Reject unknown keys, duplicate keys, non-printable bytes, oversize files, and non-regular paths in the device configuration.
* Add the device scope to `SECURITY.md`: DRM master, input devices, and privileges.
