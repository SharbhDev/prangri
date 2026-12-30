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
cargo test --release --manifest-path probes/graduation/Cargo.toml
cargo run --release --manifest-path probes/graduation/Cargo.toml --bin pn-tv-soak -- --ticks 4320 --hours 72
cargo run --release --manifest-path probes/graduation/Cargo.toml --bin pn-w1-w5-bench -- --iters 50
```

## Frame budget measurements

The benchmarks read wall-clock time for each frame.
A busy host can stop the test thread and raise `p99_us` above `BUDGET_120HZ_US`.
Run the tests with `--release`. Record the load average with each measurement.
If a budget fails, read the report in the assertion message and repeat the run at a lower load.

`W2-keystroke-isolation` thread CPU time for each keystroke:

| Build | CPU p50 | CPU maximum | Wall maximum | Load average |
|---|---|---|---|---|
| Debug | 1.6 ms | 3.2 ms | 164 ms | 33 to 46 |
| Release | 0.08 ms | 0.34 ms | 126 ms | 46 to 47 |

**Measured (Apple M5 Max, 18 cores, `pn-w1-w5-bench` with a temporary thread CPU clock).**
