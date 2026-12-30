# SBC KMS Poll-Based Kiosk Run Mode

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `srx-sbc-kms --run [--input /dev/input/eventN]...`. It blocks in `poll` with no timeout on the DRM, `signalfd`, and evdev descriptors.
* Make the run mode repaint only on input or flip-complete events, coalesce input during a pending flip, and exit cleanly on `SIGTERM` or `SIGINT`.
* Add `KmsDisplay::present_async`, `handle_drm_events`, and `raw_fd`, `parse_drm_events`, and `sbc_runtime::poll_readable`.

### Fixed

* Declare the `poll` descriptor count as `unsigned long`, so the call ABI is correct on 32-bit ARM.
