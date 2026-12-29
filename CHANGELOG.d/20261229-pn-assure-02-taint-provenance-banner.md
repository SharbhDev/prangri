**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `PN-ASSURE-02` six-surface taint provenance banners (`EXT_TAG_ASSURANCE_CARD`, `AssuranceCardExtV1`, `AssuranceBannerViewModel`, and `format_assurance_banner`) in `pn-widgets`.
* Enforce `ASSURANCE_V1` capability negotiation, anti-strip validation on tainted cards, and strict printable ASCII `0x20..=0x7E` bounds on `taint_origin_label`.
* Add `resolve_colors` APCA contrast selection verifying `>= 75 Lc` across all `48` theme states and `3` banner tones (`Passed`, `ReviewNeeded`, `Blocked`).
