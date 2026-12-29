# pn-render

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

`pn-render` implements the 3-band software compositor, SDF anti-aliasing, shelf-packed `R8` `GlyphAtlas`, LRU vector tile cache, adaptive frame pacer, and WebGPU failover state machine for [Prangri](https://prangri.dev).

## Posture

* Zero third-party runtime dependencies.
* `#![forbid(unsafe_code)]` across the crate.
* Publish slot `5` of `10` in the Prangri release order.
* Application authors import `pn-kit` instead of this crate.

## Status

`pn-render` keeps `publish = false` while `VERSION` is `0.0.1`. See the [Prangri repository](https://github.com/Tantrh/prangri) for architecture and license terms (`Apache-2.0`).
