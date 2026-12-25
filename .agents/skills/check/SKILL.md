---
name: check
description: "Run Prangri workspace, xtask, gate, and static site verification checks."
disable-model-invocation: true
---

Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
Run `cargo run --bin srx-sbc -- workloads --json` and `cargo run --bin srx-gui -- gates --json`.
Run `cargo xtask docs check`, `cargo xtask plan check`, `cargo xtask agents check`, `cargo xtask gates check`, and `cargo xtask site check`.

<!-- srx:door:generated -->
