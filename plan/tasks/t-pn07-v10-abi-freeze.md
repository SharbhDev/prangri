<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-07b"
key = "t-pn07-v10-abi-freeze"
kind = "task"
title = "Freeze PN_ABI_VERSION 1.0 golden tests and release attestations"
status = "in_progress"
priority = "p2"
epic = "e-pn07-standalone-ga"
depends_on = ["t-pn07-standalone-docs-gtm"]

[ext]
milestone = "v1.0.0"
```

# Task: Freeze PN_ABI_VERSION 1.0 Golden Tests and Attestations

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** In Progress
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Freeze `PN_ABI_VERSION` / `SRX_ABI_VERSION` golden tests, verify cross-OS SSH-signed release tags, and publish reproducible SBOM / `cargo-deny` attestations.

## Progress

* Added `.srx/abi-golden.yaml` locking all `20` Wave 2 and Wave 3 C11 ABI headers (`SRX_ABI_VERSION = 1u`) via `cargo xtask abi check` in `pre-commit` and CI.
* Added zero-dependency SPDX 2.3 JSON SBOM verification and emit via `cargo xtask sbom --check` (`23` packages, `Apache-2.0` allowlist enforced).
* Final `PN_ABI_VERSION 1.0` freeze and SSH-signed `v1.0.0` release tags stay gated on `v1.0.0` GA.
