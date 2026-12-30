# SBC KMS Evdev Input Path

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `pn_ffi::sbc_input` to the `sbc-kms` leaf. It reads at most 64 evdev records for each call and decodes them into `pn-sbc` `KeyEvent` values.
* Add `validate_evdev_device_path`. It applies the DRM path rules and accepts only `/dev/input/event<N>` with one to four digits.
* Add the `sbc_input_contract` test. It replays a recorded 64-bit evdev capture and 32-bit records on every host OS.
