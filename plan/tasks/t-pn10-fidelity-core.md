<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-10a"
key = "t-pn10-fidelity-core"
kind = "task"
title = "Unify allocation-free pn-core::morph, SealedSafety, VRR helpers, and widgets"
status = "done"
priority = "p1"
epic = "e-pn10-adaptive-fidelity"
depends_on = ["t-pn08-adr0008"]

[ext]
milestone = "v0.0.1"
```

# Task: Allocation-Free `pn-core::morph`, `SealedSafety`, and Surface Clamps

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Done
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Remove heap ring buffers from `MorphPolicyEngine` and keep all `18` YAML golden vectors exact.
* Add `FidelityPolicyKernel`, `64 B` `TumblingHistogram`, `THEME_SCRIM_MIN_BPS`, `28` vectors, `SealedSafety`, `A11yRole::Slider`, `FidelityControlWidget`, nanosecond `FramePacer` helpers, and `WebSurfaceHost` clamps.
