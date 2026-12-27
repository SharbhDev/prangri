---
diataxis: howto
scope: shipped_001
paths:
  - ".srx/abi-golden.yaml"
  - "crates/pn-sbc/Cargo.toml"
symbols:
  - "cargo xtask abi check"
  - "cargo xtask sbom"
  - "cargo xtask site check"
  - "cargo xtask learn"
diagnostics:
  - "G17-adaptive-fidelity"
---
# Cookbook: Verify SBC Budgets, SBOM, and Site

* **Author:** Sarvex Jatasra
* **Version:** `0.0.1`
* **Status:** Active Canon
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-27
* **References:** [Learn Index](./README.md) | [Quickstart](./quickstart.md) | [Cookbook: Morph](./cookbook-morph.md)

Use this cookbook to verify `.srx/abi-golden.yaml`, SPDX SBOM integrity, onboarding katas, and static portal builds.
Every command runs locally with stable Rust `1.92.0+`.

## Prerequisites

* Clone `prangri` and install stable Rust `1.92.0+`.
* Check your Rust toolchain version first.

```sh verify=external
rustup --version
```

```sh verify=output
rustup 1.28.0
```

## Step 1: Verify Golden C11 ABI

Confirm Wave 2 and Wave 3 C11 headers match `.srx/abi-golden.yaml`:

```sh verify=cmd
cargo xtask abi check
```

## Step 2: Check SPDX 2.3 SBOM

Verify the software bill of materials matches workspace dependencies:

```sh verify=cmd
cargo xtask sbom --check
```

## Step 3: List Onboarding Katas

Confirm all ten offline `rustc_test` katas are registered:

```sh verify=cmd
cargo xtask learn list
```

## Step 4: Verify Static Portal Outputs

Build and verify website and GitHub Pages static outputs offline:

```sh verify=cmd
cargo xtask site check
```

## Next Steps

* Practice [Onboarding Katas](./katas.yaml) in `.srx/learn-scratch/`.
* Return to the [Learn Index](./README.md) or [Cookbook: Gates](./cookbook-gates.md).
