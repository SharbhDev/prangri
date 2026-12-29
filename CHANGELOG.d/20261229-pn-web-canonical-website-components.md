# Canonical Zero-JS Website Components in Prangri UI

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

- Move the canonical zero-JS HTML5 website component kit (`NxStepper`, `NxCompare`, `NxBentoCard`, `NxGauge`, `NxAccordionItem`, `NxPopover`, `NxFlow`, `NxIslandCta`, and `NX_COMPONENTS_CSS`) into `crates/pn-web/src/components.rs` and `crates/pn-web/src/components.css`.
- Re-export all zero-JS website components and `NX_COMPONENTS_CSS` from `pn-web` and `pn-kit` for shared use across `sharbh.dev`, `prangri.dev`, `shulni.dev`, `mandrh.dev`, and `tantrh.com`.

### Changed

- Switch `crates/pn-site` to consume `pn-web::components` and `pn_web::NX_COMPONENTS_CSS` directly, removing the duplicate `crates/pn-site/assets/nx.css` stylesheet.
- Harden `safe_href` in `pn-web::components` using `pn_core::is_unsafe_ui_char`.
