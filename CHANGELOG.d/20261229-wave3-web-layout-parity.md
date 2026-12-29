**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Rejected leading-dash pairing slugs in `wave3/pn_web/src/security.sn` to match `pn-web::validate_pairing_ticket`.
* Saturated `CameraGuard32::stopped_tracks` and `DomBridge256::aria_seq` at `u64::MAX` in `wave3/pn_web`.
* Returned all trailing lines from `height_index_visible_range` in `wave3/pn_layout/src/heights.sn` when the viewport covers the total height.
* Added C23, C++23, and dual-run parity tests for these `wave3/pn_web` and `wave3/pn_layout` edge cases.
