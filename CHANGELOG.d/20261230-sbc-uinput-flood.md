# SBC uinput Flood Injector

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `pn_ffi::sbc_uinput`. It creates one `uinput` keyboard device and taps `KEY_A` at a fixed rate through the kernel evdev path.
* Add `FloodPlan` with drift-free deadlines (`i / hz` seconds) for the `30 Hz` `G14` input flood.
* Add the `sbc_uinput_contract` test. It checks that one encoded tap decodes to one key in `EvdevKeymap`, for both `input_event` layouts.
