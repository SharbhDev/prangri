# Prangri Agent Automation

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

This directory holds canonical agent rules, front-door commands, and hook configs.
Seven coding-agent runtimes share these projections: `Claude Code`, `Codex`, `Cursor`, `Gemini CLI`, `OpenCode`, `Antigravity`, and `Grok Build`.

## Layout

* `.agents/rules/prangri.md` — canonical workspace rules projected to `AGENTS.md`, `GEMINI.md`, `.claude/rules/prangri.md`, `.cursor/rules/prangri.mdc`, and `.grok/rules/prangri.md`.
* `.agents/doors/*.md` — thirteen canonical workflow doors (`brainstorm`, `check`, `fix`, `hyperplan`, `land`, `map`, `report`, `review`, `scout`, `ship`, `spec`, `start`, `triage`).
* `.agents/skills/*/SKILL.md` — projected door skills plus three hand-authored skills (`worktree-commit`, `dossier-audit`, `wave2-abi`).
* `.agents/hooks.yaml` — canonical hook declaration mapped to `cargo xtask hook`.
* `.grok/` — native Grok Build rules, commands, skills, and hooks for Terminal UI sessions.

## Sync Commands

```sh
cargo xtask agents render
cargo xtask agents check
```

Grok Build loads project files after folder trust. Run `grok inspect` to list discovered rules, skills, and hooks.
