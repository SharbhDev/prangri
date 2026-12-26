# Prangri Intern Onboarding Guide

* **Author:** Sarvex Jatasra
* **Version:** `0.0.1`
* **Status:** Active Canon
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-26
* **References:** [Learn Index](./README.md) | [Quickstart](./quickstart.md) | [CONTRIBUTING.md](../CONTRIBUTING.md) | [AGENTS.md](../AGENTS.md)

This guide walks new contributors from a fresh fork to a verified DCO-signed commit in Prangri.

## 1. Set Up a Branch or Portable Worktree

1. Work on a feature branch in your fork, or create a portable worktree from `origin/main`:

   ```sh
   git worktree add -b feat/<slug> "${SRX_WORKTREE_ROOT:-../worktrees}/prangri-<slug>" origin/main
   ```

2. Install local Git hooks:

   ```sh
   cargo xtask install-hooks
   ```

3. Verify your Git identity (`user.name` and `user.email`):

   ```sh
   git config user.name
   git config user.email
   ```

   External fork contributors may leave SSH commit signing optional.
   Maintainers keep `gpg.format=ssh` and `commit.gpgsign=true` on `main` and release tags.

## 2. Run Your First Checks

```sh
cargo run --bin srx-gui -- gates --json
cargo test --workspace
cargo xtask docs check
cargo xtask plan check
cargo xtask agents check
cargo xtask gates check
```

## 3. Safe First Contributions

* Pick an open task from [plan/README.md](../plan/README.md).
* Read a small pure-Rust module under `crates/pn-layout` or a `.sn` module under `wave2/layout/`.
* Run `cargo xtask hook pre-commit` before every atomic commit.
* Commit with `git commit -s` so the DCO 1.1 `Signed-off-by:` trailer passes `commit-msg`.
* Never pass `--no-verify`, and never commit `.js` or `.mjs` files outside scoped island builds.
