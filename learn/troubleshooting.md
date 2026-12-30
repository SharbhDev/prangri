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
2. Otherwise build `srx-sn` from `Tantrh/shulni` and set `SRX_SN_BIN` to that binary.
3. Re-run the Wave 2/3 parity test with `SRX_CORE_BACKEND=dual`.

### 4. Verify

```sh verify=cmd
cargo run --bin srx-gui -- gates --json
```

```sh verify=output
# Exit code: 0 with 23/23 gates passed
```

## First-Hour Error: `missing_toolchain`

<a id="FIRST_HOUR_MISSING_TOOLCHAIN"></a>

### 1. Exact Error

```sh verify=output
"error_class": "missing_toolchain"
```

### 2. Cause

Stable Rust `1.92.0+` or `cargo` is missing from `PATH`.

### 3. Fix

Install stable Rust with `rustup` and confirm the toolchain version.

### 4. Verify

```sh verify=external
rustup --version
```

## First-Hour Error: `crate_resolve`

<a id="FIRST_HOUR_CRATE_RESOLVE"></a>

### 1. Exact Error

```sh verify=output
"error_class": "crate_resolve"
```

### 2. Cause

Cargo cannot resolve `pn-kit` with feature `window` or its alpha version.

### 3. Fix

Run `cargo add pn-kit --features window --vers <alpha>` with a published alpha version, or build from this repository.

### 4. Verify

```sh verify=external
cargo check --manifest-path crates/pn-kit/Cargo.toml --features window
```

## First-Hour Error: `missing_display`

<a id="FIRST_HOUR_MISSING_DISPLAY"></a>

### 1. Exact Error

```sh verify=output
"error_class": "missing_display"
```

### 2. Cause

No live display server is active, or the run used `--headless-smoke`.
Headless smoke never records `"status": "ok"`.

### 3. Fix

Start the program inside a graphical desktop session, or wrap Linux CI runs in `xvfb-run -a`.

### 4. Verify

```sh verify=external
cargo run --manifest-path crates/pn-desktop/Cargo.toml --bin pn-gui -- --headless-smoke --receipt /tmp/pn-first-hour.json
```

## First-Hour Error: `window_init`

<a id="FIRST_HOUR_WINDOW_INIT"></a>

### 1. Exact Error

```sh verify=output
"error_class": "window_init"
```

### 2. Cause

The `winit` event loop or `softbuffer` surface failed to initialize on the host desktop.

### 3. Fix

Install Linux X11 or Wayland libraries and verify the session supports software surface presentation.

### 4. Verify

```sh verify=external
cargo test --manifest-path crates/pn-desktop/Cargo.toml
```

## First-Hour Error: `input_unhandled`

<a id="FIRST_HOUR_INPUT_UNHANDLED"></a>

### 1. Exact Error

```sh verify=output
"error_class": "input_unhandled"
```

### 2. Cause

The window presented a frame, but pointer click or ASCII key input did not reach the focused widget.

### 3. Fix

Click inside the `ButtonBar` bounds to focus it before pressing keys or asserting `WidgetAction::Activated`.

For the `--scripted-input` mode, read `error_code`. `PN-FH-INPUT-BACKEND` means the OS refused synthetic input. On macOS, give the terminal Accessibility permission. `PN-FH-POINTER-TIMEOUT`, `PN-FH-FOCUS-TIMEOUT`, and `PN-FH-ASCII-TIMEOUT` mean the OS did not deliver the event to the window in time. On X11 without a window manager, the scripted mode sets the X input focus on the window before it types.

### 4. Verify

```sh verify=external
cargo test --manifest-path crates/pn-kit/Cargo.toml --features window
```
