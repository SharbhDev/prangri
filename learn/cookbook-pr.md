---
diataxis: howto
scope: shipped_001
paths:
  - ".srx/abi-golden.yaml"
  - "crates/pn-shell/src/gates/mod.rs"
symbols:
  - "srx-gui"
  - "cargo xtask abi check"
  - "cargo xtask learn"
diagnostics:
  - "G17-adaptive-fidelity"
  - "G18-optical-safety"
---
# Cookbook: Land Your First Signed Change in 15 Minutes

* **Author:** Sarvex Jatasra
* **Version:** `0.0.1`
* **Status:** Active Canon
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-28
* **References:** [Learn Index](./README.md) | [Quickstart](./quickstart.md) | [Cookbook: Gates](./cookbook-gates.md)

Use this cookbook to prepare a detached worktree, run offline toolkit checks, and land a signed DCO change on `origin/main`.
All commands run locally with stable Rust `1.92.0+`.

## Prerequisites

* Clone `Tantrh/prangri`, then install stable Rust `1.92.0+`.
* Check your Rust toolchain version first.
* Create a detached worktree from `origin/main`. Do not create a task branch.

```sh verify=external
rustup --version
```

```sh verify=output
rustup 1.28.0
```

## Step 1: Install Hooks and Run ABI Checks

Install repository Git hooks and verify golden C11 ABI parity:

```sh verify=cmd
cargo xtask install-hooks
```

```sh verify=cmd
cargo xtask abi check
```

## Step 2: Verify Documentation and List Twelve Katas

Check ASD-STE100 rules and list all twelve local katas:

```sh verify=cmd
cargo xtask docs check
```

```sh verify=cmd
cargo xtask learn list
```

## Step 3: Check Excluded Flagship and Site Crates

Test excluded crates directly with `--manifest-path`:

```sh verify=external
cargo test --manifest-path crates/pn-flagship/Cargo.toml
```

## Step 4: Commit with DCO Sign-Off

Stage only your owned files and commit with `-s`:

```sh verify=external
git add <owned-paths>
git commit -s -m "docs(learn): describe your change"
```

Rebase onto `origin/main` and push `HEAD:main`. Do not open a pull request.

## Next Steps

* Practice [Onboarding Katas](./katas.yaml) in `.srx/learn-scratch/`.
* Return to the [Prangri Learning Hub](./README.md) or [Cookbook: ABI](./cookbook-abi.md).
