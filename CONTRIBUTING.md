# Contributing to Prangri

* **Author:** Sarvex Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

## Getting Started

Read these files before opening a pull request:

* [learn/quickstart.md](./learn/quickstart.md) for the five-minute standalone quickstart.
* [learn/README.md](./learn/README.md) for role-based onboarding guides and key terms.
* [README.md](./README.md) for the project overview, honest metrics, and architecture.
* [AGENTS.md](./AGENTS.md) for clean-room rules, namespace boundaries, ASD-STE100 rules, and Git policy.
* [principles/README.md](./principles/README.md) for the ten normative principles.
* [design/workflows.md](./design/workflows.md) for the workflow lifecycle and CI gates.
* [CONDUCT.md](./CONDUCT.md) for community expectations.

## Local Branch, Worktree, and Hook Setup

1. Work on a branch inside your fork, or create a portable worktree outside the primary checkout:

   ```sh
   git worktree add -b feat/<slug> "${SRX_WORKTREE_ROOT:-../worktrees}/prangri-<slug>" origin/main
   ```

2. Install local Git hooks (zero external `srx-flow` binary required):

   ```sh
   cargo xtask install-hooks
   ```

3. Verify your Git identity (`user.name` and `user.email`):

   ```sh
   git config user.name
   git config user.email
   ```

   Any non-empty name and email are accepted on external forks.

## Required Verification Before Commit

Run the checks that match your changes inside your branch or worktree:

```sh
cargo xtask agents check
cargo xtask hook pre-commit
cargo run --bin srx-gui -- gates --json
cargo run --bin srx-sbc -- workloads --json
cargo test --workspace
```

When editing `crates/pn-site/` or site-rendered documentation, also run:

```sh
cargo fmt --manifest-path crates/pn-site/Cargo.toml -- --check
cargo clippy --manifest-path crates/pn-site/Cargo.toml --all-targets -- -D warnings
cargo test --release --manifest-path crates/pn-site/Cargo.toml
cargo run --release --manifest-path crates/pn-site/Cargo.toml -- check --repo .
```

## Commit and Signing Rules

* Every commit must include a DCO 1.1 `Signed-off-by: Name <email>` trailer (`git commit -s`). Zero CLA is required.
* **External fork contributors:** SSH commit signing is optional on pull requests.
* **Maintainers:** SSH commit and tag signing (`gpg.format=ssh`, `commit.gpgsign=true`) are enforced server-side on `main` and release tags.
* Make one atomic commit per logical change.
* Never pass `--no-verify`.
* Do not commit `.js`, `.mjs`, or generated proof PNG files outside scoped island builds.
* Write docs, comments, and error messages in ASD-STE100 Issue 9 style.
* Edit agent rules and front-doors only under `.agents/`, then run `cargo xtask agents render`.

## AI-Assisted Contributions

* Start with `/start` ([.agents/doors/start.md](./.agents/doors/start.md)) and finish with `/land` ([.agents/doors/land.md](./.agents/doors/land.md)).
* Review every AI-generated diff yourself before pushing.
* Keep `cargo xtask agents check` green across all six runtimes.
