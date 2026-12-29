<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-14d"
key = "t-pn14-hello-world-receipt"
kind = "task"
title = "Ship hello-world, pn-gui, and first-hour receipt"
status = "done"
priority = "p0"
epic = "e-pn14-desktop-preview"
depends_on = ["t-pn14-pn-kit-window"]

[ext]
milestone = "v0.1.0-alpha"
```

# Task: Ship Hello-World, `pn-gui`, and First-Hour Receipt

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Done
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Document the canonical command `cargo add pn-kit --features window --vers <alpha>`.
* Open `PnWindow` titled `Prangri Hello` with one `ButtonBar` labeled `Hello`.
* Write `./pn-first-hour.json`. Headless smoke cannot mark `status` as `ok`.
* Package `pn-gui` as the labeled follow-up binary.
* Prove a live window on macOS, Linux, and Windows.
