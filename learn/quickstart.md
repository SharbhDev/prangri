# Prangri Standalone Rust and Shulni Quickstart

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Canon
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-24
* **References:** [Learn Index](./README.md) | [Roadmap](../design/roadmap.md) | [ABI Spec](../specs/abi.md) | [Backlog](../plan/README.md)

Use this guide to build, test, and audit **Prangri (`pn`)** locally across pure Rust, probes, and Shulni Wave 2/3 packages.

## 1. Pure-Rust Oracle and Proof Commands

Run the ten-crate pure-Rust workspace and automated proof suite:

```bash
cargo test --workspace
cargo run --bin srx-gui -- gates --json
cargo run --bin srx-sbc -- workloads --json
cargo run --bin srx-gui -- preview-ppm --out /tmp/preview.ppm
```

## 2. Zero-Dependency Probe Harnesses

Run the standalone `wasm32`, TV soak, `W1`-`W5`, and SBC harnesses:

```bash
# Web W5 bundle and failover probe (<= 2.0 MiB gzip, zero wgpu/naga/fonts)
cargo test --manifest-path probes/web/Cargo.toml
cargo build --manifest-path probes/web/Cargo.toml --lib --target wasm32-unknown-unknown --release
WASM_PATH="probes/web/target/wasm32-unknown-unknown/release/pn_web_wasm.wasm"
GZ_BYTES="$(gzip -9 -c "$WASM_PATH" | wc -c | tr -d ' ')"
cargo run --release --manifest-path probes/web/Cargo.toml --bin pn-web-bundle-check -- --wasm "$WASM_PATH" --gzip-bytes "$GZ_BYTES"

# Accelerated 72 h TV soak and headless W1-W5 graduation benchmark
cargo test --manifest-path probes/graduation/Cargo.toml
cargo run --release --manifest-path probes/graduation/Cargo.toml --bin pn-tv-soak -- --ticks 4320 --hours 72
cargo run --release --manifest-path probes/graduation/Cargo.toml --bin pn-w1-w5-bench -- --iters 50

# Headless G14 and G13 SBC probe harnesses
cargo test --manifest-path probes/sbc/Cargo.toml
```

## 3. Shulni Wave 2/3 ABI, Dual-Run Parity, and Rollback

Set `SRX_SN_BIN` to a pinned `srx-sn` build to run live Wave 2 and Wave 3 parity checks:

```bash
SRX_SN_BIN="$SN_BIN" cargo test --manifest-path crates/pn-ffi/Cargo.toml --features link-wave2,link-wave3
SRX_GUI_BACKEND=dual SRX_SN_BIN="$SN_BIN" cargo run --release --manifest-path crates/pn-ffi/Cargo.toml --features link-wave3 --bin pn-wave3-soak -- --iters 500
```

Verify the C11 ABI golden manifest and SPDX 2.3 SBOM:

```bash
cargo xtask abi check
cargo xtask sbom --check --out /tmp/prangri-sbom.spdx.json
```

## 4. Standalone Starter Templates

Run the standalone pure-Rust and Shulni starter templates in `examples/rust/` and `examples/shulni/`:

```bash
cargo test --manifest-path examples/rust/Cargo.toml
cargo run --release --manifest-path examples/rust/Cargo.toml -- --theme dark --cvd-safe --out /tmp/starter.ppm
"$SN_BIN" pkg-lock --check examples/shulni/sn.toml
"$SN_BIN" pkg-check examples/shulni/sn.toml
"$SN_BIN" pkg-emit-wasm --locked --out-dir /tmp/ex_sn/wasm examples/shulni/sn.toml
```

## 5. `Target` vs. `Measured` Boundary

Keep every performance claim labeled `Target` or `Measured (<hardware>, <command>)` (`P-04`).
External package publication on crates.io and standalone Shulni registries awaits Shulni `G8` self-hosting and `v0.4.0`-`v1.0.0`.
