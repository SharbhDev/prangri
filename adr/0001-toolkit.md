# ADR-0001: Prangri GPU GUI Toolkit Evolution and StranglerSeam

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-21
* **Scope:** Prangri (`pn`) toolkit design, `StranglerSeam`, `srx-gui` contingency, and `srx-sbc` KMS/DRM wing

## Context

Sharbh uses patched `gpui 0.3.x` for the Track A desktop shell (`srx-ui`, Checkpoint `0D`). It also needs a clean-room path for low-memory SBC displays and a benchmark-gated desktop fallback.

Stopping Track A to write a full desktop GUI before Checkpoint `0D` adds two to four person-years of OS integration work.

## Decision

Prangri (`pn`) owns the GUI toolkit design, renderer audit, and low-memory SBC display artifacts:

1. **Semantic `StranglerSeam`:** Headless models stay in `srx-kit` (`#![forbid(unsafe_code)]`, `wasm32`-clean, zero `gpui` dependency). UI hosts consume semantic ViewModels and emit `UiIntent` commands.
2. **Benchmark-gated desktop fallback:** [design/renderer.md](../design/renderer.md) keeps patched `gpui 0.3.x` for Checkpoint `0D`. A three-crate `srx-gui` contingency starts only if a Phase B1 Hard Fail gate fails. Without blocking Checkpoint `0D`, Prangri evaluates a CPU-first `pn-ffi --features desktop-host` spike under [ADR-0013](./0013-desktop-host-and-staged-shulni.md).
3. **Separate SBC wing (`srx-sbc`):** Prangri holds the Wave 0 SBC probe (`probes/sbc/`) and Wave 2 KMS/DRM parity core (`wave2/sbc/`). This wing stays separate from the desktop `srx-gui` fallback.
4. **Crate wall (`K-INV-15`):** Desktop and web surfaces forbid banned GPL, MPL, and heavy webview crates. Pure-Rust builds keep `Apache-2.0` core code and permissive dependencies.

## References

* [Prangri Renderer Design](../design/renderer.md)
* [ADR-0003: Shulni-Exclusive Runtime Target](./0003-shulni-exclusive.md)
* [ADR-0013: Opt-In `pn-ffi` `desktop-host` Leaf](./0013-desktop-host-and-staged-shulni.md)
* [Rust GUI Audit](../design/gui.md)
* [Renderer Specification](../specs/renderer.md)
* [Sharbh ADR-0001: GPU UI Framework](https://github.com/SharbhDev/sharbh/blob/main/adr/0001-ui.md)
* [Sharbh ADR-0009: Two-Track Architecture](https://github.com/SharbhDev/sharbh/blob/main/adr/0009-shulini.md)
