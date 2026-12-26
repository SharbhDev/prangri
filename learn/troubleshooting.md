---
diataxis: troubleshooting
scope: shipped_001
paths:
  - ".srx/abi-golden.yaml"
  - "REUSE.toml"
  - "crates/pn-xtask/src/hook.rs"
symbols:
  - "cargo xtask abi check"
  - "cargo xtask docs check"
  - "SRX_SN_BIN"
  - "SRX_CORE_BACKEND"
diagnostics:
  - "G14-sbc-workloads"
  - "G18-optical-safety"
---
# Prangri Troubleshooting Guide

* **Author:** Sarvex Jatasra
* **Version:** `0.0.1`
* **Status:** Active Canon
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-26
* **References:** [Learn Index](./README.md) | [Quickstart](./quickstart.md) | [Cookbook: Gates](./cookbook-gates.md)

Use this guide to fix ABI, license, hook, and optional Shulni parity errors.
Each card lists the exact error, the cause, the fix steps, and one verify command.

## ABI Golden Drift

<a id="ABI_DRIFT"></a>

### 1. Exact Error

```sh verify=output
abi check failed: header digest mismatch in .srx/abi-golden.yaml
# Exit code: 1
```

### 2. Cause

A Wave 2 or Wave 3 C11 header changed without updating `.srx/abi-golden.yaml`.
The ABI gate blocks accidental layout or export drift.

### 3. Fix

1. Review the header diff to confirm the ABI change is intentional.
2. Run `cargo xtask abi sync` to update `.srx/abi-golden.yaml`.
3. Re-run `cargo xtask abi check` before you commit.

### 4. Verify

```sh verify=cmd
cargo xtask abi check
```

```sh verify=output
OK: abi check passed.
```

## Missing `REUSE.toml` Coverage

<a id="REUSE_MISSING"></a>

### 1. Exact Error

```sh verify=output
pre-commit failed: tracked file is not covered by REUSE.toml
# Exit code: 1
```

### 2. Cause

A newly tracked file sits outside the explicit path globs in `REUSE.toml`.
Prangri rejects bare catch-all globs to enforce `Apache-2.0` licensing.

### 3. Fix

1. Move the file into an approved directory such as `learn/` or `crates/`.
2. Or add an explicit path entry inside `REUSE.toml` with the matching SPDX identifier.
3. Re-run `cargo xtask docs check` after the edit.

### 4. Verify

```sh verify=cmd
cargo xtask docs check
```

```sh verify=output
OK: docs check passed.
```

## Missing DCO `Signed-off-by:` Trailer

<a id="DCO_MISSING"></a>

### 1. Exact Error

```sh verify=output
commit-msg failed: missing Signed-off-by: trailer.
# Exit code: 1
```

### 2. Cause

The commit message lacks a DCO 1.1 `Signed-off-by: Name <email>` trailer.
The local `.githooks/commit-msg` hook rejects unsigned DCO commits.

### 3. Fix

1. Run `git commit -s` to append your DCO trailer.
2. Confirm `git config user.name` and `git config user.email` match your identity.
3. Push only after local hooks pass.

### 4. Verify

```sh verify=external
git log -n 1 --format=%B
```

```sh verify=output
Signed-off-by: Your Name <you@example.com>
```

## Optional `SRX_SN_BIN` Missing

<a id="SRX_SN_BIN_MISSING"></a>

### 1. Exact Error

```sh verify=output
features `link-wave2`/`link-wave3` require SRX_SN_BIN pointing to the `srx-sn` binary
# Exit code: 101
```

### 2. Cause

You enabled optional Wave 2/3 FFI linking without setting `SRX_SN_BIN`.
Standalone pure-Rust tests do not need `SRX_SN_BIN` or `SRX_CORE_BACKEND`.

### 3. Fix

1. Run the standalone suite (`srx-gui gates --json`) if you do not edit `.sn` ABI files.
2. Otherwise build `srx-sn` from `SharbhDev/shulni` and set `SRX_SN_BIN` to that binary.
3. Re-run the Wave 2/3 parity test with `SRX_CORE_BACKEND=dual`.

### 4. Verify

```sh verify=cmd
cargo run --bin srx-gui -- gates --json
```

```sh verify=output
# Exit code: 0 with 22/22 gates passed
```
