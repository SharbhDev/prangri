---
name: land
description: "Verify changes, commit with DCO and SSH signing, rebase, push, and clean worktree."
disable-model-invocation: true
---

Arguments: `<argument>` (`<slug>`, optional `--reviewed-head <40-hex>`).

1. Confirm you are inside `~/Knowledge/worktrees/prangri-<slug>`.
2. Run `cargo xtask hook pre-commit` and `cargo xtask site check`.
3. Run a cold-context pre-land review on `git diff origin/main..HEAD`.
   Skip this duplicate review only when `--reviewed-head` matches live `git rev-parse HEAD`.
4. Stage only task-scoped files. Create an atomic SSH-signed commit with `git commit -s -m "<type>(<scope>): <summary>"` (DCO 1.1).
   Never pass `--no-verify` or `--no-gpg-sign`.
5. Fetch `origin`, rebase onto `origin/main`, push without force-push, and verify signature with `git log -n 1 --format=fuller --show-signature`.
6. Remove the finished worktree with `cargo xtask flow cleanup <slug>`.

<!-- srx:door:generated -->
