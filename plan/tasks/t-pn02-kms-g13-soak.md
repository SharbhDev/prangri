<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-02b"
key = "t-pn02-kms-g13-soak"
kind = "task"
title = "Verify physical C8/RGB565 KMS/DRM G13 1,000-frame soak"
status = "todo"
priority = "p1"
epic = "e-pn02-sbc-hardware"
depends_on = ["t-pn02-pi-zero-g14"]

[ext]
milestone = "v0.2.0"
```

# Task: Verify Physical KMS/DRM G13 1,000-Frame Soak

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Todo
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Verify `drmModeGetPlane` `C8` + `GAMMA_LUT` probe and automatic `RGB565` fallback on physical hardware over `1,000` tear-free frames with `0` busy-slot writes.
* Tag all later SBC GTM claims `Measured` with exact hardware and command.

## Progress

* Added zero-dependency pure-Rust `probes/sbc/` `pn-sbc-g13-soak` and the `sbc-probes` CI job.
* Verified headless `pn-sbc-g13-soak --frames 1000` (`1,000` `C8` + `1,000` `RGB565` frames, `0` busy rejects, `44`-state WCAG + APCA pass, `p99_us=13`, `max_us=2,738 < 33,333`).
* Added `pn-ffi --features sbc-kms` and `pn-sbc-g13-soak --require-kms` for `C8`/`RGB565` scanout.
* Added `srx-sbc-kms` live host and matched soak dimensions to the active connector mode.
* Physical KMS/DRM capture stays open before task closure.
