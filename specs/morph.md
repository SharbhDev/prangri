# Normative Specification: Adaptive Fidelity, VRR Pacing, and `SealedSafety`

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-26
* **References:** [Specs Index](./README.md) | [ADR-0009](../adr/0009-morph.md) | [ADR-0011](../adr/0011-adaptive-fidelity-unification.md) | [ABI Spec](./abi.md) | [Renderer Spec](./renderer.md) | [Seam Spec](./seam.md) | [Adaptive Fidelity Design](../design/morph.md)

This specification defines normative contracts for the unified `pn-core::morph` module, `pn-render::pacer`, `pn-ffi::os_fidelity`, `SrxDisplayList::begin_sealed_safety()`, Wave 3 `.sn` POD layouts, and `.srx/morph-vectors-v1.txt`.

## 1. `FidelityClampMask` Bit Layout (`u16`)

| Bit | Name | Ceiling / Effect |
| ---: | :--- | :--- |
| `0` | `SURFACE_CEILING` | Clamps to `TierRange::max`. |
| `1` | `SOFTWARE_BACKEND` | Clamps to `<= F1` opaque. |
| `2` | `REMOTE_SESSION` | `RDP`/`VNC <= F2`; `SSH`/`Headless <= F0`. |
| `3` | `PROBE_UNSUPPORTED` | Fails closed to `<= F3`. |
| `4` | `REDUCED_MOTION` | Sets `allow_motion = false`; caps `<= F3`. |
| `5` | `REDUCED_TRANSPARENCY` | Forces `OpaqueOccluded`; caps `<= F3`. |
| `6` | `HIGH_CONTRAST` | Forces `OpaqueOccluded`, zero shadows; caps `<= F2`. |
| `7` | `TRUE_BLACK_OLED` | Forces `OpaqueOccluded`, zero shadows; caps `<= F2`. |
| `8` | `BATTERY_POWER` | Caps `<= F3`. |
| `9` | `LOW_POWER_MODE` | Caps `<= F2`. |
| `10` | `THERMAL_PRESSURE` | `Serious <= F2`; `Critical <= F1`. |
| `11` | `MEMORY_PRESSURE` | Caps `<= F1`. |
| `12` | `FRAME_BUDGET` | Drives oscillation backoff (`30 s -> 120 s -> 600 s -> latched`). |
| `13` | `HOST_POLICY` | Opaque `HostPolicyCeiling`, `0 ms` bypass, zero backoff churn. |
| `14` | `VRAM_PRESSURE` | Elevated (`< 1 GiB` free or `>= 80%` used) caps `<= F3`; Critical (`< 512 MiB` free or `>= 90%` used) caps `<= F2` opaque. |
| `15` | `SHADER_BREAKER` | Reserved Phase-B hook (`<= F3`). |

## 2. Histogram, EWMA, and Hysteresis

* Use one `750 ms` tumbling window with `32` `u16` budget-relative bins (`64 B` POD).
* Map `frame_us == 0` to bin `0`. Map exact on-budget frames (`frame_us == budget_us`) to bin `15`. Map `frame_us > budget_us` to bins `16..=31`.
* Extract `p95` upper bound (`((chosen_bin + 1) * budget_us).div_ceil(16)`). Initialize `ewma_p95_us` directly on the first window in `FidelityPolicyKernel`. Update later windows with `(ewma * 3 + p95 + 2) / 4`.
* Clamp backward timestamps (`now_ms < last_timestamp_ms`) to `dt = 0` and re-anchor timers.
* Demote on `FRAME_BUDGET` only when both `window_p95 > budget_us` and `ewma_p95_us > budget_us`. Increment `oscillation_level` and latch `session_latched = true` at level `>= 4`.
* Step up only when `!session_latched`, `ewma_p95_us <= budget_us`, `quiescent_wall_ms >= active_cooldown_ms`, `clean_active_ms >= 5_000`, and `clean_active_frames >= 30`.

## 3. APCA-W3 Scrim Table and `SealedSafety`

* `THEME_SCRIM_MIN_BPS` stores `24` `u16` values (`48 B`) matching `pn_sbc::ALL_THEMES` and `wave3/pn_core/src/fidelity.sn`.
* Verify each entry against `#000000` and `#FFFFFF` in linear light and `8`-bit sRGB blending (`|Lc| >= 75.0` code, `>= 90.0` high contrast).
* Snap values `>= 9_200 bps` to `10_000 bps`. Force `ShunyaDark`, `HcDark`, and `HcLight` to `10_000 bps` (`OpaqueOccluded`).
* `SrxDisplayList::begin_sealed_safety()` activates a one-way seal per frame. Reject `blur_px > 0`, foreground `alpha < 255`, and `DisplayOp::CachedVectorTile` with `DisplayListError::SealedSafetyViolation`. Allow transparent `GlyphSlab.bg_argb`.

## 4. Wave 3 C11 POD Layouts (`SRX_ABI_VERSION = 1u`)

| C Struct | Size (Bytes) | Package |
| :--- | ---: | :--- |
| `srx_pacer__NativeFramePacerState_t` | `16` | `wave3/pn_render` |
| `srx_pacer__NativeDeadlineResult_t` | `16` | `wave3/pn_render` |
| `srx_fidelity__FidelitySnapshotPod_t` | `24` | `wave3/pn_core` |
| `srx_fidelity__FidelityPressurePod_t` | `9` | `wave3/pn_core` |
| `srx_fidelity__FidelityStateOut_t` | `24` | `wave3/pn_core` |
| `srx_fidelity__FidelityPolicyState_t` | `296` | `wave3/pn_core` |
| `srx_fidelity__VramHeadroomPod_t` | `24` | `wave3/pn_core` |

## 5. Normative Phase-B Three-Rung Fault Ladder

1. **Rung 1 (Phase B):** `ShaderCircuitBreaker` drops `F5 -> F4` (or `F4 -> F3` when `F5` is unavailable) on GPU shader failure.
2. **Rung 2 (Phase B):** `OffscreenTargets` yields scratch surfaces under VRAM pressure and calls `on_dormant_0hz()` on idle.
3. **Rung 3 (Active in Phase A):** `GpuRecoveryController` and `WebGpuFailoverMachine` assert `SOFTWARE_BACKEND` (`<= F1` opaque).

## 6. Conformance Vector Suites and Website Persistence

* `crates/pn-core/tests/fixtures/morph_golden_vectors.yaml`: `20` canonical YAML golden vectors (`F0 Plain`–`F5 Optical`, bit-exact with `Tantrh/sharbh`).
* `.srx/morph-vectors-v1.txt`: `30` curated pipe-delimited deterministic vectors (`V01`–`V30`, `26` fields) verified identically by `crates/pn-core/tests/morph_vectors.rs` and `crates/pn-ffi/tests/wave3_dual_run_parity.rs` (`ADR-0011`).
* `prangri.dev` defaults to `Auto` on every page and persists `pn-morph`, `pn-theme`, `pn-density`, and `cvd-safe` via SRI-pinned `assets/prefs.js` (`<= 1,024 B` gzip, `script-src 'self'`).
* `#morph-popover` combines `FX` (`F0`–`F5`) and `Spacing` (`Compact`, `Normal`, `Comfortable`) with `>= 44 px` mobile header controls and zero standalone `.density-trigger`.

## 7. Wave 4 Live OS Probes, Shadow CLI, and Soak Contract

* **Module boundary (`crates/pn-ffi/src/os_fidelity.rs`):** Keep zero runtime Cargo dependencies, zero `unsafe`, and zero `unwrap`/`expect` calls. Re-export all probe items through `pn_ffi::os_leaf`.
* **Fail-closed probe vector:** Report seven signals in `OsProbeHealthMap` (`display`, `gpu`, `memory`, `power`, `thermal`, `remote`, `accessibility`). Set `probe_ok = 1` only when all seven signals report `OsProbeHealth::Live`. Any missing signal fails closed to `<= F3`.
* **Bounded OS readers:** Cap procfs/sysfs reads at `MAX_PROBE_READ_BYTES = 16_384` and refuse symlinks, including Linux DRM `card*/device/mem_info_vram_{total,used}`. Run macOS `pmset`, `defaults`, `sysctl`, and `ioreg` (`IOAccelerator`) probes with a `150 ms` timeout. Drain stdout concurrently (`<= 16 KiB` retained, `<= 256 KiB` drained) to prevent pipe deadlocks.
* **VRAM headroom probe:** Report `vram_budget_bytes`, `vram_usage_bytes`, `vram_pressure_level`, and `vram_health` separately from `OsProbeHealthMap`. Missing VRAM counters stay `vram_health = "unsupported"` and do not trigger `PROBE_UNSUPPORTED`.
* **Software and VDD denylist:** Match `llvmpipe`, `lavapipe`, `lvp`, `softpipe`, `swiftshader`, `Microsoft Basic Render`, `WARP`, `Parsec Virtual`, and `IddSampleDriver` to `adapter_kind = 2` and `software_fallback = 1`.
* **Shadow CLI and CI (`srx-gui-shadow`):** Run `srx-gui-shadow morph-probe [--theme N] [--backdrop N] [--json]` under `SRX_CORE_BACKEND=rust|shulni|dual`. Exit with code `4` on any parity mismatch across `effective`, `requested`, `clamp_mask`, `backdrop_opaque`, or `scrim_min_bps`.
* **Wave 3 soak (`pn-wave3-soak`):** Capture `probe_live_os_fidelity(0, 0)` once before the timed loop. Run `run_fidelity_probe_soak_iter` and additive `VramHeadroomPod` overlay checks every iteration inside `Target: <= 8,333 us` (`120 Hz`) `p99` latency with zero mismatches (`Measured (macOS aarch64, pn-wave3-soak --iters 500): p99_us = 38, mismatches = 0`).
