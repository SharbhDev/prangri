# Prangri Web WASM Probe

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

This probe builds `WebSurfaceHost` for `wasm32-unknown-unknown` without `wgpu`, `naga`, or font binaries.

## Commands

Run the host tests and build the release `.wasm` module:

```bash
cargo fmt --manifest-path probes/web/Cargo.toml -- --check
cargo clippy --manifest-path probes/web/Cargo.toml --all-targets -- -D warnings
cargo clippy --manifest-path probes/web/Cargo.toml --lib --target wasm32-unknown-unknown -- -D warnings
cargo test --manifest-path probes/web/Cargo.toml
cargo build --manifest-path probes/web/Cargo.toml --lib --target wasm32-unknown-unknown --release
```

Measure the gzip size and check the `W5` bundle budget (`<= 2,097,152` bytes):

```bash
WASM_PATH="probes/web/target/wasm32-unknown-unknown/release/pn_web_wasm.wasm"
GZ_BYTES="$(gzip -9 -c "$WASM_PATH" | wc -c | tr -d ' ')"
cargo run --release --manifest-path probes/web/Cargo.toml --bin pn-web-bundle-check -- --wasm "$WASM_PATH" --gzip-bytes "$GZ_BYTES"
```
