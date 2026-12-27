**Author:** Rishav Kumar
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Clip each `HairlineRule` to the active clip span before the Bresenham walk in `SoftwareCompositor::draw_line`. A line that starts more than `16_384` px off-screen now paints its visible pixels, and both endpoint orders paint the same pixels.
