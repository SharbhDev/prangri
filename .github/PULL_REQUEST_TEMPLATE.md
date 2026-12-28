## Summary

State the single logical change in this pull request.

## Related Issue, Plan Task, or ADR

* Issue or task: Refs #<issue> (use `Refs #n`, never `Fixes #n`, so issues close only after `origin/main` CI turns green)
* ADR or spec:

## Compliance Checklist

* [ ] Commits are atomic and SSH-signed as `sarvex <sarvex@tantrh.com>` with no agent trailers.
* [ ] Core code obeys the `Apache-2.0` license and dependencies obey the allowlist in [AGENTS.md](../AGENTS.md).
* [ ] Every commit includes a `Signed-off-by:` DCO 1.1 trailer ([DCO](../DCO)).
* [ ] All ten runtime crates preserve `#![forbid(unsafe_code)]` with zero external dependencies.
* [ ] Zero `.js` or `.mjs` files are checked into the repository.
* [ ] Zero code, shaders, fonts, or templates come from excluded or all-rights-reserved repositories.
* [ ] Zero copyrighted ASD-STE100 dictionary files appear in this change.
* [ ] Every memory, latency, or bundle metric is labeled `Target` or `Measured (<hardware>, <command>)`.
* [ ] Prose follows ASD-STE100 Issue 9 rules and Mermaid diagrams use `flowchart TD` or `flowchart LR`.
* [ ] Every arXiv reference links to `https://arxiv.org/abs/<id>`.

## Verification

List commands run and observed results (`cargo xtask docs check`, `plan check`, `agents check`, `gates check`, `srx-gui gates --json`, `pn-site check`).
