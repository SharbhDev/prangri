<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-06b"
key = "t-pn06-tv-soak-and-gpui-beat"
kind = "task"
title = "Complete 72 h TV soak and W1-W5 gpui graduation benchmarks"
status = "in_progress"
priority = "p2"
epic = "e-pn06-web-tv-graduation"
depends_on = ["t-pn05-migrate-widgets", "t-pn06-web-bundle-failover"]

[ext]
milestone = "v0.3.0"
```

# Task: Complete TV Soak and gpui Graduation Benchmarks

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** In Progress
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Complete `72 h` TV kiosk soak (`VER-SURF-49`/`50`), publish reproducible head-to-head `W1`–`W5` benchmarks against patched `gpui 0.3.x`, and open the Sharbh `P-12` amendment ADR.

## Progress

* Added zero-dependency pure-Rust `probes/graduation/` (`pn-tv-soak` and `pn-w1-w5-bench`) and a `graduation-probes` CI job.
* Verified `pn-tv-soak` (`4,320` simulated 72 h ticks, `5/5` tiles visited, `scc=1`, `72` stale cycles, `0` dead-end focus, `p99_us=0`, `max_us=199 < 8,333`).
* Verified headless `pn-w1-w5-bench` (`50` iters, `W1 p99=0 us`, `W2 p99=398 us`, `W3 p99=10 us`, `W4 p99=0 us`, `W5 p99=8 us`, `all_passed=true`).
* Real `72 h` Smart TV kiosk soak, live Metal/Vulkan/DX12 `gpui 0.3.x` comparison, and the Sharbh `P-12` amendment ADR stay open before task closure.
