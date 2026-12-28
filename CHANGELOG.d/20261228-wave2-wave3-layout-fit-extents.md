**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Clamp container extents to `i32::MAX + 1` in `wave2/layout/layout.sn` (`split_rect_2`) and `wave3/pn_layout/src/flex.sn` (`split_pane_rects_8`) and switch the Wave 3 cursor step to `I64` saturation for P-06 parity with `crates/pn-layout/src/tree.rs` (`58788ac`).
* Regenerate `wave3/pn_layout/sn.lock` and extend C23 UBSan harnesses and `pn-ffi` dual-run parity tests with extreme-extent cases.
