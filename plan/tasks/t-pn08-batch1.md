<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-08b"
key = "t-pn08-batch1"
kind = "task"
title = "Add gpui-kit and libghostty Foundation dossiers (Batch 1)"
status = "done"
priority = "p1"
epic = "e-pn08-hardening"
depends_on = ["t-pn08-phase0"]

[ext]
milestone = "v0.1.0"
```

# Task: Dossier Batch 1 (`gpui-kit` and `libghostty`)

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Done
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Publish six-framework ASD-STE100 `Foundation` dossiers for `gpui-kit` and `libghostty`, update dossier totals (`16` to `18`, `Foundation: 3` to `5`, `Interop: 0`), and keep `pn-site check` green.

## Progress

* Landed in commit `b2549e1` on `origin/main` (`website`: `134` routes, `gh-pages`: `133` routes, `js=0`, `wasm=0`, `broken_links=0`).
