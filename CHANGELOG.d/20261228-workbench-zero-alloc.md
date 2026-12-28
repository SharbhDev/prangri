**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Changed

* Add zero-allocation `pn_layout::split_pane_rects_pair` and `AriaMirrorBuilder::take_into`.
* Reuse `SrxDisplayList`, glyph, shaped-run, damage, ARIA, header-badge, and overlay-order buffers in `PrangriWorkbench::paint_dirty_frame` and add `PrangriWorkbench::set_pane_text_str`.
* Expand `crates/pn-ffi/tests/steady_state_zero_alloc.rs` to assert `0` allocations across warm dirty pane repaints and dormant `step_frame` ticks.
