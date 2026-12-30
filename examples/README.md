# Prangri Starter Templates

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Canon
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-24
* **References:** [Learn Quickstart](../learn/quickstart.md) | [ABI Spec](../specs/abi.md) | [Backlog](../plan/README.md)

Use these standalone starter templates to run **Prangri (`pn`)** in pure Rust and in **Shulni (`.sn`)** with zero external dependencies.

## 1. Pure-Rust Starter (`examples/rust/`)

The `pn-example-rust` crate builds a `320x180` three-band `SrxDisplayList`, paints a `CodeEditorWidget` and a sealed `SafetyCapsuleCard`, encodes binary `P6` PPM output, and verifies a bit-exact `pn-diff` roundtrip.

```bash
cargo test --manifest-path examples/rust/Cargo.toml
cargo run --release --manifest-path examples/rust/Cargo.toml -- --theme dark --cvd-safe --out /tmp/starter.ppm
```

Supported `--theme` values are `dark`, `light`, `hc-dark`, and `hc-light`.

## 2. Shulni Starter (`examples/shulni/`)

The `hello_sn` package defines a bounded `CounterCard` POD struct, exports strict C ABI headers (`SRX_ABI_VERSION = 1u`), passes a C23 UBSan parity harness, and emits a `wasm32` artifact with zero `wgpu` or `naga` references.

```bash
"$SN_BIN" pkg-lock --check examples/shulni/sn.toml
"$SN_BIN" pkg-check examples/shulni/sn.toml
"$SN_BIN" pkg-emit-c11 --out-dir /tmp/ex_sn/out --abi-dir /tmp/ex_sn/abi examples/shulni/sn.toml
diff -u examples/shulni/abi/hello_sn.h /tmp/ex_sn/abi/hello_sn.h
clang -std=c23 -pedantic-errors -Wall -Wextra -Werror -ffp-contract=off -fsanitize=undefined -I /tmp/ex_sn/abi /tmp/ex_sn/out/hello_sn.c examples/shulni/hello_sn_harness.c -o /tmp/ex_sn/hello_sn_parity
/tmp/ex_sn/hello_sn_parity
"$SN_BIN" pkg-emit-wasm --locked --out-dir /tmp/ex_sn/wasm examples/shulni/sn.toml
```

## 3. SBC Kiosk (`examples/sbc-kiosk/`)

The `pn-example-sbc-kiosk` crate is a kiosk on `SbcHost` that you can fork.
It reads a device configuration file, shows typed text, and draws through `pn_ffi::sbc_kiosk`.
Its own code is `#![forbid(unsafe_code)]`. The KMS, VT, and input leaves stay in `pn-ffi`.

```bash
cargo test --manifest-path examples/sbc-kiosk/Cargo.toml
cargo run --manifest-path examples/sbc-kiosk/Cargo.toml -- --config examples/sbc-kiosk/kiosk.conf --render-ppm /tmp/kiosk.ppm
```

The preview command needs no display. The kiosk itself needs Linux, DRM/KMS, and a console VT.
No run on real hardware is recorded. Follow the [Pi Zero 2 W quickstart](../learn/quickstart-sbc.md).

To make your own kiosk:

1. Copy `examples/sbc-kiosk/` to a new directory under `examples/`, and rename the package.
2. Change `KioskApp::view_model` to set the text of each pane.
3. Change `KioskApp::apply_key` to set the action of each key.
4. To build outside this repository, replace each `path` dependency with a pinned `git` dependency.

## 4. Clean-Room and Zero-Dependency Rules

All templates stay under `Apache-2.0`, reject unsafe code in Rust (`#![forbid(unsafe_code)]`), and ship no external crates or bundled font binaries.
