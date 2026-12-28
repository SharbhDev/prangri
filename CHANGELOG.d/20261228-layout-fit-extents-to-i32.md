**Author:** Rishav Kumar
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Clamp the `viewport` and `container` extents in `pn-layout` so `x + width` and `y + height` are at most `i32::MAX + 1`. Sibling boxes from `LayoutTree::compute`, `split_pane_rects`, and `split_pane_rects_pair` no longer overlap when `x + width` or `y + height` passes `i32::MAX`.
