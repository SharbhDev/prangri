<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-07a"
key = "t-pn07-standalone-docs-gtm"
kind = "task"
title = "Publish standalone Rust/Shulni quickstart and Phase 3 GTM kit"
status = "in_progress"
priority = "p2"
epic = "e-pn07-standalone-ga"
depends_on = ["t-pn02-kms-g13-soak", "t-pn06-tv-soak-and-gpui-beat"]

[ext]
milestone = "v0.4.0"
```

# Task: Publish Standalone Quickstart and Phase 3 GTM Kit

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** In Progress
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Ship starter templates, measured benchmark posts, and standalone `pn-*` / `.sn` package docs once Shulni reaches `G8` self-hosting.

## Progress

* Added `learn/quickstart.md` covering the ten-crate pure-Rust oracle, standalone probe harnesses (`probes/sbc`, `probes/web`, `probes/graduation`), Wave 2/3 ABI parity, and SBOM verification.
* Aligned `learn/README.md` and `learn/manager.md` to `Apache-2.0` licensing.
* Added standalone starter templates `examples/rust/` (`pn-example-rust`, bit-exact `320x180` PPM roundtrip across `4` themes x `cvd_safe`) and `examples/shulni/` (`hello_sn`, strict C11 UBSan parity, `1,162 B` raw / `666 B` gzip `wasm32`), wired into `pn-xtask` docs/SBOM checks (`21` packages) and the `examples-check` CI job.
* External package publication and Phase 3 GTM benchmark posts stay gated on Shulni `G8` self-hosting and live device measurements.
