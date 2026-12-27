<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-00b"
key = "t-pn00-pn-site-verifier"
kind = "task"
title = "Extend pn-site ingestion, DAG/header/token checks, and pin CI"
status = "done"
priority = "p0"
epic = "e-pn00-canon"
depends_on = ["t-pn01-pn-diff-gates"]

[ext]
milestone = "v0.0.1"
```

# Task: Extend pn-site Governance Verifier and Pin Shulni CI

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Done
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Ingest `principles/`, `plan/`, `features/`, `brand/{DESIGN,ICONOGRAPHY}.md`, and nested `dossiers/<slug>/README.md` with zero extra Cargo crates.
* Enforce plan-DAG acyclicity, ASD-STE100 headers, and `brand/tokens.toml` hex parity inside `pn-site check`.
* Pin `Tantrh/shulni` commit SHA with cache in `.github/workflows/ci.yml`.
