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
4. **Stop-loss gate (`G14`):** Archive `srx-sbc` if physical Pi Zero 2 W tests exceed `32 MiB` `VmRSS` or `5%` idle CPU.

## Consequences

* Desktop Track A releases remain decoupled from SBC renderer work.
* Tracked `wave2/sbc/abi/sbc.h` prevents silent ABI drift between `srx-sbc` and host adapters.
* Hardware-quantized `RGB565` and `C8` LUT audits keep Safety Capsules legible across themes.

## Cross-References

* [ADR Index](./README.md)
* [Prangri SBC Design](../design/sbc.md)
* [Prangri SBC Specification](../specs/sbc.md)
* [Sharbh ADR-0009](https://github.com/Tantrh/sharbh/blob/main/adr/0009-shulini.md)
