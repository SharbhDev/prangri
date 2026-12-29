# ADR-0016: Public Unstable Desktop Preview as the First Public Tag

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-29
* **References:** [Usability Brief](../design/usability.md) | [ADR-0003](./0003-shulni-exclusive.md) | [ADR-0013](./0013-desktop-host-and-staged-shulni.md) | [ADR-0015](./0015-pn-kit-and-host-abi.md) | [Roadmap](../design/roadmap.md)

## Context

Canon named `v0.1.0` as the physical Pi Zero 2 W `G14`/`G13` wedge. The tree cannot install a public crate or open a documented desktop window. A Rust toolkit author needs one first hour: install, run, and see a live window.

ADR-0003 keeps Rust crates as temporary oracles. ADR-0013 keeps crates unpublished until beat-gates pass. ADR-0015 keeps `pn-kit` as a glob export facade. Those rules block a public desktop preview.

## Decision

1. Name the first public tag `v0.1.0-alpha.N`. Keep `VERSION` at `0.0.1` until the public crate, window hello-world, and this canon exist.
2. Make the primary user a Rust toolkit author. The public API is the closed `0.x` `pn-kit` list in [design/usability.md](../design/usability.md).
3. Keep Shulni `.sn` experimental. Keep Sharbh on `gpui 0.3.x`. Move physical `G14`/`G13` to a later SBC tag.
4. Publish `pn-kit` as the only author import. Publish sibling crates as implementation crates. Publish `pn-desktop` as the desktop leaf. Keep `pn-ffi` unpublished.
5. Add optional `pn-kit` feature `window`. Default `cargo add pn-kit` stays headless. Canonical first hour: `cargo add pn-kit --features window --vers <alpha>`.
6. Name packaged binary `pn-gui`. It uses `pn-desktop`. Keep `srx-*` names for Sharbh hosts.
7. Keep `PN_HOST_ABI_VERSION` as an internal `pn-ffi` contract. Keep `1.0` freeze on `v1.0.0`.
8. Require a live window, a visible widget, pointer click, and ASCII keys before the alpha ship gate. CJK IME and full AccessKit actions stay later and labeled.
9. Write local receipt `./pn-first-hour.json` with schema `pn.first-hour.v1`. Keep third-party telemetry off.
10. Amend the release workflow before any alpha tag so `v0.1.0-alpha.N` is a legal prerelease.

## Consequences

* Roadmap, GTM, freeze, README, and the plan DAG must name the desktop preview as the first public tag.
* `PN-F-031` and `e-pn02` move off the first public tag. Unmeasured SBC numbers stay `Target`.
* Later `.sn` cutover must keep the public `pn-kit` import path stable.
* Do not publish crates while `VERSION` is `0.0.1`.
* This ADR does not implement the window, crate publish, or hello-world.

## Cross-References

* [ADR Index](./README.md) | [Feature Freeze](../features/freeze.md) | [Plan Backlog](../plan/README.md)
* [Epic e-pn14-desktop-preview](../plan/epics/e-pn14-desktop-preview.md)
