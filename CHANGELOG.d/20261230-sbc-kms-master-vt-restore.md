# SBC KMS DRM Master, VT Switch, and CRTC Restore

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Make `KmsDisplay::open` take DRM master with `DRM_IOCTL_SET_MASTER` and save the CRTC state with `DRM_IOCTL_MODE_GETCRTC`.
* Add `KmsDisplay::set_master`, `drop_master`, `force_modeset`, and `restore_crtc`. Drop restores the saved CRTC, clears `GAMMA_LUT`, and drops master.
* Add `pn_ffi::sbc_session`. This state machine orders the master, VT acknowledge, and restore actions for VT switches and `SIGTERM` or `SIGINT`.
* Add `pn_ffi::sbc_runtime` with `SignalFd` and `VtGuard`. `VtGuard` sets `VT_PROCESS`, `KD_GRAPHICS`, and `K_OFF`, and restores the saved modes on drop.
* Add the `sbc_session_contract` test. It runs on every host OS.
