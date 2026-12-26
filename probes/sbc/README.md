# Prangri SBC Hardware Probes

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

This crate provides zero-dependency pure-Rust harnesses for `G14-HW-PI-ZERO` and `G13-HW-KMS-SOAK`.

## Commands

Run checks, tests, and release harnesses:

```bash
cargo fmt --manifest-path probes/sbc/Cargo.toml -- --check
cargo clippy --manifest-path probes/sbc/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path probes/sbc/Cargo.toml
cargo run --release --manifest-path probes/sbc/Cargo.toml --bin pn-sbc-g14-bench -- --frames 300 --width 1280 --height 720 --out-json g14.json
cargo run --release --manifest-path probes/sbc/Cargo.toml --bin pn-sbc-g13-soak -- --frames 1000 --width 1280 --height 720 --out-json g13.json
```

## Flags

* `--frames N`: Sets the flood or per-format soak frame count.
* `--width W` and `--height H`: Sets surface dimensions up to `1920x1080`.
* `--out-json PATH`: Writes the report line atomically and rejects symlinks.
* `--require-linux-rss` (`pn-sbc-g14-bench` only): Fails if `/proc/self/status` `VmRSS` is unavailable, zero, or above `32 MiB`.
