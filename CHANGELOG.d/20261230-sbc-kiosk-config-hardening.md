**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

- Hardened `SbcDeviceConfig::load` in `crates/pn-sbc/src/config.rs` with symlink-ancestor checks, Unix `O_NOFOLLOW | O_NONBLOCK`, post-open ancestor re-checks, and Unix `(dev, ino)` identity verification.
- Hardened `examples/sbc-kiosk` with bounded `args_os` collection, reserved device and unsafe-character path validation, BiDi/invisible key filtering, atomic nofollow PPM writes, and ANSI/BiDi/secret-scrubbed stderr.
- Added contract tests for symlink ancestors, atomic PPM rejections, CLI bounds, key filtering, secret scrubbing, and `sbc-kiosk` subprocess stderr hygiene.
