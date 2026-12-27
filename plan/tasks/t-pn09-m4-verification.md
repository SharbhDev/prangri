<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-09d"
key = "t-pn09-m4-verification"
kind = "task"
title = "Add M4 showcase runner and VER-SURF-68 gate"
status = "done"
priority = "p1"
epic = "e-pn09-component-architecture"
depends_on = ["t-pn09-m3-migration"]

[ext]
milestone = "v0.2.0"
```

# Task: Add M4 Showcase Runner and VER-SURF-68 Gate

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Done
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Add `crates/pn-shell/src/showcase.rs` with a Rust `const` golden hash table and `srx-gui showcase --verify`.
* Register `VER-SURF-68-component-catalog-showcase` and bump `EXPECTED_LIVE_GATES` from `20` to `21`.
* Verify two-tick `0 Hz` dormancy (`painted == false && ops_submitted == 0`).
* Pass `cargo xtask gates check`, `abi check`, `docs check`, `plan check`, `changelog check`, and `site check`.

## Completion Notes

* Added `crates/pn-shell/src/showcase.rs` with five `320x180` covering-array scenes and a Rust `const` `SHOWCASE_GOLDEN_HASHES` table covering `18/18` `WIDGET_CATALOG` entries.
* Added `srx-gui showcase [--verify] [--dump-ppm DIR] [--json]` with atomic nofollow PPM output.
* Registered `VER-SURF-68-component-catalog-showcase` in `.srx/gates.yaml`, `crates/pn-shell/src/gates.rs`, and `crates/pn-shell/src/ref_catalog.rs`, and bumped `EXPECTED_LIVE_GATES` from `22` to `23` (after `G17` and `G18` landed earlier).
* Verified Tier 1 token contrast (`48/48` states), Tier 2 Band 2 sealing plus two-tick `0 Hz` dormancy (`painted == false && ops_submitted == 0`), and Tier 3 FNV-1a golden hashes.
