# Prangri Six-Surface Capability Matrix

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Specification
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-22
* **References:** [Features Index](./README.md) | [Architecture](../design/architecture.md) | [Roadmap](../design/roadmap.md)

This matrix maps Prangri capabilities across all six screens, owning crates, Shulni (`.sn`) migration wave, and verification gates.

| Capability | Desktop | Web | Mobile / Tablet | TV (`10-foot`) | `512 MiB` SBC | Owner Crate | `.sn` Wave | Gate |
| :--- | :---: | :---: | :---: | :---: | :---: | :--- | :--- | :--- |
| `StranglerSeam` (`ViewModel` / `UiIntent`) | Live | Live | Contract | Live | Live | `pn-seam` | Wave 3 | `G11`, `W4` |
| `SrxDisplayList` (10 flat primitives) | Live | Live | Contract | Live | Live | `pn-core` | Wave 3 | `W1`–`W5` |
| Integer Flex / Split layout & `SignalGraph` | Live | Live | Contract | Tile Grid | Live | `pn-layout` | Wave 3 | `G12` |
| Typed offsets (`Byte`/`Char`/`Utf16`) & BiDi | Live | Live | Contract | Static | ASCII/Box | `pn-layout` | Wave 3 | `VER-SURF-36` |
| Pull-based editor & unified diff (`+`/`-`/`@`) | Live | Planned | Read/Review | Read-Only | Compact | `pn-widgets` | Wave 3 | `W3`, `VER-SURF-06` |
| Command palette (fuzzy, roving focus) | Live | Planned | Sheet | Disabled | Live | `pn-widgets` | Wave 3 | `VER-SURF-06` |
| Unoccludable `Safety Capsule` (`INV-GUI-08`) | Live | Live | Contract | Read-Only | Sealed LUT | `pn-core`, `pn-widgets`, `pn-sbc` | Wave 2–3 | `INV-GUI-08`, `G13` |
| Clipboard quarantine (`INV-GUI-02`) | Live | CSP | OS Shim | N/A | `64 KiB` Cap | `pn-platform`, `pn-sbc` | Wave 3 | `INV-GUI-02` |
| `PROT_READ` SHM seqlock (`retries <= 4`) | Live | N/A | N/A | N/A | Optional | `pn-platform` | Leaf (`pn-ffi`) | `W3` |
| `AccessKit` (`0 ms` input, `<= 15 Hz` stream) | Live (model) | DOM ARIA | Native AX | Focus SCC | `FocusRing` | `pn-core` | Leaf (`pn-ffi`) | `VER-SURF-06`, `VER-SURF-50` |
| `0 Hz` tickless dormant pacing (`VER-SURF-28`) | Live (model) | Event-driven | Event-driven | `<= 2 Hz` | `0` Timers | `pn-render`, `pn-sbc` | Wave 2–3 | `W1`, `G14` |
| GPU reset / `WebGPU` failover | Live (model) | `Canvas2D` | OS Native | `Canvas2D` | `RGB565` | `pn-platform`, `pn-render`, `pn-web` | Leaf (`pn-ffi`) | `CUJ 2`, `W5` |
| Zero-`wgpu` static WGSL + CSP airlock | N/A | Live | N/A | Live | N/A | `pn-web` | `SN-PREREQ-3` | `VER-SURF-67` |
| `48`-state `WCAG`/`CVD` quantized audit | Live | Live | Live | Live | Live | `pn-sbc`, `pn-diff` | Wave 2 | `G13`, `VER-SURF-66` |
| Pixel-diff regression & heatmap (`P6` PPM) | CI | CI | CI | CI | CI | `pn-diff` | Rust Oracle | `VER-SURF-66` |
| Real OS windowing, CJK IME, `1x`-DPI glyphs | Spike done (`PN-F-032`); live CJK IME planned | DOM IME | Native | D-pad | KMS/DRM | `pn-ffi` (`os_leaf`, `desktop-host`) | OS Leaf | `e-pn04` Spike, `ADR-0006`, `ADR-0016` |
| 3-layer widget catalog & `sr-only` ARIA mirror | Planned | `sr-only` ARIA | Sheet | D-pad | `DirtyGrid` (`0 B` tiles) | `pn-widgets`, `pn-render`, `pn-web` | Host (`M1`–`M4`) | `G13`, `VER-SURF-67`, `VER-SURF-68` |

*Note:* Metrics tied to hardware execution (idle `VmRSS`, `120 Hz` `p99`, `<= 2.0 MiB` gzip in real browsers) carry `Target` status until device runners attach under `e-pn02`, `e-pn04`, and `e-pn06`.
