<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-09b"
key = "t-pn09-m2-core-controls"
kind = "task"
title = "Implement M2 core controls and pn-web ARIA shadow mirror"
status = "todo"
priority = "p1"
epic = "e-pn09-component-architecture"
depends_on = ["t-pn09-m1-primitives"]

[ext]
milestone = "v0.2.0"
```

# Task: Implement M2 Core Controls and pn-web ARIA Shadow Mirror

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Todo
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Implement `TextField` (generic validator hook, no ISO-8601 mask), `ActionList`/`ButtonBar`, and `SplitTabStrip`.
* Add `AriaShadowPatch` (`sr-only` static CSS under `style-src 'self'`) and `inert` gating on unminimized `SafetyModal`.
* Add `Canvas2dBackend::set_glyph_buffer` and non-latching per-frame Canvas2D routing in `WebSurfaceHost`.
* Pass `cargo check --target wasm32-unknown-unknown --no-default-features -p pn-web`.
