**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Unify allocation-free `MorphPolicyEngine` and `FidelityPolicyKernel` inside `pn-core::morph` with a `64 B` `TumblingHistogram`, inline `10`-entry transition ring, `THEME_SCRIM_MIN_BPS` (`22` themes / `44` states), and `28` curated vectors (`.srx/morph-vectors-v1.txt`).
* Add `SrxDisplayList::begin_sealed_safety()`, `A11yRole::Slider`, `FidelityControlWidget`, nanosecond `FramePacer` helpers, `software_fallback_clamp_mask()`, and `WebSurfaceHost` `F2..=F3` / `F0..=F1` clamps.
* Add `srx-gui morph-probe --json`, `G17-adaptive-fidelity`, `G18-optical-safety` (`22` live gates), and `cargo xtask morph check`.
* Add `wave3/pn_core/src/fidelity.sn`, native VRR pacer (`16 B`) in `wave3/pn_render/src/pacer.sn`, `TOTAL_PRANGRI_GATES = 22` in `wave3/pn_shell/src/gates.sn`, and `28`-vector `DualVerify` parity (`SRX_ABI_VERSION = 1u`).
* Add `pn-site` deterministic `F2`–`F4` proof specimens (`8` to `11` PNGs, `<= 102,400 B` each).
* Accept [ADR-0011](../adr/0011-adaptive-fidelity-unification.md), add [specs/morph.md](../specs/morph.md) and [design/morph.md](../design/morph.md), register `PN-F-037`, and add `e-pn10-adaptive-fidelity`.

### Changed

* Remove blurred `ShadowRect` from `SafetyCapsuleCard` and seal `OverlayLayer::SafetyModal` in `PrangriWorkbench`.
* Fix `pn-site` Layer A `/showcase/` and `#morph-popover` ARIA roles (`role="group"`), finite `280 ms` `F4` CSS settle, and canonical Prangri ownership text without altering `nx.css` or `nx.rs`.
