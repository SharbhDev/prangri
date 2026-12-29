# pn-core

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

`pn-core` holds the pure-Rust display list IR, overlay occlusion stack, theme tokens, glyph trait, sanitizer, and accessibility coalescer for [Prangri](https://prangri.dev).

## Posture

* Zero third-party runtime dependencies.
* `#![forbid(unsafe_code)]` across the crate.
* Publish slot `1` of `10` in the Prangri release order.
* Application authors import `pn-kit` instead of this crate.

## Status

`pn-core` keeps `publish = false` while `VERSION` is `0.0.1`. See the [Prangri repository](https://github.com/Tantrh/prangri) for architecture and license terms (`Apache-2.0`).
