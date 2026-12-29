<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-14c"
key = "t-pn14-pn-kit-window"
kind = "task"
title = "Add pn-kit window feature and closed 0.x exports"
status = "todo"
priority = "p0"
epic = "e-pn14-desktop-preview"
depends_on = ["t-pn14-pn-desktop-leaf"]

[ext]
milestone = "v0.1.0-alpha"
```

# Task: Add `pn-kit` `window` Feature and Closed `0.x` Exports

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Todo
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Stop glob-exporting `pn_widgets`. Export only the closed `0.x` list.
* Add optional feature `window` that depends on `pn-desktop` and exports `PnWindow`.
* Default `pn-kit` stays headless. Re-export the named input types.
* Add a `ButtonBar` `PointerDown` arm that emits `Activated`.
