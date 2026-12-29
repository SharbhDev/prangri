**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Clamped `viewport_visible_range` to `MAX_VIEWPORT_LINES` and returned all trailing lines when the viewport covers total height in `wave3/pn_widgets/src/viewport.sn`.
* Clamped `editor_set_selection` line bounds and saturated `buffer_rev` at `u64::MAX` in `wave3/pn_widgets/src/editor.sn`.
* Saturated `UnifiedDiff64` summary counters at `u32::MAX` in `wave3/pn_widgets/src/diff.sn`.
* Clamped `gate_suite_verdict` to `31` gates and scoped `hard_fail_breached` to active bits in `wave3/pn_shell/src/gates.sn`.
