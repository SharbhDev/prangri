---
diataxis: howto
scope: shipped_001
paths:
  - ".srx/abi-golden.yaml"
  - "crates/pn-shell/src/gates/mod.rs"
symbols:
  - "srx-gui"
  - "cargo xtask abi check"
  - "cargo xtask docs check"
diagnostics:
  - "G17-adaptive-fidelity"
  - "G18-optical-safety"
---
# Cookbook: Verify C11 ABI and Onboarding Katas

* **Author:** Sarvex Jatasra
* **Version:** `0.0.1`
* **Status:** Active Canon
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-27
* **References:** [Learn Index](./README.md) | [Quickstart](./quickstart.md) | [Cookbook: Gates](./cookbook-gates.md)

Use this cookbook to verify `.srx/abi-golden.yaml` C11 ABI stability, inspect live gates, and run all ten katas offline.
Every command uses stable Rust `1.92.0+` with zero external tool downloads.

## Prerequisites

* Clone `prangri` and install stable Rust `1.92.0+`.
* Check your Rust toolchain version first.

```sh verify=external
rustup --version
```

```sh verify=output
rustup 1.28.0
```

## Step 1: Verify the Golden C11 ABI

Run the ABI golden verifier to confirm zero drift against `.srx/abi-golden.yaml`:

```sh verify=cmd
cargo xtask abi check
```

## Step 2: Run the Live Gate Suite

Run the pure-Rust gate runner across the toolkit oracle crates:

```sh verify=cmd
cargo run -p pn-shell --bin srx-gui -- gates
```

## Step 3: Verify All Onboarding Katas

Run all five offline `rustc_test` katas inside `.srx/learn-scratch/`:

```sh verify=cmd
cargo xtask learn check --all
```

## Step 4: Verify Documentation Rules

Confirm ASD-STE100 style rules, headers, and generated markers:

```sh verify=cmd
cargo xtask docs check
```

## Next Steps

* Practice [Onboarding Katas](./katas.yaml) in `.srx/learn-scratch/`.
* Return to the [Prangri Learning Hub](./README.md) or [Cookbook: Gates](./cookbook-gates.md).
