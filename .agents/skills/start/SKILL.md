---
name: start
description: "Start a detached worktree and run baseline Prangri checks."
disable-model-invocation: true
---

1. Create a detached worktree from `origin/main`:
   ```sh
   git fetch origin
   git worktree add --detach "${SRX_WORKTREE_ROOT:-../worktrees}/prangri-<slug>" origin/main
   ```
   Do not create a task branch.
2. Install local Git hooks with `cargo xtask install-hooks`.
3. Confirm `user.name` equals `sarvex` and `user.email` equals `sarvex@tantrh.com`.
   Keep `gpg.format=ssh` and `commit.gpgsign=true`.
4. Run `cargo xtask agents check` and `cargo xtask gates check` before making edits.
5. Read [learn/quickstart.md](./learn/quickstart.md) for standalone pure-Rust checks.

<!-- srx:door:generated -->
