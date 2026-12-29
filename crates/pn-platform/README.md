# pn-platform

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

`pn-platform` implements clipboard quarantine, the shared-memory viewport seqlock, `UiStateStore`, GPU recovery, `KeybindingResolver`, and `GlyphRasterizer` for [Prangri](https://prangri.dev).

## Posture

* Zero third-party runtime dependencies.
* `#![forbid(unsafe_code)]` across the crate.
* Publish slot `4` of `10` in the Prangri release order.
* Application authors import `pn-kit` instead of this crate.

## Status

`pn-platform` keeps `publish = false` while `VERSION` is `0.0.1`. See the [Prangri repository](https://github.com/Tantrh/prangri) for architecture and license terms (`Apache-2.0`).
