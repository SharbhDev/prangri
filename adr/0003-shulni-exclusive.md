# ADR-0003: Shulni-Exclusive Runtime Target for Prangri

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-22
* **Scope:** Prangri (`pn`) UI runtime target, Shulni (`.sn`) migration, and Rust bootstrap oracle policy

## Context

Prangri serves every screen: `512 MiB` SBCs, mobile, tablet, desktop, web, and TV.

Today, `probes/sbc/main.sn`, `wave2/sbc/sbc.sn`, `wave2/runtime/runtime.sn`, `wave2/layout/layout.sn`, `wave2/seam/seam.sn`, `wave2/render/render.sn`, `wave2/web/web.sn`, `wave2/platform/platform.sn`, `wave2/widgets/widgets.sn`, and `wave2/text/text.sn` run in Shulni (`.sn`). Ten zero-dependency Rust crates (`pn-core`, `pn-diff`, `pn-layout`, `pn-platform`, `pn-render`, `pn-sbc`, `pn-seam`, `pn-shell`, `pn-web`, and `pn-widgets`) supply the bootstrap verification oracle and `20`-gate suite.

Prangri needs one clear runtime language target so every surface converges on Shulni (`.sn`).

## Decision

1. **Shulni-exclusive runtime target:** All Prangri UI toolkit runtime code across every screen targets Shulni (`.sn`) exclusively. The `srx-sn` compiler (`Tantrh/shulni`) compiles those modules.
2. **Bootstrap oracle policy:** The ten existing Rust crates stay as temporary bootstrap references and differential test oracles. Each crate remains until its Shulni (`.sn`) port matches behavior and contract tests.
3. **Build tooling boundary:** Isolated static site generator `crates/pn-site` stays in Rust until Shulni host tooling supports static site builds.
4. **Parity-gated retirement:** Remove a Rust runtime crate only after its Shulni (`.sn`) replacement passes the full verification gate suite, ABI header checks, UBSan parity, and deterministic pixel-diff checks (`pn-diff`).
5. **Public `0.x` Rust facade:** [ADR-0016](./0016-desktop-preview.md) names `pn-kit` as the public unstable author facade. Authors import only `pn-kit`. Later `.sn` cutover must keep that import path stable. Shulni stays the staged runtime target behind the facade.

## References

* [ADR-0001: Prangri GPU GUI Toolkit Evolution and StranglerSeam](./0001-toolkit.md)
* [ADR-0002: Prangri srx-sbc Core and StranglerSeam](./0002-sbc-architecture.md)
* [Prangri Portal Design](../design/portal.md)
* [Prangri Renderer Design](../design/renderer.md)
* [Prangri SBC Design](../design/sbc.md)
* [Shulni Website](https://shulni.dev/)
