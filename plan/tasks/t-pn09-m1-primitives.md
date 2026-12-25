<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-09a"
key = "t-pn09-m1-primitives"
kind = "task"
title = "Implement M1 widget primitives, sanitizer, tokens, and cell backend"
status = "todo"
priority = "p1"
epic = "e-pn09-component-architecture"
depends_on = ["t-pn08-adr0008"]

[ext]
milestone = "v0.2.0"
```

# Task: Implement M1 Widget Primitives, Sanitizer, Tokens, and Cell Backend

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Todo
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Extract `pn-core::sanitize` and block `U+E0000..=U+E007F` in `pn-platform/src/clipboard.rs` and `pn-seam/src/posture.rs`.
* Add `KeyEvent::F6`, `C8Palette` slots `37..=52`, `DisplayListCellBackend`, `LayoutTree::clear()`, and `LayoutTree::compute_into()`.
* Ship five cohesive `primitives/` modules (`context`, `input`, `focus`, `text_edit`, `viewport`) with sealed Band 2 `OverlayPaintToken`.
* Keep `--no-default-features` as the `0 B` vector-tile SBC baseline and preserve root `pub use` re-exports.
