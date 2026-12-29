**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

- Re-exported `PN-ASSURE-01` and `PN-ASSURE-02` overlay trust primitives (`TrustLayer`, `TrustedModalKind`, `clip_untrusted_rect_against_trusted`, `rects_intersect`, and safety modal metadata) from `pn-kit`.
- Added six-surface sealed `PnKitHost` export tests covering all five M3B Batch 11 widgets (`73/73` catalog) and `PN-ASSURE-01/02/03` trusted chrome and assurance banners.
- Extended the offline single-crate `pn-kit` consumer gate (Slice C) to verify `TrustLayer`, `AssuranceBannerModel`, and `CopyableCodeChip` imports without extra Cargo dependencies.
