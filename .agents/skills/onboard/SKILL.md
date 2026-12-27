---
name: onboard
description: "Read-only onboarding tour for Prangri layout, quickstart, and local katas."
disable-model-invocation: true
---

This command is read-only. Do NOT edit files, create branches, or run `git commit`.

1. Summarize the Prangri layout:
   - `crates/pn-core/` and `crates/pn-widgets/`: layout, theme, safety capsule, and widget logic.
   - `crates/pn-shell/`: live gates (`srx-gui`), SBC checks (`srx-sbc`), and reference catalog.
   - `crates/pn-xtask/`: zero-dependency docs, ABI, agents, gates, and kata automation.
   - `crates/pn-site/`: static portal generator for `prangri.dev` and `gh-pages`.
   - `learn/`: quickstart, persona handbooks, troubleshooting cards, cookbooks, and katas.
2. Run read-only checks to orient the contributor:
   ```sh
   cargo xtask learn list
   cargo xtask learn next
   ```
3. Point the contributor to `learn/quickstart.md` for the five-minute smoke check.
4. Explain that `.srx/learn-scratch/` is a gitignored local scratch workspace that keeps `git status` clean. It is NOT an OS security sandbox.
5. List the exact next commands:
   - `cargo xtask learn start <id>` to copy starter files into `.srx/learn-scratch/<id>/`.
   - `cargo xtask learn check <id>` to verify edits with `rustc --test`.
   - `/start <slug>` when ready to create a branch or worktree and edit repository files.

<!-- srx:door:generated -->
