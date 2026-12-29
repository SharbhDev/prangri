<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-02a"
key = "t-pn02-pi-zero-g14"
kind = "task"
title = "Measure srx-sbc G14 RSS and CPU on Pi Zero 2 W"
status = "todo"
priority = "p1"
epic = "e-pn02-sbc-hardware"
depends_on = ["t-pn01-pn-diff-gates"]

[ext]
milestone = "v0.2.0"
```

# Task: Measure srx-sbc G14 RSS and CPU on Pi Zero 2 W

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Todo
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Capture `Measured` idle `VmRSS <= 32 MiB` (`<= 24 MiB` probe), `0` periodic idle timers over `60 s`, `<= 0.5%` dormant CPU, and `<= 5.0%` CPU at `30 Hz` flood ([ADR-0002](../../adr/0002-sbc-architecture.md) table) on a physical `512 MiB` Raspberry Pi Zero 2 W.

## Progress

* Added zero-dependency pure-Rust `probes/sbc/` `pn-sbc-g14-bench` and the `sbc-probes` CI job.
* Verified headless `pn-sbc-g14-bench --frames 300` (`0` idle timers, `500/500` editor repaints, `0` untouched pane repaints, `0` busy rejects, `p99_us=28`, `max_us=50 < 33,333`).
* Added `--idle-secs`, `--pace-30hz`, and `--require-physical-pi` so the harness can capture `VmRSS`, `60 s` dormant CPU, and `30 Hz` flood CPU.
* Physical Raspberry Pi Zero 2 W `VmRSS` and CPU capture stays open before task closure.
