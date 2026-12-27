**Author:** Rishav Kumar
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Paint the `ShadowRect` spread band at full source alpha in `SoftwareCompositor::draw_shadow_rect`, and start the blur ramp outside it. A `SealedSafety` zero-blur opaque shadow now renders a hard opaque edge.
