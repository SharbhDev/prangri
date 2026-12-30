**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

- Updated `srx_sbc_probe_drm_plane` in `probes/sbc/main.c` to populate `caps.has_gamma_lut` from the plane's attached CRTC (`crtc_id`) or compatible CRTCs (`possible_crtcs`), matching the Rust `sbc-kms` capability contract (`#311`).
- Added a standalone smoke assertion confirming `DRM_FORMAT_C8` without `GAMMA_LUT` falls back to `SRX_FMT_RGB565`.
- Kept `probes/sbc/main.c` within the `<= 300` LOC G14 budget.
