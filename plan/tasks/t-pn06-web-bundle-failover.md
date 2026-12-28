<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-06a"
key = "t-pn06-web-bundle-failover"
kind = "task"
title = "Measure browser <= 2.0 MiB Web bundle and GPUDevice.lost failover"
status = "todo"
priority = "p2"
epic = "e-pn06-web-tv-graduation"
depends_on = ["t-pn03-sn-prereq-3", "t-pn05-migrate-widgets"]

[ext]
milestone = "v0.3.0"
```

# Task: Measure Browser Web Bundle and GPUDevice.lost Failover

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Todo
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Measure real `wasm32` gzip size (`<= 2.0 MiB`), native DOM `Cmd+F`/IME/ARIA, and `<= 1.5 s` `WebGPU`-to-`Canvas2D` failover across Chromium, Firefox, and Safari.

## Progress

* Added standalone `probes/web/` (`pn-web-wasm` and `pn-web-bundle-check`) with zero external crates and a `web-wasm-probe` CI job.
* Measured `pn_web_wasm.wasm` (`wasm32-unknown-unknown --release`): `58,425 B` raw and `24,778 B` gzip (`<= 2,097,152 B`), with zero `wgpu`, `naga`, or font bytes.
* Verified `SRX-WEB-E01` origin isolation, `GPUDevice.lost` failover with intact session state, UTF-16 IME bounds, monotonic ARIA sequence numbers, virtualized `Cmd+F`, CSP headers, WGSL contract, and camera teardown.
* Added `wave3/pn_web/` Shulni package (`pn_web.wasm`: `12,284 B` raw / `4,257 B` gzip) with `CameraGuard32`, `DomBridge256`, and `security.sn`, linked and soak-tested in `pn-ffi`.
* Live cross-browser verification in Chromium, Firefox, and Safari stays open before task closure.
