# Prangri Development Workflows and Verification Gates

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Workflow
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-22
* **References:** [AGENTS.md](../AGENTS.md) | [CONTRIBUTING.md](../CONTRIBUTING.md) | [ADR-0005](../adr/0005-namespace-and-governance.md) | [Plan Backlog](../plan/README.md)

This document defines the local worktree workflow, deterministic verification gates, cold-context review discipline, and SHA-pinned CI pipeline for **Prangri (`pn`)**.

---

## 1. End-to-End Change Lifecycle

```mermaid
flowchart LR
    WT["Dedicated Worktree"] --> EDIT["Scoped Atomic Edit"]
    EDIT --> HOOK["Pre-Commit Checks"]
    HOOK --> CI["CI: Rust, SBC, Site, Deny"]
    CI --> REV["Cold-Context Review"]
    REV --> SIGN["SSH-Signed Commit"]
    SIGN --> PUSH["Rebase + Push origin/main"]
```

1. **Isolate in a dedicated worktree:** Create detached worktree `~/Knowledge/worktrees/prangri-<slug>` from `origin/main`. Do not create task branches. Never use `/tmp` or share concurrent edits inside a primary checkout.
2. **Keep commits atomic and SSH-signed:** Group one logical change per commit. Verify `user.name` (`sarvex`), `user.email` (`sarvex@tantrh.com`), `gpg.format=ssh`, and `commit.gpgsign=true` before committing. Never pass `--no-gpg-sign` or `--no-verify`. Do not add agent trailers.
3. **Deterministic gates govern advisory review:** Deterministic checks (`Bucket D`: `cargo test`, `clippy`, `UBSan`, `pn-diff`, `pn-site check`, `cargo-deny`) always override advisory cold-context review (`Bucket N`).
4. **Rebase, push, and clean up:** Fetch `origin/main`, rebase cleanly, push `HEAD:main` without force-push, fast-forward the local submodule checkout, and remove the temporary worktree. Always land on `origin/main`. Do not create a branch or pull request.

---

## 2. Self-Enforcing Governance via `pn-site check`

Instead of duplicating Sharbh's seven-tool `xtask` suite, Prangri folds repository governance directly into `crates/pn-site`:

| Check | What It Enforces |
| :--- | :--- |
| Zero client code | Fails if any `.js`, `.mjs`, or `.wasm` file exists in repo or site output. |
| Security & CSP | Enforces `script-src 'none'`, `frame-ancestors 'none'`, zero inline handlers, and email protection markers. |
| Plan DAG integrity | Parses `<!-- srx:plan:meta -->` TOML blocks across `plan/`, checks unique keys, valid `epic`/`depends_on` refs, and zero cycles. |
| ASD-STE100 headers | Confirms required `Author`, `Version`, `Status`, and `Standard` headers in canon Markdown directories. |
| Brand token parity | Verifies `brand/tokens.toml` primary hex anchors match `brand/themes/prangri.toml`. |
| Link, title, and size caps | Verifies `0` broken links, unique `<title>`, `<= 153,600 B` gzip/page, and `<= 12 MiB` site total. |

---

## 3. CI Jobs (`ci.yml` and `ci-macos.yml`)

| Job | Runner | Purpose |
| :--- | :--- | :--- |
| `sbc-parity` | `ubuntu-latest`, `macos-latest` (`ci-macos.yml`) | Enforces `<= 300 LOC` `probes/sbc/main.c`, clones **SHA-pinned** `Tantrh/shulni` with target cache, verifies byte-exact `sbc.h` (`G16`), and runs UBSan harness. |
| `rust-workspace` | `ubuntu-latest`, `macos-latest` (`ci-macos.yml`) | Runs `fmt`, `clippy -D warnings`, debug/release tests, `srx-sbc workloads --json`, and the `20`-gate `srx-gui gates --json` suite. |
| `supply-chain` | `ubuntu-latest` | Runs `cargo-deny check` on workspace `deny.toml`. |
| `site-check` | `ubuntu-latest` | Runs `fmt`, `clippy`, release tests, `pn-site check --repo .`, and `cargo-deny` on `pn-site`. |
| `website` (`website.yml`) | `ubuntu-latest` | Runs independently on site-path pushes with `cancel-in-progress: false`; deploys `prangri-web` and verifies live routes, CSP headers, and `git_sha`. |
| `pages` (`pages.yml`) | `ubuntu-latest` | Runs independently on site-path pushes with `cancel-in-progress: false`; deploys the GitHub Pages mirror (`tantrh.github.io/prangri`) and verifies live routes and `git_sha`. |

`ci-macos.yml` runs the macOS legs of `sbc-parity`, `rust-workspace`, and `pn-ffi-desktop-host`. It uses its own concurrency group, so macOS jobs do not block Linux or Windows results. A running macOS run finishes. A newer run waits and replaces an older waiting run.

---

## 4. Local Hook Installation

Run inside any Prangri worktree to enable lightweight POSIX hook trampolines (`.githooks/pre-commit` and `.githooks/pre-push`):

```sh
git config core.hooksPath .githooks
```

Hooks run fast checks locally (`fmt`, `pn-site check`, or full test sweep on push) and never mutate staged files automatically.

`.githooks/pre-push` calls `cargo xtask hook pre-push`. This command runs Clippy and tests for the workspace and for each standalone manifest in `STANDALONE_MANIFESTS`, then runs `pn-site check`. Probe tests run with `--release`. Standalone builds share `target/pre-push` when `CARGO_TARGET_DIR` is not set. `PRE_PUSH_TEST_SKIP` lists manifests with a known test failure and the issue that tracks it.

---

## 5. Canonical `srx-flow` Delegation and `/fix` Pipeline

Prangri delegates `cargo xtask flow` and `cargo xtask agents render|check` to the canonical zero-dependency `srx-flow` binary specified in [Sharbh unified `/fix` workflow design](https://github.com/Tantrh/sharbh/blob/main/design/fix.md).
The four maintenance doors stay separate:

* `/fix`: Run read-only intake (`validate-intake --profile prangri`), read-only PR audit (`pr inspect` and pinned `pr review`), or clean-room `prangri-fix-<n>-<slug>` fixes.
* `/triage`: Classify failing checks and GitHub issues into `OracleDrift`, `AbiMismatch`, `SteViolation`, `BudgetExceeded`, `CspLeak`, or `HardwarePending`.
* `/review`: Run strictly read-only invariant checks (including `--pr <n>` via `pr inspect --diff`).
* `/land`: Run `pre-commit`, `site check`, DCO 1.1 + SSH-signed commit, rebase, push `HEAD:main`, and worktree cleanup (supporting `--reviewed-head <40-hex>`). Always land on `origin/main`. Do not create a branch.
