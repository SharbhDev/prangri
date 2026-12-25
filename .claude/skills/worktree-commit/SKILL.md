---
name: worktree-commit
description: Creates a dedicated Prangri Git worktree, verifies SSH-signed identity, runs workspace and pn-site checks, commits atomic changes, pushes to origin/main, and cleans up the worktree.
---

# Prangri Worktree Commit Workflow

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

1. Pull `origin/main` inside `./prangri` and create `~/Knowledge/worktrees/prangri-<slug>`.
2. Confirm `user.name` equals `Sarvex ☠ Jatasra`, `user.email` equals `sarvex.jatasra@gmail.com`, `gpg.format` equals `ssh`, and `commit.gpgsign` equals `true`.
3. Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `srx-gui gates --json`, and `pn-site check --repo .`.
4. Stage only scoped files for one logical change and commit without `--no-verify` or `--no-gpg-sign`.
5. Rebase onto `origin/main`, push without force-push, fast-forward `./prangri`, and remove the temporary worktree.
