# Prangri Graduation Probes

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

This crate provides zero-dependency pure-Rust harnesses for `TV-72H-SOAK` and headless `W1`-`W5` benchmarks.

## Commands

Run checks, tests, and release harnesses:

```bash
cargo fmt --manifest-path probes/graduation/Cargo.toml -- --check
cargo clippy --manifest-path probes/graduation/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path probes/graduation/Cargo.toml
cargo run --release --manifest-path probes/graduation/Cargo.toml --bin pn-tv-soak -- --ticks 4320 --hours 72
cargo run --release --manifest-path probes/graduation/Cargo.toml --bin pn-w1-w5-bench -- --iters 50
```
