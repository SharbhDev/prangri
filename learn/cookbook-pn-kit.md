---
diataxis: howto
scope: shipped_001
paths:
  - "crates/pn-kit/Cargo.toml"
  - "crates/pn-kit/src/lib.rs"
  - "crates/pn-kit/src/session/mod.rs"
  - "crates/pn-kit/src/session/surface.rs"
  - "crates/pn-kit/src/session/surfaces.rs"
  - "crates/pn-kit/src/session/themes.rs"
  - "crates/pn-kit/src/session/timers.rs"
  - "crates/pn-kit/src/session/widgets.rs"
  - "crates/pn-kit/src/driver.rs"
  - "crates/pn-xtask/src/consumer.rs"
  - "crates/pn-ffi/abi/pn_host.h"
symbols:
  - "pn-core"
  - "pn-render"
  - "pn-ffi"
  - "srx-gui"
  - "cargo xtask docs check"
diagnostics:
  - "G13-theme-44-state"
  - "G17-adaptive-fidelity"
  - "VER-SURF-68-component-catalog-showcase"
---
# Cookbook: Export Widgets With `pn-kit` Across Six Surfaces

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Canon
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-29
* **References:** [Learn Index](./README.md) | [Quickstart](./quickstart.md) | [Cookbook: ABI](./cookbook-abi.md)

Use this cookbook to integrate `crates/pn-kit`, hot-swap `ThemePackV1` bundles, and verify six-surface host export offline.
Every command runs locally with stable Rust `1.92.0+` and zero external tool downloads.

## Prerequisites

* Clone `prangri` and install stable Rust `1.92.0+`.
* Check your Rust toolchain version first.

```sh verify=external
rustup --version
```

```sh verify=output
rustup 1.28.0
```

## Step 1: Test `pn-kit` and Run the Six-Surface Example

Run the `pn-kit` unit tests and execute the single-crate Sharbh example:

```sh verify=external
cargo test --manifest-path crates/pn-kit/Cargo.toml
```

```sh verify=external
cargo run --manifest-path crates/pn-kit/Cargo.toml --example sharbh_six_surface_export
```

The example imports only `pn_kit`, admits an external `ThemePackV1` as `Untrusted`, and renders all six surfaces.
It confirms `0 Hz` dormant idle (`next_deadline_us == None`), `5%` overscan on `Tv10ft`, and `0 B` atlas allocation.

## Step 2: Check Brand Parity and Compile a `ThemePackV1` Bundle

Run `cargo xtask theme check` to verify zero drift between `brand/themes/prangri.toml`, `brand/tokens.toml`, and `pn_core::theme`.
Run `cargo xtask theme compile --in brand/themes/prangri.toml --out /tmp/prangri-dark.pnt1` to emit a binary `PNT1` pack.
Run `cargo xtask theme verify /tmp/prangri-dark.pnt1` to validate its FNV-1a checksum and polarity.
Delete `/tmp/prangri-dark.pnt1` after inspection.
`PnKitHost::register_theme_pack` admits external packs strictly as `ThemeTrustTier::Untrusted`.
Call `PnKitHost::unregister_theme` to reclaim an external theme slot while keeping built-in dark and light themes protected.

## Step 3: Run the Offline Single-Crate Consumer Gate

Run `cargo xtask consumer check` to prove `pn-kit` compiles offline without extra dependencies.
Slice C compiles an external crate that depends only on `pn-kit`.
It verifies all `108` catalog widgets, `PN-ASSURE-01/02/03` trust exports, and `ThemePackV1`.
It also checks Band 2 `SafetyCapsuleCard`, `PNW1` wire output, `Tv10ft` insets, and zero-JS `pn_web::components` (`NX_COMPONENTS_CSS`, `render_bento`).

## Step 4: Verify Opt-In `pn-ffi` Native Host Leaves and Governance

Run the `pn-ffi` unit and `kit-driver` contract tests with opt-in features enabled:

```sh verify=external
cargo test --manifest-path crates/pn-ffi/Cargo.toml --features native-fonts,surface-leaves --lib
```

```sh verify=external
cargo test --manifest-path crates/pn-ffi/Cargo.toml --features kit-driver,native-fonts --test kit_driver_contract
```

Verify documentation, reference facts, and the golden ABI contract:

```sh verify=cmd
cargo xtask docs check
```

```sh verify=cmd
cargo xtask abi check
```

Pass a custom `PnBackendDriver` to `PnKitHost::register_driver` to attach a host surface without modifying `pn-kit`.
Call `PnKitHost::set_surface_glyph_provider` to attach a `CachedGlyphProvider` on CPU or custom surfaces.
Call `PnKitHost::next_timer_deadline_us` and `PnKitHost::poll_due_timers` to wake hosts and return to `0 Hz` dormant idle.
Call `PnKitHost::render_context` after `apply_theme` to derive polarity-matched `RenderContext` tokens.

## Desktop Preview Hello-World and `pn-gui`

The canonical first-hour install command for the `v0.1.0-alpha.N` preview is:

```sh verify=external
cargo add pn-kit --features window --vers <alpha>
```

Keep `VERSION` at `0.0.1` until the alpha tag publishes crates.
In this repository, run the closed `0.x` hello-world example and the packaged `pn-gui` binary:

```sh verify=external
cargo run --manifest-path crates/pn-kit/Cargo.toml --features window --example hello_world -- --receipt ./pn-first-hour.json
```

```sh verify=external
cargo run --manifest-path crates/pn-desktop/Cargo.toml --bin pn-gui -- --receipt ./pn-first-hour.json
```

Both programs open a `PnWindow` titled `Prangri Hello` with a `ButtonBar` labeled `Hello`.
Both write `./pn-first-hour.json` with schema `pn.first-hour.v1`.
Pass `--headless-smoke` in headless CI to test click routing without a display.
Headless smoke always records `"status": "fail"` and `"error_class": "missing_display"`.

## Theme Gallery Mode

Run the interactive multi-widget theme gallery through `pn-gui` or `pn-kit`:

```sh verify=external
cargo run --manifest-path crates/pn-desktop/Cargo.toml --bin pn-gui -- --gallery --theme cvd-light --receipt ./pn-first-hour.json
```

```sh verify=external
cargo run --manifest-path crates/pn-kit/Cargo.toml --features window --example theme_gallery -- --theme dark --receipt ./pn-first-hour.json
```

The gallery displays `PRANGRI_DARK`, `PRANGRI_LIGHT`, CVD-safe mode, controls, composites, and a Band 2 `SafetyCapsuleCard`.
Valid `--theme` presets are `dark`, `light`, `cvd-dark`, and `cvd-light`.
Press keys `1` to `4` to switch presets, `c` to toggle CVD-safe mode, and `s` to toggle the safety beacon.
Pass `--headless-smoke` to verify all four presets produce distinct frame digests without a display.

## Next Steps

* Return to the [Prangri Learning Hub](./README.md) or [Cookbook: ABI](./cookbook-abi.md).
