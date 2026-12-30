---
diataxis: howto
scope: shipped_001
paths:
  - ".srx/abi-golden.yaml"
  - "crates/pn-shell/src/gates/mod.rs"
symbols:
  - "srx-gui"
  - "srx-sbc"
  - "cargo xtask abi check"
  - "cargo xtask docs check"
diagnostics:
  - "G14-sbc-workloads"
  - "G17-adaptive-fidelity"
  - "G18-optical-safety"
---
# Cookbook: Run Gates and Verify ABI

* **Author:** Sarvex Jatasra
* **Version:** `0.0.1`
* **Status:** Active Canon
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-26
* **References:** [Learn Index](./README.md) | [Quickstart](./quickstart.md) | [Troubleshooting](./troubleshooting.md)

Use this cookbook to run the 23 live gates, inspect SBC workloads, and check C11 ABI parity offline.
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

## Step 1: Run the 23 Live Verification Gates

Execute `srx-gui gates --json` to verify `G17-adaptive-fidelity`, `G18-optical-safety`, and all remaining live gates:

```sh verify=cmd
cargo run --bin srx-gui -- gates --json
```

```sh verify=output
# Exit code: 0 with all_passed: true
```

## Step 2: Check SBC Workloads and Theme Contrast

Run the pure-Rust SBC CLI for `G14-sbc-workloads` and quantized theme contrast checks:

```sh verify=cmd
cargo run --bin srx-sbc -- workloads --json
```

```sh verify=output
# Exit code: 0 with workload JSON
```

## Step 3: Verify C11 ABI Golden Manifest

Confirm all 20 Wave 2 and Wave 3 C11 headers match `.srx/abi-golden.yaml`:

```sh verify=cmd
cargo xtask abi check
```

```sh verify=output
OK: abi check passed.
```

## Step 4: Verify Docs and Reference Facts

Run offline doc, header, STE-100, and `refcheck` validation before you commit:

```sh verify=cmd
cargo xtask docs check
```

```sh verify=output
OK: docs check passed.
```
