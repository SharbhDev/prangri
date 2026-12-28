---
name: worktree-commit
description: Creates a detached Prangri Git worktree, verifies SSH-signed identity, runs workspace and pn-site checks, commits atomic changes, lands on origin/main, and cleans up the worktree.
---

# Prangri Worktree Commit Workflow

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

1. Fetch `origin/main` and create detached worktree `~/Knowledge/worktrees/prangri-<slug>`.
   Do not create a branch.
2. Confirm `user.name` equals `sarvex`, `user.email` equals `sarvex@tantrh.com`, `gpg.format` equals `ssh`, and `commit.gpgsign` equals `true`.
3. Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `srx-gui gates --json`, and `pn-site check --repo .`.
4. Stage only scoped files for one logical change and commit without `--no-verify` or `--no-gpg-sign`.
5. Rebase onto `origin/main`, push `HEAD:main` without force-push, fast-forward `./prangri`, and remove the temporary worktree.
   Always land on `origin/main`. Do not open a pull request. Do not push any other ref.
