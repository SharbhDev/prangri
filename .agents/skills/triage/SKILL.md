---
name: triage
description: "Triage pending Prangri failures, plan tasks, and GitHub issues."
disable-model-invocation: true
---

Arguments: `<argument>` (optional `--plan-only`, `--label <name>`, `--type <Bug|Feature>`).

1. Read failing test output, wave2 C11 diagnostics, or workflow logs.
2. Run `cargo xtask flow issue fetch --json` (passing any `--label` or `--type` filter).
3. Classify each defect as `OracleDrift`, `AbiMismatch`, `SteViolation`, `BudgetExceeded`, `CspLeak`, or `HardwarePending`.
4. Link actionable defects to a `plan/tasks/` item and `.srx/gates.yaml` gate ID.
5. Record deferred items in `DEFERRED.md` with an exit criterion and owner task.
6. Present a concise decision table and stop before writes under `--plan-only`.
7. After explicit approval, apply `cargo xtask flow issue claim <n>` or `cargo xtask flow issue comment <n> --body "<question>" --clarify`.

<!-- srx:door:generated -->
