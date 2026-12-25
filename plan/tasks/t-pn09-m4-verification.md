<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-09d"
key = "t-pn09-m4-verification"
kind = "task"
title = "Add M4 showcase runner and VER-SURF-68 gate"
status = "todo"
priority = "p1"
epic = "e-pn09-component-architecture"
depends_on = ["t-pn09-m3-migration"]

[ext]
milestone = "v0.2.0"
```

# Task: Add M4 Showcase Runner and VER-SURF-68 Gate

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Todo
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Add `crates/pn-shell/src/showcase.rs` with a Rust `const` golden hash table and `srx-gui showcase --verify`.
* Register `VER-SURF-68-component-catalog-showcase` and bump `EXPECTED_LIVE_GATES` from `20` to `21`.
* Verify two-tick `0 Hz` dormancy (`painted == false && ops_submitted == 0`).
* Pass `cargo xtask gates check`, `abi check`, `docs check`, `plan check`, `changelog check`, and `site check`.
