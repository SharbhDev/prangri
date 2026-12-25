<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-10b"
key = "t-pn10-fidelity-gates"
kind = "task"
title = "Wire workbench fidelity, morph-probe, G17/G18 gates, and xtask morph"
status = "done"
priority = "p1"
epic = "e-pn10-adaptive-fidelity"
depends_on = ["t-pn10-fidelity-core"]

[ext]
milestone = "v0.0.1"
```

# Task: Workbench Fidelity, `morph-probe`, `G17`/`G18`, and `xtask morph`

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Done
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Add `apply_external_pressure` (`K-INV-12` scrubbed), `set_theme`, `open_fidelity_popover`, and `SealedSafety` framing in `PrangriWorkbench`.
* Add `srx-gui morph-probe --json`, `G17-adaptive-fidelity`, `G18-optical-safety` (`22` live gates), and `cargo xtask morph check`.
