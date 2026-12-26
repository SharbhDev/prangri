# Prangri Developer Engineering Guide

* **Author:** Sarvex Jatasra
* **Version:** `0.0.1`
* **Status:** Active Canon
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-26
* **References:** [Learn Index](./README.md) | [CONTRIBUTING.md](../CONTRIBUTING.md) | [ABI Spec](../specs/abi.md) | [Seam Spec](../specs/seam.md) | [Web Spec](../specs/web.md)

This guide covers daily engineering work across the ten zero-dependency Rust oracle crates, Wave 2/3 Shulni (`.sn`) modules, `pn-xtask`, and `pn-site`.

## 1. Workspace Boundaries

* All ten runtime crates (`pn-core`, `pn-diff`, `pn-layout`, `pn-platform`, `pn-render`, `pn-sbc`, `pn-seam`, `pn-shell`, `pn-web`, `pn-widgets`) enforce `#![forbid(unsafe_code)]` with zero external Cargo dependencies.
* Excluded crates: `pn-site` (static docs portal), `pn-arcade` / `pn-arcade-sys` (maintenance-mode WebGL2 arcade), `pn-island` / `pn-island-sys` (SBC studio island), `pn-ffi` (C11 ABI leaf), and `pn-xtask` (zero-dependency automation).
* Out-of-workspace `fuzz/` houses `libfuzzer-sys` harnesses for hostile input boundaries.

## 2. Changing a Wave 2 or Wave 3 Shulni (`.sn`) Module

1. Edit `wave2/<mod>/<mod>.sn` or `wave3/<pkg>/src/*.sn`.
2. Format and type-check with the pinned `srx-sn` compiler from [SharbhDev/shulni](https://github.com/SharbhDev/shulni) (optional for pure-Rust PRs).
3. Regenerate the tracked C11 ABI header and verify `diff -u` is empty in CI.
4. Update the C11 harness and run under `-std=c11 -pedantic-errors -Wall -Wextra -Werror -ffp-contract=off -fsanitize=undefined`.

## 3. Verification Loop

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run --bin srx-sbc -- workloads --json
cargo run --bin srx-gui -- gates --json
cargo xtask agents check
cargo xtask site check
```

Commit with a DCO 1.1 trailer (`git commit -s`). See [CONTRIBUTING.md](../CONTRIBUTING.md) for fork and maintainer signing rules.
