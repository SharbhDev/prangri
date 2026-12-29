# pn-layout

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

`pn-layout` provides the pure-Rust integer flex and split layout tree, owner-scoped reactive signals with a cycle breaker, typed text offsets, and `HeightIndex` for [Prangri](https://prangri.dev).

## Posture

* Zero third-party runtime dependencies.
* `#![forbid(unsafe_code)]` across the crate.
* Publish slot `2` of `10` in the Prangri release order.
* Application authors import `pn-kit` instead of this crate.

## Status

`pn-layout` keeps `publish = false` while `VERSION` is `0.0.1`. See the [Prangri repository](https://github.com/Tantrh/prangri) for architecture and license terms (`Apache-2.0`).
