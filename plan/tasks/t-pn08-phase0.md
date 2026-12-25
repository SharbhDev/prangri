<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-08a"
key = "t-pn08-phase0"
kind = "task"
title = "Phase 0 SafetyModal, scrubber, WGSL atlas, gate, and doc fixes"
status = "done"
priority = "p1"
epic = "e-pn08-hardening"
depends_on = []

[ext]
milestone = "v0.1.0"
```

# Task: Phase 0 Hardening Fixes

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Done
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Guard `OverlayDispatcher::pop()` and `dismiss(id)` against `SafetyModal`, add `Alt+A` minimize preserving quarantine, extend linear `scrub_k_inv_12`, sample the `r8unorm` `8x16` font ROM atlas in `GLYPH_GRID_WGSL`, run real recursive `G11` re-entrancy, and reconcile `Apache-2.0` / `PN-F-032` / `dossier-audit` docs.

## Progress

* Landed in commit `19cff14` on `origin/main` with zero C11 ABI or `Cargo.toml` changes.
