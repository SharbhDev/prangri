# Prangri Architecture Decision Records

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

This directory stores sequential Architecture Decision Records named `NNNN-<slug>.md`.

| ADR | Title | Status | Scope |
| :--- | :--- | :--- | :--- |
| [ADR-0001](./0001-toolkit.md) | Prangri GPU GUI Toolkit Evolution and StranglerSeam | **Accepted** | `StranglerSeam`, `srx-gui` contingency, `srx-sbc` wing, `K-INV-15` |
| [ADR-0002](./0002-sbc-architecture.md) | Prangri `srx-sbc` Core and `StranglerSeam` Isolation | **Accepted** | `probes/sbc`, `wave2/sbc`, `G13`/`G14` |
| [ADR-0003](./0003-shulni-exclusive.md) | Shulni-Exclusive Runtime Target for Prangri | **Accepted** | Shulni (`.sn`) runtime target, Rust bootstrap oracle retirement |
| [ADR-0004](./0004-shulni-evolution.md) | Layered Shulni Core Evolution and FFI Leaf Isolation | **Accepted** | `SN-PREREQ-1..3`, flat-slab C11 ABI, `pn-ffi` leaf, retirement parity |
| [ADR-0005](./0005-namespace-and-governance.md) | Portable Namespace Boundary and Self-Enforcing Site Governance | **Accepted** | `pn-*` vs `srx-*`, split brand ownership, `pn-site check` verifier |
| [ADR-0006](./0006-os-leaf-ime-dpi-a11y.md) | OS Leaf CJK IME, 1x-DPI Hinting, and AccessKit Contract | **Accepted** | `probes/os-leaf/`, `NSTextInputClient`, `zwp_text_input_v3`, `TSF`, `1x`-DPI, `AccessKit` |
| [ADR-0007](./0007-airgap-proximity.md) | Zero-RF Air-Gap UI and Zero-BLE Toolkit Boundary | **Accepted** | Zero-BLE/`depot` wall, `StranglerSeam` `G16` offline views, `G4` SBC parity |
| [ADR-0008](./0008-abi-parity-and-snapshot-replay.md) | `SBC_SLAB` Wave 3 Parity Scope, Guarded Overlay ABI, and Offline Snapshot Replay | **Accepted** | `SRX_CORE_BACKEND`, `SBC_SLAB`, guarded `overlay_dismiss`, `PN-F-033` `dump-state`/`replay` |
| [ADR-0009](./0009-morph.md) | Adaptive Fidelity and Morph Policy Integration | **Accepted** | `pn-core::morph` 18-vector parity, `InteractiveNative` VRR pacer, `pn-seam`/`pn-shell`, `pn-ffi` ABI pods |
| [ADR-0010](./0010-component-architecture.md) | Three-Layer Component Architecture and Single Visual Authority | **Accepted** | `pn-widgets` 3-layer catalog, `DisplayListCellBackend`, `pn-web` ARIA mirror, `PN-F-034`–`PN-F-036` |
| [ADR-0011](./0011-adaptive-fidelity-unification.md) | Adaptive Fidelity Unification, `SealedSafety`, and Wave 3 `.sn` Parity | **Accepted** | Allocation-free `pn-core::morph`, `SealedSafety`, `22`-theme LUT, `G17`/`G18`, `fidelity.sn`, `pn-site` proofs |
| [ADR-0012](./0012-testing.md) | Trika TDD Adoption, OverlayDispatcher Hit-Tests, and Shulni Lock | **Proposed** | `pn-shell` hit-tests, `SoftwareCompositor`/`pn-diff`, `.srx/shulni.lock` |
| [ADR-0013](./0013-desktop-host-and-staged-shulni.md) | Opt-In `pn-ffi` `desktop-host` Leaf and Staged Shulni Evolution | **Proposed** | `pn-ffi --features desktop-host`, `deny.desktop-host.toml`, `SRX_GUI_BACKEND=prangri`, `e-pn11` |
| [ADR-0014](./0014-design-system-and-display-op-v2.md) | Default Design System and `DisplayOp` v2 Amendment | **Accepted** | `PN-F-005` border/radius amendment, `pn_core::theme`, `pn_core::glyph` |
| [ADR-0015](./0015-pn-kit-and-host-abi.md) | `pn-kit` Export Facade, `PN_HOST_ABI_VERSION`, `GlyphAtlas`, and `ThemePackV1` | **Accepted** | `crates/pn-kit`, `PN_HOST_ABI_VERSION`, `ThemePackV1`, `R8` `GlyphAtlas`, `Q16.16` LUTs |
| [ADR-0016](./0016-desktop-preview.md) | Public Unstable Desktop Preview as the First Public Tag | **Accepted** | `v0.1.0-alpha.N`, `pn-kit`, `pn-desktop`, `pn-gui`, closed `0.x` API |
| [ADR-0017](./0017-host-contracts.md) | Frame Host Contracts and Input Type Boundaries | **Accepted** | `SeamHost`/`UiIntent`, `SbcHost`/`SbcIntent`, `PrangriWorkbench`, `PnWindow`, `LayoutTree`, Issue #320 |
| [ADR-0018](./0018-graphics.md) | Graphics Policy, `SrxShaderPack` Validation, and `Gfx-M2` Render Graph | **Accepted** | `pn-core::graphics`, `pinned_fault`, `pn-core::shader_pack`, `RenderGraphPlan`, `OffscreenPool`, `PN-F-041` |
| [ADR-0019](./0019-desktop-launcher.md) | Single-OS Desktop Launcher Addendum (Track B, Gated) | **Proposed** | `macOS` proof-point, `G0`/`G2`/`G14` gate, `DesktopHost`, `PrangriWorkbench`, `StranglerSeam` |
| [ADR-0020](./0020-shadcn-kit-parity.md) | Clean-Room shadcn Catalog Parity Across Six Surfaces | **Accepted** | `pn-widgets` kit catalog, six-surface hosts, `pn-web` zero-JS kit HTML |
