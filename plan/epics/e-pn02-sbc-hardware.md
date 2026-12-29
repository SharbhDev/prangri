<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-e-02"
key = "e-pn02-sbc-hardware"
kind = "epic"
title = "Physical 512 MiB ARM SBC Hardware G14 and G13 Validation"
status = "todo"
priority = "p1"

[ext]
milestone = "v0.2.0"
wave = "0-2"
```

# Epic: Physical 512 MiB ARM SBC Hardware G14 and G13 Validation

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Todo
* **Standard:** ASD-STE100 Issue 9

## Scope

Execute the later SBC hardware proof on real Raspberry Pi Zero 2 W hardware. Verify `<= 32 MiB` idle `VmRSS`, `<= 0.5%` dormant CPU, `<= 5.0%` CPU at `30 Hz` flood, `0` periodic timers, and `1,000` tear-free KMS/DRM frames (`C8`/`RGB565`).
