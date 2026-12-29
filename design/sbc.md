# Prangri Low-Memory SBC GUI Architecture (`srx-sbc`)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-21
* **Scope:** `probes/sbc`, `wave2/sbc`, `StranglerSeam`, `G13`, and `G14`

## Overview

**Prangri (`pn`)** is the Left Wing GUI toolkit of the Sharbh Trinity. It targets low-memory Linux ARM single-board computers (`512 MiB` RAM) without GPU drivers or Mesa `Lavapipe`.

The toolkit uses the `StranglerSeam` contract from [Tantrh/sharbh](https://github.com/Tantrh/sharbh/blob/main/adr/0009-shulini.md). Hosts switch backends with `SRX_GUI_BACKEND=gpui|srx-sbc`.

## Misery Floor Budgets

`G14` RSS and CPU values copy the canonical [ADR-0002](../adr/0002-sbc-architecture.md) table. All values stay `Target` until a physical Pi Zero 2 W run records `Measured` evidence.

| Metric | Target | Hard Fail (stop-loss) | Gate |
| :--- | :--- | :--- | :--- |
| Idle `VmRSS` on `512 MiB` SBC | `<= 32 MiB` (`<= 24 MiB` probe) | `> 32 MiB` | `G4`, `G14` |
| Dormant CPU (`60 s` idle) | `<= 0.5%`, `0` periodic timers | `> 5.0%` | `G14` |
| CPU at `30 Hz` flood | `<= 5.0%` | `> 5.0%` | `G14` |
| Probe C11 source budget | `<= 300 LOC` | `> 300 LOC` | `G14` |
| Blitter frame cap | `1080p` max (`1920 x 1080`) | Above `1080p` | `G13` |
| Swapchain safety | `1,000` frames, `0` busy-slot writes | `> 0` busy-slot writes | `G13` |

## Color and Accessibility Parity (`G13`)

Prangri preserves contrast and colorblind safety across `24` themes after palette quantization:

* Hardware bit-shift `RGB565` packing maps `8-bit` channels to `5-6-5` bits (`>> 3`, `>> 2`, `>> 3`).
* `C8` indexed palettes reserve slot `0` for `bg_canvas` and stay under `256` entries.
* Safety Capsules preserve sealed risk colors and foreground contrast under color-vision deficiency (`CVD`) modes.

## Repository Layout

* `probes/sbc/` — Wave 0 throwaway KMS/DRM probe (`main.sn` and `main.c`, `<= 300 LOC`).
* `crates/pn-ffi --features sbc-kms` — Linux KMS/DRM leaf and `srx-sbc-kms` live host.
* `wave2/sbc/` — Wave 2 `srx-sbc` core (`sbc.sn`), tracked ABI header (`abi/sbc.h`), and UBSan harness (`sbc_harness.c`).
* [specs/sbc.md](../specs/sbc.md) — Normative `srx-sbc` ABI and swapchain contract.
* [adr/0002-sbc-architecture.md](../adr/0002-sbc-architecture.md) — Architecture decision for `StranglerSeam` and `srx-sbc`.

## Cross-References

* [Tantrh/sharbh](https://github.com/Tantrh/sharbh) — Host ADE and Track A `gpui` / `srx-kit` runtime.
* [Tantrh/shulni](https://github.com/Tantrh/shulni) — Shulni (`sn` / `.sn`) compiler (`srx-sn`) used to check and lower `sbc.sn`.
