# pn-seam

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

`pn-seam` provides the `StranglerSeam` adapter with a non-reentrant `UiIntent` queue, retained arenas, LRU glyph atlas helpers, and `RenderGuard` for [Prangri](https://prangri.dev).

## Posture

* Zero third-party runtime dependencies.
* Depends only on `pn-sbc` inside the workspace.
* `#![forbid(unsafe_code)]` across the crate.
* Publish slot `6` of `10` in the Prangri release order.
* Application authors import `pn-kit` instead of this crate.

## Status

`pn-seam` keeps `publish = false` while `VERSION` is `0.0.1`. See the [Prangri repository](https://github.com/Tantrh/prangri) for architecture and license terms (`Apache-2.0`).
