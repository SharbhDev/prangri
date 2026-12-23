<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-e-02"
key = "e-pn02-sbc-hardware"
kind = "epic"
title = "Physical 512 MiB ARM SBC Hardware G14 and G13 Validation"
status = "in_progress"
priority = "p0"

[ext]
milestone = "v0.1.0"
wave = "0-2"
```

# Epic: Physical 512 MiB ARM SBC Hardware G14 and G13 Validation

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** In Progress
* **Standard:** ASD-STE100 Issue 9

## Scope

Execute Phase 1 GTM wedge on real Raspberry Pi Zero 2 W hardware: verify `<= 32 MiB` idle `VmRSS`, `< 0.5%` dormant CPU, `0` periodic timers, and `1,000` tear-free KMS/DRM frames (`C8`/`RGB565`).
