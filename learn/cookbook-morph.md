---
diataxis: howto
scope: shipped_001
paths:
  - "Cargo.toml"
  - ".srx/gates.yaml"
symbols:
  - "cargo xtask gates check"
  - "cargo xtask docs check"
  - "cargo xtask learn"
diagnostics:
  - "G17-adaptive-fidelity"
  - "G18-optical-safety"
---
# Cookbook: Verify Gates, Morph, and Katas

* **Author:** Sarvex Jatasra
* **Version:** `0.0.1`
* **Status:** Active Canon
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-27
* **References:** [Learn Index](./README.md) | [Quickstart](./quickstart.md) | [Cookbook: ABI](./cookbook-abi.md)

Use this cookbook to validate `.srx/gates.yaml`, inspect morph probes, and verify all ten onboarding katas offline.
Every command runs locally with stable Rust `1.92.0+` and zero external tool downloads.

## Prerequisites

* Clone `prangri` and install stable Rust `1.92.0+`.
* Check your Rust toolchain version first.

```sh verify=external
rustup --version
```

```sh verify=output
rustup 1.28.0
```

## Step 1: Validate Gates Manifest

Check `.srx/gates.yaml` and zero-entitlement invariants:

```sh verify=cmd
cargo xtask gates check
```

## Step 2: Emit Morph Probe Diagnostics

Inspect adaptive fidelity morph probe diagnostics as JSON:

```sh verify=cmd
cargo run -p pn-shell --bin srx-gui -- morph-probe --json
```

## Step 3: List Onboarding Katas

Confirm all ten offline `rustc_test` katas are registered:

```sh verify=cmd
cargo xtask learn list
```

## Step 4: Verify Documentation Rules

Confirm ASD-STE100 headers, links, ABI checks, and refcheck rules:

```sh verify=cmd
cargo xtask docs check
```

## Next Steps

* Practice [Onboarding Katas](./katas.yaml) in `.srx/learn-scratch/`.
* Continue to [Cookbook: SBC](./cookbook-sbc.md) or return to the [Learn Index](./README.md).
