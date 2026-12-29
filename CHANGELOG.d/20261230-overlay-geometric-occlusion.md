# Geometric Overlay Occlusion in `pn-core`

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Made `OverlayDispatcher::is_webview_occluded` use rectangle intersection plus layer order. A tooltip, menu, or palette that does not overlap a WebView no longer occludes it.
* Kept `SafetyModal` occlusion unconditional (fail-closed), also while minimized and before a WebView mounts.
* Made `hit_test` skip only the WebView entries that are occluded.
* Made `INV-GUI-08-occlusion` assert that a non-overlapping tooltip leaves the WebView visible and that an overlapping menu occludes it. Updated the `.srx/gates.yaml` threshold.
* Mirrored the rule in `wave3/pn_core`. `OverlayStack32` adds `xs`, `ys`, `ws`, and `hs` (size `592` to `1104`). `overlay_push_rect` stores bounds and rejects zero area with `OverlayErr::InvalidBounds` (`4`). `overlay_push` keeps unknown bounds, which intersect all entries (fail-closed). Dual-run parity covers edge-adjacent, `i32` extreme, and minimized-modal cases.
