**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `gpui-kit` and `libghostty` `Foundation` dossiers, updating totals to `18` toolkits (`Foundation: 5`, `Interop: 0`).
* Accept `ADR-0008` defining `SBC_SLAB` Wave 3 parity scope, guarded overlay ABI additions, and lean `PN-F-033` offline snapshot/replay defaults.
* Add `build_ascii_rom_1bit` and `unpack_ascii_atlas_r8unorm` in `pn-web`, re-exporting the clean-room `8x16` font ROM via `pn-render`.

### Changed

* Rename the Wave 3 rollback selector in `crates/pn-ffi/src/rollback.rs` from `SRX_GUI_BACKEND` to `SRX_CORE_BACKEND`.
* Switch `IntentQueue` to `RefCell`/`Cell` with `DrainError` metadata and real recursive re-entrancy rejection in `G11`.
* Tag `G14-sbc-workloads` as `harness_ready` (`G14a_BudgetFormula`, `Target`).
* Reconcile core license wording to `Apache-2.0`, set `PN-F-032` to `done`, and align `dossier-audit` with six required frameworks.

### Security

* Guard `OverlayDispatcher::pop()` and `OverlayDispatcher::dismiss(id)` against `OverlayLayer::SafetyModal`, enforcing `Alt+A` minimize without clearing quarantine.
* Extend linear `scrub_k_inv_12` to emit `[REDACTED:secret]` across `Authorization:`, JSON quoted secrets, `=`/`:` key-values, token prefixes, JWTs, PEM blocks (redact-to-EOF if unclosed), and URL userinfo.
