---
name: review
description: "Perform a read-only cold-context review against Prangri invariants."
disable-model-invocation: true
---

Arguments: `<argument>` (commit SHA, branch range, `HEAD`, or `--pr <n>`).

This door is strictly read-only. Do not write to GitHub or Git.

1. Inspect only the target diff and affected contracts.
   For `--pr <n>`, call read-only `cargo xtask flow pr inspect <n> --diff`. Never check out or run `cargo` on untrusted fork branches.
2. Audit against `principles/` (`P-01` to `P-10`), `DEFERRED.md`, and `specs/`:
   - Zero `unsafe` leaks and zero external deps in runtime crates.
   - Zero `.js` or `.mjs` files and strict CSP headers.
   - Measured vs Target labels on every metric.
   - ASD-STE100 Issue 9 prose and clean license headers.
3. Assign one verdict (`SAFE`, `SAFE-WITH-NOTES`, `CONCERN`, or `DAMAGING`).
   Deterministic checks govern advisory review notes.
4. Report a table of file, invariant, finding, severity, and verdict. Route `CONCERN` and `DAMAGING` items forward through `/fix`.

<!-- srx:door:generated -->
