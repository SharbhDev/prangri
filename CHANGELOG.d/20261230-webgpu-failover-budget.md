# WebGPU Failover Budget in `pn-render`

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Made `WebGpuFailoverMachine` flag a latched failover that takes longer than `MAX_FAILOVER_MS` (`1,500 ms`, `Target`). The machine still latches `Canvas2dFallback` (fail-closed). The telemetry note records the budget breach.
* Added `WebGpuFailoverMachine::failover_over_budget()`.
* Made `W5-webgpu-failover` assert the over-budget path and its telemetry record.
* Mirrored the flag in `wave3/pn_render` as `WebGpuFailoverState.over_budget` (offset `25`, size stays `32`). The `.sn` latch now ignores calls after the first latch, as the Rust latch does. Dual-run parity covers values at and around the budget.
