# Prangri Workspace Rules

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

## 1. Product Posture and Layered Shulni Evolution

* Build **Prangri (`pn`)** as the Left Wing GUI toolkit of the Sharbh Trinity (`Sharbh` center ADE, `Shulni` Right Wing language, `Prangri` Left Wing GUI toolkit).
* Keep core code under the `Apache-2.0` license (`LICENSE`) with DCO 1.1 `Signed-off-by:` trailers (zero CLA). Zero embedded commercial fees.
* Allow only permissive Cargo dependencies (`MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Unlicense`, `CC0-1.0`, `Apache-2.0 WITH LLVM-exception`).
* Do not copy copyleft (`GPL`, `AGPL`, `LGPL`, `MPL-2.0`, `EPL`), proprietary, or source-available code, prompts, shaders, fonts, or templates.
* Keep the ten runtime crates zero-dependency and `#![forbid(unsafe_code)]` until upstream Shulni compiler prerequisites (`SN-PREREQ-1..3`) pass. Isolate future `.sn` C11 `extern "C"` and OS leaves inside one `#![deny(unsafe_code)]` crate (`pn-ffi`) per [ADR-0004](./adr/0004-shulni-evolution.md).
* Keep opt-in desktop leaf crates inside `crates/pn-ffi --features desktop-host` under `crates/pn-ffi/deny.desktop-host.toml`, leaving default `pn-ffi` zero-dependency per [ADR-0013](./adr/0013-desktop-host-and-staged-shulni.md).
* Keep **one authoritative implementation per module**: once a `.sn` module clears dual-run parity across all gates and rollback soak, delete the duplicate Rust logic immediately.
* Never block Sharbh Track A (`v0.1.0`–`v0.4.0` on `gpui 0.3.x`).

## 2. Canonical Verdict Tiers and Dossier Rules

Assign exactly one verdict tier to each external toolkit in `dossiers/<slug>/README.md`:

* **`Foundation`:** Selective permissive reuse, interim host, or clean-room architectural reference.
* **`Supersede`:** Build clean-room pure-Rust / Shulni (`.sn`) replacement with lower footprint or stronger security boundaries.
* **`Interop`:** Optional external target invoked out-of-process only.
* **`Disqualified`:** Exclude from code, schema, font, or runtime linkage due to proprietary, copyleft, or commercial embedded fee terms.

Every dossier MUST include: unique `# H1` title, ASD-STE100 header, multi-surface audit, `## How Prangri Surpasses or Uses This` (3 subsections), and all six frameworks (`SWOT Analysis`, `STRIDE Threat Model`, `Competitive Positioning and TCO`, `Jobs-to-be-Done, Personas, and Switching Costs`, `Failure-Mode and Effects Analysis (FMEA)`, `Go-to-Market (GTM) Strategy`).

## 3. Namespace, Brand, Automation, and Site Governance

* Use `pn-*` for portable toolkit crates/types and `srx-*` for Sharbh host binaries and adapters ([ADR-0005](./adr/0005-namespace-and-governance.md)).
* Standardize spelling to `Prangri` and `Shulni`. Confine classical mythology to origin/iconography sections.
* Keep brand documentation inside `brand/DESIGN.md` and `brand/ICONOGRAPHY.md` (do not create `design/brand.md`). Keep `brand/themes/prangri.toml` synchronized with `brand/tokens.toml`.
* Edit agent rules and doors strictly under `.agents/` (`13` doors, `3` hand-authored skills); run `cargo xtask agents render` to project `AGENTS.md`, `GEMINI.md`, and Core 7 runtime files.
* **Pure-Rust tooling only:** Do not invoke ad-hoc `python`, `python3`, `ruby`, `perl`, `node`, or `php` one-liners for validation, parsing, or automation. Use `cargo xtask`, Rust tools, or minimal POSIX utilities.
* Run `cargo xtask docs check`, `cargo xtask plan check`, `cargo xtask agents check`, `cargo xtask gates check`, `cargo xtask changelog check`, and `cargo xtask site check` before commits.
* Check role-based onboarding and architecture guides under `learn/`.
* Run `pn-site check --repo .` as the self-enforcing governance gate: zero `.js`/`.mjs`/`.wasm`, zero broken links, unique `<title>`, valid acyclic `plan/` DAG, required ASD-STE100 headers, and brand token parity.
* Tag every performance, memory, or bundle metric as **`Target`** or **`Measured (<hardware>, <command>)`**.
* Restrict Mermaid diagrams to `flowchart TD` or `flowchart LR` with quoted short labels (`<= 30` chars LR / `<= 44` chars TD), no `<`, and no directives.

## 4. ASD-STE100 Issue 9 Writing Standard

* Write all docs, specs, ADRs, skills, CLI help text, and error messages in ASD-STE100 Issue 9 style.
* Keep procedural sentences to 20 words and descriptive sentences to 25 words.
* Use active voice and simple tenses. Remove contractions, idioms, filler verbs (`utilize`, `leverage`, `ensure`), and promotional adjectives.
* Add `* **Author:**`, `* **Version:**`, `* **Status:**`, and `* **Standard:** ASD-STE100 Issue 9` to every authored Markdown doc.
* Never commit copyrighted ASD-STE100 specification text or official ASD dictionary files.

## 5. Git Worktree and Signing Rules

* Follow SemVer from `VERSION` (`0.0.1`).
* Follow trunk-based development on `main`.
* Do not create task branches, named feature branches, or pull requests.
* Use a detached worktree under `~/Knowledge/worktrees/prangri-<slug>` for every task.
* Always land on `origin/main` from that detached worktree.
* Push `HEAD:main`. Do not push any other ref.
* Use commit identity `sarvex <sarvex@tantrh.com>`. Keep the GitHub username as the author name.
* Do not add agent names, session IDs, or agent trailers to commits.
* Keep SSH commit and tag signing enabled (`gpg.format=ssh`, `commit.gpgsign=true`). Never pass `--no-gpg-sign` or `--no-verify`.
* Make atomic signed commits right after checks pass.
* Rebase on `origin/main`, push `HEAD:main` without force-push, and remove temporary worktrees once pushed.

* Use `srx-flow start --repo prangri <slug>` to create plain detached worktrees with zero local `target/` directories.
* Run Cargo with `srx-flow cargo -- <args>`, task checks with `srx-flow xtask <args>`, and ghost recovery with `srx-flow restore --repo prangri <slug>`.
