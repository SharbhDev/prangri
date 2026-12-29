# pn-desktop

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

`pn-desktop` is the desktop window leaf for [Prangri](https://prangri.dev). It wraps `winit`, `softbuffer`, `parley`, `swash`, and `accesskit_winit` behind `#![forbid(unsafe_code)]` and ships the packaged `pn-gui` binary.

## Exports

* `DesktopHost` — CPU compositor, pointer hit-testing, focus dispatch, shaper, and AccessKit bridge.
* `LiveWindow` — `winit` and `softbuffer` pump loop with FNV-1a frame digests.
* `FirstHourReceipt` — local zero-telemetry `pn.first-hour.v1` JSON receipt writer.
* `pn-gui` — packaged preview binary supporting `--headless-smoke`, `--auto-close-ms`, and `--receipt`.

## Usage

Rust application authors import `pn-kit` with `--features window` instead of depending on `pn-desktop` directly.

Run the packaged preview binary from the repository root:

```sh
cargo run --manifest-path crates/pn-desktop/Cargo.toml --bin pn-gui -- --auto-close-ms 1500
```

## Status

`pn-desktop` occupies publish slot `9` of `10`. It keeps `publish = false` while `VERSION` is `0.0.1`. Licensed under `Apache-2.0` at [Tantrh/prangri](https://github.com/Tantrh/prangri).
