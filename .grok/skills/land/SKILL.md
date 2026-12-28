---
name: land
description: "Land verified changes on origin/main from a detached worktree."
disable-model-invocation: true
---

Arguments: `<argument>` (optional `<slug>`, optional `--reviewed-head <40-hex>`).

1. Confirm you are inside a detached worktree (`${SRX_WORKTREE_ROOT:-../worktrees}/prangri-<slug>`).
   Do not create a branch. Do not open a pull request.
2. Run `cargo xtask hook pre-commit`.
   If you edited `crates/pn-site/` or site-rendered docs, also run `cargo xtask site check`.
3. Run a cold-context review on `git diff origin/main..HEAD`.
   Skip this step only when `--reviewed-head` matches live `git rev-parse HEAD`.
4. Stage only task-scoped files.
   Commit with a DCO 1.1 trailer: `git commit -s -m "<type>(<scope>): <summary>"`.
   Use author `sarvex <sarvex@tantrh.com>`. Do not add agent trailers.
   Sign commits on `main` and tags with SSH (`commit.gpgsign=true`).
   Never pass `--no-verify`.
5. Fetch `origin` and rebase onto `origin/main`.
   Always land on `origin/main`. Push `origin HEAD:main` without force-push.
   Do not push a named branch.
   Verify the signature with `git log -n 1 --format=fuller --show-signature`.
6. Remove any temporary worktree with `git worktree remove <path>` and run `git worktree prune`.

<!-- srx:door:generated -->
