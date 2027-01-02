# pn-kit

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

`pn-kit` is the safe export facade for [Prangri](https://prangri.dev), the pure-Rust GUI toolkit of the Sharbh Trinity. It enforces `#![forbid(unsafe_code)]` and keeps zero third-party runtime dependencies in default headless builds.

## Features

* **Default (headless):** Exports the closed `0.x` API, `PRANGRI_DARK` and `PRANGRI_LIGHT` themes, `DesignSystem`, `PnKitHost`, `ButtonBar`, `TextField`, and `WIDGET_CATALOG` (`108` entries across six surfaces).
* **`window` (optional):** Adds `PnWindow` backed by `pn-desktop` (`winit`, `softbuffer`, `parley`, `swash`, and `AccessKit`).
* **`scripted-input` (optional, test only):** Adds `PnWindow::inject_os_click` and `PnWindow::inject_os_ascii`. These methods post real OS events through `enigo`. Do not enable this feature in shipped applications.

## First-Hour Hello World

Run the live desktop hello-world from the repository root:

```sh
cargo run --manifest-path crates/pn-kit/Cargo.toml --features window --example hello_world -- --auto-close-ms 1500
```

The example opens `Prangri Hello`, renders a `ButtonBar` (`Hello`) and `TextField`, and writes `./pn-first-hour.json` (`schema = "pn.first-hour.v1"`). Headless smoke runs write `status = "fail"` with `error_class = "missing_display"`.

CI proves live OS input with the scripted mode:

```sh
cargo run --manifest-path crates/pn-kit/Cargo.toml --features scripted-input --example hello_world -- --scripted-input
```

The scripted mode clicks `Hello`, clicks the `TextField`, and types `hi` through the OS input stack. It checks the widget state and the frame digest. The receipt then records each event with `"source": "os"` in `input_events`. On macOS, the process must have Accessibility permission. Without it, the receipt writes `error_class = "input_unhandled"` and `error_code = "PN-FH-INPUT-BACKEND"`.

## Status and License

`pn-kit` occupies publish slot `10` of `10`. It keeps `publish = false` while `VERSION` is `0.0.1` until the `v0.1.0-alpha.1` release bump. Core code is `Apache-2.0` with zero embedded commercial fees at [Tantrh/prangri](https://github.com/Tantrh/prangri).
