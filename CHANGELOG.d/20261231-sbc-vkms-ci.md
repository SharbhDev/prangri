# SBC Kiosk Tests on vkms

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add the `ci-kms` workflow, which runs the SBC kiosk, VT, and `uinput` code on the `vkms` virtual device.
* Add `pn-ffi` tests for DRM master, VT switch, CRTC restore, poll without timers, and the supervisor record.
* Keep `vkms` results apart from hardware evidence: the workflow creates no record and no `Measured` value.
