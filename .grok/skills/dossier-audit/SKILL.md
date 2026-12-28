---
name: dossier-audit
description: Audits or adds contemporary GUI toolkit dossiers under dossiers/<slug>/README.md with canonical verdict, multi-surface audit, 3-part superiority analysis, and all 6 frameworks.
---

# Prangri Dossier Audit Workflow

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

1. Verify upstream repository, current license (checking transitive dependencies such as `Stylo`, `OFL-1.1`, or `cbindgen`), and embedded commercial rules.
2. Assign exactly one canonical verdict: `Foundation`, `Supersede`, `Interop`, or `Disqualified`.
3. Author `dossiers/<slug>/README.md` with unique `# H1` title, ASD-STE100 header, multi-surface audit, `## How Prangri Surpasses or Uses This` (3 subsections), and all 6 frameworks (`SWOT Analysis`, `STRIDE Threat Model`, `Competitive Positioning and TCO`, `Jobs-to-be-Done, Personas, and Switching Costs`, `Failure-Mode and Effects Analysis (FMEA)`, `Go-to-Market (GTM) Strategy`).
4. Update `dossiers/README.md` and `dossiers/sources.md`, then run `cargo run --release --manifest-path crates/pn-site/Cargo.toml -- check --repo .`.
