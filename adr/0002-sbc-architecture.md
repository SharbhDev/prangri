# ADR-0002: Prangri `srx-sbc` Core and `StranglerSeam` Isolation

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-21
* **Scope:** `probes/sbc`, `wave2/sbc`, `StranglerSeam`, and `G13`/`G14` gates

## Context

Desktop Sharbh uses `gpui 0.3.x` (`<= 180 MiB` idle `PSS`) and GPU stacks. That footprint does not fit a `512 MiB` Linux ARM SBC (`<= 32 MiB` idle `VmRSS`).

## Decision

1. **Separate repository home:** Store Prangri SBC probes, Wave 2 `srx-sbc` `.sn` sources, tracked ABI headers, and UI specifications in `Tantrh/prangri`.
2. **StranglerSeam switching:** Keep `srx-kit` semantic view models in `Tantrh/sharbh` and select backends with `SRX_GUI_BACKEND=gpui|srx-sbc`.
3. **Shulni compiler reuse:** Compile `probes/sbc/main.sn` and `wave2/sbc/sbc.sn` using `srx-sn` from [Tantrh/shulni](https://github.com/Tantrh/shulni).
4. **Stop-loss gate (`G14`):** Archive `srx-sbc` if a physical Pi Zero 2 W run reaches a Hard Fail value in the table below.

## `G14` Budget Values (Canonical)

> **Amendment (2026-12-30):** This table is the single source for `G14` RSS and CPU values. All docs, `.srx/gates.yaml`, `crates/pn-sbc/src/display.rs`, and `probes/sbc/src/g14.rs` copy these values.

A physical `G14` run passes when every metric meets its Target. A run that misses a Target but stays at or below every Hard Fail value fails `G14` and does not trigger the stop-loss. A run that exceeds any Hard Fail value triggers the stop-loss.

| Metric | Measurement Window | Target (`G14` pass) | Hard Fail (stop-loss) | Code Constant |
| :--- | :--- | :--- | :--- | :--- |
| Idle `VmRSS` | Steady state after first frame | `<= 24 MiB` (probe), `<= 32 MiB` (app) | `> 32 MiB` | `TARGET_SBC_PROBE_RSS_BYTES`, `MAX_SBC_IDLE_RSS_BYTES` |
| Dormant idle CPU | `60 s`, `0 Hz`, no input | `<= 0.5%` | `> 5.0%` | `TARGET_SBC_DORMANT_CPU_MILLIPCT`, `MAX_SBC_STOP_LOSS_CPU_MILLIPCT` |
| Flood CPU | `30 Hz` paced flood frames | `<= 5.0%` | `> 5.0%` | `MAX_G14_FLOOD_CPU_MILLIPCT` |
| Idle timers | `60 s`, `0 Hz`, no input | `0` | `> 0` (gate fail, no stop-loss) | `G14BudgetSample::idle_timers` |

All values are `Target` until a physical Pi Zero 2 W run records `Measured (Pi Zero 2 W, cargo run --release --manifest-path probes/sbc/Cargo.toml --bin pn-sbc-g14-bench)` evidence.

## Stop-Loss Archive Procedure

1. **Trigger:** A physical Pi Zero 2 W `G14` run exceeds a Hard Fail value. Repeat the run two more times on the same device and image. The stop-loss applies only if `2` of `3` runs exceed the same Hard Fail value.
2. **Evidence:** Attach the three `pn-sbc-g14-bench` JSON reports, the device model, the OS image, and the commit SHA to one GitHub issue labeled `sbc` and `stop-loss`.
3. **Decision owner:** The lead maintainer ([GOVERNANCE.md](../GOVERNANCE.md)) decides within `14` days. The maintainer can archive, or can accept a fix plan with one dated re-run. A second failed re-run forces the archive.
4. **Record:** Write a new ADR that supersedes this decision. Set this ADR status to `Superseded`. Update [ADR Index](./README.md).
5. **Archive artifacts:** Move `probes/sbc/` and `wave2/sbc/` under `archive/sbc/` in one commit. Keep `wave2/sbc/abi/sbc.h` tracked there for ABI history. Remove the `sbc-probes` CI job and the `G14-HW-PI-ZERO` and `G13-HW-KMS-SOAK` entries from `.srx/gates.yaml` `roadmap_gates`.
6. **Keep shared crates:** Keep `crates/pn-sbc` while other crates or live gates (`G13`, `G14` software model) import it. Mark the `srx-sbc` binary as archived in its `--help` text.
7. **Update docs and roadmap:** Remove the SBC row from [Roadmap](../design/roadmap.md) section 3 and record the archive in its status column history. Move `PN-F-031` in `features/freeze.md` to `dropped`. Delete `PN-DEF-001` and `PN-DEF-002` from `DEFERRED.md`. Close `e-pn02` tasks under `plan/` as `Dropped`. Update `design/sbc.md`, `specs/sbc.md`, `README.md`, and `features/matrix.md`.
8. **Sharbh notice:** Open an issue in [Tantrh/sharbh](https://github.com/Tantrh/sharbh) to remove `SRX_GUI_BACKEND=srx-sbc` from the `StranglerSeam` backend list.
9. **Verify:** Run `cargo xtask docs check`, `plan check`, `gates check`, `changelog check`, and `site check`. Add a `CHANGELOG.d/` fragment under `### Removed`.

## Consequences

* Desktop Track A releases remain decoupled from SBC renderer work.
* Tracked `wave2/sbc/abi/sbc.h` prevents silent ABI drift between `srx-sbc` and host adapters.
* Hardware-quantized `RGB565` and `C8` LUT audits keep Safety Capsules legible across themes.

## Cross-References

* [ADR Index](./README.md)
* [Prangri SBC Design](../design/sbc.md)
* [Prangri SBC Specification](../specs/sbc.md)
* [Sharbh ADR-0009](https://github.com/Tantrh/sharbh/blob/main/adr/0009-shulini.md)
