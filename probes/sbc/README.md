# Prangri SBC Hardware Probes

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

This crate provides pure-Rust harnesses for `G14-HW-PI-ZERO` and `G13-HW-KMS-SOAK`.

## Commands

Run checks, tests, and release harnesses:

```bash
cargo fmt --manifest-path probes/sbc/Cargo.toml -- --check
cargo clippy --manifest-path probes/sbc/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path probes/sbc/Cargo.toml
cargo run --release --manifest-path probes/sbc/Cargo.toml --bin pn-sbc-g14-bench -- --frames 300 --width 1280 --height 720 --out-json g14.json
cargo run --release --manifest-path probes/sbc/Cargo.toml --bin pn-sbc-g13-soak -- --frames 1000 --width 1280 --height 720 --out-json g13.json
```

Run the physical Raspberry Pi Zero 2 W commands on the device:

```bash
cargo run --release --manifest-path probes/sbc/Cargo.toml --bin pn-sbc-g14-bench -- --frames 300 --require-physical-pi --out-json g14-pi.json
cargo run --release --manifest-path probes/sbc/Cargo.toml --features sbc-kms --bin pn-sbc-g13-soak -- --frames 1000 --require-kms --out-json g13-kms.json
cargo run --release --manifest-path crates/pn-ffi/Cargo.toml --features sbc-kms --bin srx-sbc-kms -- --probe
cargo run --release --manifest-path crates/pn-ffi/Cargo.toml --features sbc-kms --bin srx-sbc-kms -- --frames 1000 --width 1280 --height 720
```

The harness output alone does not close a hardware gate.
See [Measured Evidence Records](../../specs/evidence.md) for the record that `cargo xtask gates check` accepts.

## Flags

* `--frames N`: Sets the flood or per-format soak frame count.
* `--width W` and `--height H`: Sets surface dimensions up to `1920x1080`.
* `--out-json PATH`: Writes the report line atomically and rejects symlinks.
* `--require-linux-rss` (`pn-sbc-g14-bench` only): Fails if `/proc/self/status` `VmRSS` is unavailable, zero, or above `32 MiB`.
* `--idle-secs N` (`pn-sbc-g14-bench` only): Sleeps `N` seconds and samples dormant CPU.
* `--pace-30hz` (`pn-sbc-g14-bench` only): Paces the flood loop at `30 Hz` and samples flood CPU.
* `--require-physical-pi` (`pn-sbc-g14-bench` only): Requires Raspberry Pi Zero 2 W identity, `60 s` idle, Linux `VmRSS`, and CPU caps.
* `--require-kms` (`pn-sbc-g13-soak` only): Requires Linux KMS/DRM scanout through `pn-ffi --features sbc-kms`.
* `--probe` (`srx-sbc-kms` only): Prints DRM plane caps and the selected connector mode.

When KMS scanout is live, `pn-sbc-g13-soak` and `srx-sbc-kms` render at the active connector mode size.
