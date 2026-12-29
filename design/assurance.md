# Preventive GUI and Trusted-Chrome Assurance for Prangri

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Implemented
* **Date:** `2026-12-29`
* **Standard:** ASD-STE100 Issue 9
* **References:** [design/README.md](./README.md) | [design/architecture.md](./architecture.md) | [design/morph.md](./morph.md) | [design/agentic-ui-hardening.md](./agentic-ui-hardening.md) | [design/pn-kit-and-host-abi.md](./pn-kit-and-host-abi.md) | [AGENTS.md](../AGENTS.md) | [Sharbh Assurance](https://github.com/Tantrh/sharbh/blob/main/design/assurance.md)

## Overview

This document defines six preventive assurance controls (`PN-ASSURE-01..06`) for **Prangri (`pn`)**.
These controls align Prangri rendering, safety chrome, and host ABI boundaries with Sharbh `Track A` (`SRX-ASSURE-01..03`, `08`).
All runtime crates stay zero-dependency and `#![forbid(unsafe_code)]` until upstream Shulni prerequisites (`SN-PREREQ-1..3`) pass.
FFI and OS leaf code stays isolated inside `#![deny(unsafe_code)]` `crates/pn-ffi` (`ADR-0004`, `ADR-0013`, `ADR-0015`).

### Clean-Room Boundary

All controls, layouts, and tests in this document are clean-room `Apache-2.0` work with DCO 1.1 trailers.
No proprietary, copyleft, or source-available code, shaders, fonts, or templates enter `Tantrh/prangri`.

### Mapping to Sharbh `Track A`

| Prangri Control | Sharbh Control | Primary Crates | Enforcement Point |
| :--- | :--- | :--- | :--- |
| `PN-ASSURE-01` | `SRX-ASSURE-02`, `03` | `pn-core`, `pn-shell` | Compositor layer seal |
| `PN-ASSURE-02` | `SRX-ASSURE-03` | `pn-widgets`, `pn-shell` | Six-surface banner render |
| `PN-ASSURE-03` | `SRX-ASSURE-01`, `03` | `pn-core`, `pn-widgets` | Glyph and label sanitize |
| `PN-ASSURE-04` | `SRX-ASSURE-07`, `08` | `pn-ffi`, `pn-kit` | Host ABI bounds check |
| `PN-ASSURE-05` | `SRX-ASSURE-08` | `pn-shell`, `pn-xtask` | Replay and liveness gate |
| `PN-ASSURE-06` | `SRX-ASSURE-08` | `pn-site` | Zero-JS governance check |

## The Problem

Six gaps weaken preventive GUI assurance across Prangri surfaces:

1. Untrusted plugin or agent views need an explicit layer boundary above `TrustedChrome` so they cannot spoof safety modals (`PN-ASSURE-01`).
2. `EXT_TAG_ASSURANCE_CARD` (`0x0008`) taint provenance needs uniform six-surface rendering with APCA contrast floors (`PN-ASSURE-02`).
3. Text shaping and widget labels must block invisible BiDi overrides, Unicode Tags, and non-VS16 Variation Selectors (`PN-ASSURE-03`).
4. `OsSurfaceLeafV1` frame submissions and `GlyphAtlas` uploads need strict `FfiFaultRing` caps inside `pn-ffi` (`PN-ASSURE-04`).
5. `pn-xtask` gates (`23` live plus `8` roadmap gates) need clean-twin and planted-positive spoof fixtures (`PN-ASSURE-05`).
6. Portal proof checks must keep `0 B` WASM and zero added JavaScript on assurance doc routes (`PN-ASSURE-06`).

## Goals

* **G-1 (`PN-ASSURE-01`):** Seal `TrustedChrome` above every `UntrustedSlot` so safety dialogs stay unoccluded.
* **G-2 (`PN-ASSURE-02`):** Render `0x0008` provenance banners across all six surfaces with verified contrast floors.
* **G-3 (`PN-ASSURE-03`):** Sanitize BiDi overrides, Tags, and Variation Selectors in `pn-core` glyph layout and `pn-widgets` labels.
* **G-4 (`PN-ASSURE-04`):** Bound frame counts, atlas dimensions, and fault ring entries across `pn-ffi` and `pn-kit`.
* **G-5 (`PN-ASSURE-05`):** Add spoof and occlusion liveness fixtures in `pn-shell` and `pn-xtask` with exit `1` on inert detectors.
* **G-6 (`PN-ASSURE-06`):** Keep `0 B` WASM and zero added JS on `prangri.dev` assurance routes under `pn-site check --repo .`.

## Non-Goals

* Adding external runtime dependencies to the ten zero-dependency runtime crates.
* Placing `unsafe` code outside `crates/pn-ffi`.
* Replacing Sharbh `Track A` `gpui 0.3.x` before Shulni `SN-PREREQ-1..3` pass.
* Running JavaScript or WebAssembly inside `prangri.dev`.

## Technical Plan

```mermaid
flowchart TD
  Card["Sharbh 0x0008 Provenance Card"]
  Glyph["PN-ASSURE-03 Glyph Sanitizer"]
  Banner["PN-ASSURE-02 Banner ViewModel"]
  Seal["PN-ASSURE-01 TrustedChrome Seal"]
  Ffi["PN-ASSURE-04 pn-ffi Bounds"]
  Gate["PN-ASSURE-05 Liveness Gates"]
  Site["PN-ASSURE-06 Zero-JS Site Check"]
  Card --> Glyph
  Glyph --> Banner
  Banner --> Seal
  Seal --> Ffi
  Ffi --> Gate
  Gate --> Site
```

### `PN-ASSURE-01` — Trusted-Chrome vs Untrusted-Slot Isolation

Extend `SealedSafety` inside `crates/pn-core` and `crates/pn-shell/src/m3b_chrome.rs`.

* Draw `ApprovalCard`, `AirgapReceipt`, and `ProximityPairing` modals strictly in the `TrustedChrome` layer.
* Clip every `UntrustedSlot` region so agent output, webviews, or plugins cannot paint over `TrustedChrome`.
* Disable click-through and keyboard-focus hijack while any `TrustedChrome` modal stays open.
* Keep idle VmRSS within `Target: <= 32 MiB` on `512 MiB` ARM SBCs (`G4` / `G13`).

### `PN-ASSURE-02` — Six-Surface Taint Provenance Rendering

Map Sharbh `EXT_TAG_ASSURANCE_CARD` (`0x0008`, `AssuranceCardExtV1`) and `srx-kit::assurance::AssuranceBannerViewModel` into `crates/pn-widgets` (`AlertBanner`, `DialogSheet`) and `crates/pn-shell`.

* Support three tones (`Passed`, `ReviewNeeded`, `Blocked`) with CVD-safe icons and text labels.
* Enforce APCA-W3 contrast floors: `Target: >= 60 Lc` for body text and `Target: >= 75 Lc` for safety banners.
* Degrade gracefully across `CLI`, `TUI`, `Desktop GUI`, `Web`, `Mobile/Tablet`, and `--kiosk-tv`.
* Omit provenance banners only when an `N-1` or `N-4` peer does not negotiate `ASSURANCE_V1`.

### `PN-ASSURE-03` — Unicode and Glyph Spoof Sanitization

Add one shared pure-Rust scanner inside `crates/pn-core` glyph layout and `crates/pn-widgets` trusted labels.

* Reject BiDi overrides (`U+202A..=U+202E`, `U+2066..=U+2069`), Unicode Tags (`U+E0000..=U+E007F`), and invisible controls (`U+00AD`, `U+200B`, `U+FEFF`, `U+2060..=U+2065`).
* Reject non-VS16 Variation Selectors (`U+FE00..=U+FE0E`, `U+E0100..=U+E01EF`).
* Enforce strict ASCII `0x20..=0x7E` and `<= 128 B` on `taint_origin_label` before display.
* Allow `U+200C`, `U+200D`, and `U+FE0F` strictly inside untrusted content text buffers, never inside trusted chrome labels.

### `PN-ASSURE-04` — `pn-ffi` and `OsSurfaceLeafV1` Boundary Caps

Enforce fail-closed bounds inside `crates/pn-ffi` and `crates/pn-kit` (`ADR-0014`, `ADR-0015`).

* Cap display-list operation counts, linear surface dimensions, and shelf-packed `R8` `GlyphAtlas` byte size before upload.
* Route every foreign-boundary fault through bounded `FfiFaultRing` storage with zero heap unwinds across `extern "C"`.
* Keep `crates/pn-ffi` behind default zero-dependency builds; isolate opt-in desktop leaves under `--features desktop-host`.
* Confirm zero `unsafe` blocks exist in the ten portable runtime crates.

### `PN-ASSURE-05` — Snapshot, Replay, and `pn-xtask` Liveness Gates

Extend `crates/pn-shell/src/gates.rs`, `replay.rs`, `snapshot.rs`, and `crates/pn-xtask/src/gates.rs` (`23` live plus `8` roadmap gates).

* Add clean-twin and planted-positive fixtures for modal occlusion, focus hijack, and BiDi label spoofing.
* Return `DetectorInert` with exit code `1` when any self-test fixture fails (`V-INV-04` parity).
* Keep deterministic snapshot replay hashes byte-identical across macOS, Linux, and Windows (`Target: 0` visual drift).

### `PN-ASSURE-06` — Zero-JS `pn-site` Proof and Asset Parity

Keep `prangri.dev` self-enforced through `pn-site check --repo .`.

* Keep `0 B` WebAssembly and zero new JavaScript files (`Measured` via `cargo xtask site check`: `232` routes, `js=1`, `wasm=0`).
* Verify unique `<title>`, valid acyclic `plan/` DAG, brand token parity, and zero broken links.
* Enforce ASD-STE100 headers and short Mermaid node labels across every assurance document.

## Alternatives Considered

| Alternative | Benefit | Drawback | Decision |
| :--- | :--- | :--- | :--- |
| Render provenance inside plugin slots. | Smaller shell change. | Allows untrusted slots to hide or fake banners. | Reject; draw inside `TrustedChrome` only. |
| Allow raw Unicode inside trusted labels. | Supports arbitrary strings. | Enables BiDi and Tag spoofing attacks. | Reject; enforce ASCII `0x20..=0x7E` on `taint_origin_label`. |
| Spread `unsafe` across widget crates. | Fewer FFI wrappers. | Breaks `#![forbid(unsafe_code)]` boundary. | Reject; isolate `unsafe` in `pn-ffi`. |
| Use headless browser JS checks in CI. | Familiar tooling. | Violates zero-JS pure-Rust governance. | Reject; use pure-Rust `pn-shell` replay and `pn-site`. |

## Implementation Roadmap

| Phase | Scope | Status | Commit | Exit Criterion |
| :--- | :--- | :--- | :--- | :--- |
| `P1` | `PN-ASSURE-03`, `PN-ASSURE-06` | Implemented | `36f9e60b` | Glyph and label scanner blocks BiDi/Tags/VS; `pn-site check` stays `0 B` WASM and `js=1`. |
| `P2` | `PN-ASSURE-01`, `PN-ASSURE-02` | Implemented | `1d3dfc3a` | `TrustedChrome` clips `UntrustedSlot`; `0x0008` banners pass APCA floors on six surfaces. |
| `P3` | `PN-ASSURE-04`, `PN-ASSURE-05` | Implemented | `c575b25f` | `FfiFaultRing` caps verified; `pn-xtask gates check` verifies FFI boundary and liveness wiring. |

## Verification Plan

* Confirm `UntrustedSlot` draw commands never overlap `ApprovalCard`, `AirgapReceipt`, or `ProximityPairing` rects.
* Confirm `AlertBanner` and `DialogSheet` render `Passed`, `ReviewNeeded`, and `Blocked` tones with `Target: >= 75 Lc` contrast on safety banners.
* Confirm `pn-core` and `pn-widgets` reject BiDi overrides, Unicode Tags, and non-VS16 Variation Selectors.
* Confirm `pn-ffi` rejects oversized `GlyphAtlas` uploads and logs faults inside `FfiFaultRing`.
* Confirm `pn-shell` spoof fixtures exit `1` on inert detectors (`V-INV-04`).
* Run `cargo xtask docs check`, `cargo xtask plan check`, `cargo xtask agents check`, `cargo xtask gates check`, `cargo xtask changelog check`, and `cargo xtask site check`.

## SWOT Analysis

* **Strengths:** Zero runtime dependencies, `#![forbid(unsafe_code)]` across ten crates, and deterministic snapshot replay.
* **Weaknesses:** Full desktop `OsSurfaceLeafV1` parity waits on upstream Shulni `SN-PREREQ-1..3` milestones.
* **Opportunities:** Gives Sharbh six-surface UIs one auditable `TrustedChrome` contract across desktop, web, and kiosk devices.
* **Threats:** Third-party plugins may attempt focus stealing or overlay spoofing if `UntrustedSlot` clipping regresses.

## STRIDE Threat Model

| Threat | Control | Scenario | Mitigation |
| :--- | :--- | :--- | :--- |
| Spoofing | `PN-ASSURE-01`, `03` | Plugin paints a fake approval button or BiDi text. | Seal `TrustedChrome` layer and sanitize glyphs and labels. |
| Tampering | `PN-ASSURE-02`, `04` | Host omits `0x0008` provenance or overflows frame cap. | Render `0x0008` when negotiated; bound `pn-ffi` frames. |
| Repudiation | `PN-ASSURE-05` | UI hides failed safety probe during release. | Exit `1` on `DetectorInert` in `pn-xtask` gates. |
| Information Disclosure | `PN-ASSURE-01` | Untrusted slot captures keystrokes from safety dialog. | Block input pass-through while `TrustedChrome` modal stays active. |
| Denial of Service | `PN-ASSURE-04` | Oversized glyph atlas exhausts SBC RAM. | Cap atlas bytes and display ops inside `pn-ffi` and `pn-kit`. |
| Elevation of Privilege | `PN-ASSURE-01`, `04` | Memory corruption outside `pn-ffi` escapes sandbox. | Keep `#![forbid(unsafe_code)]` on all ten runtime crates. |

## Competitive Positioning and TCO

Built-in `TrustedChrome` isolation removes browser-engine memory overhead (`Target: <= 32 MiB` idle VmRSS vs Electron shells).
Pure-Rust replay and snapshot gates replace external headless browser CI runners and lower maintenance cost.
One zero-dependency widget tree covers six surfaces without separate mobile or kiosk security rewrites.

## Jobs-to-be-Done, Personas, and Switching Costs

* **UI Engineer:** Needs deterministic six-surface rendering with clear contrast and layer invariants.
* **Security Reviewer:** Needs visual certainty that untrusted content never covers or imitates approval controls.
* **Embedded Integrator:** Needs bounded `GlyphAtlas` and `FfiFaultRing` memory budgets on `512 MiB` SBCs.
* **Switching Cost:** Existing `pn-widgets` callers adopt `PN-ASSURE` defaults automatically without API rewrites.

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| `UntrustedSlot` clip regression | Safety modal obscured. | Critical | `pn-shell` occlusion fixture | Clip untrusted rects before paint; fail gate exit `1`. |
| BiDi label in `ApprovalCard` | Misleading approval path shown. | High | `PN-ASSURE-03` unit test | Enforce ASCII `0x20..=0x7E` on `taint_origin_label`. |
| Low-contrast safety banner | Operator misses tainted warning. | High | APCA-W3 token check | Enforce `Target: >= 75 Lc` contrast floor. |
| Inert spoof detector | Fake modal passes CI. | Critical | Clean-twin + planted fixture | Return `DetectorInert` and exit `1`. |

## Go-to-Market (GTM) Strategy

Ship `PN-ASSURE-01..06` as zero-config defaults aligned with Sharbh `0x0008` cards and Prangri `M3B` chrome.
Publish zero-JS replay proof digests on `prangri.dev` so integrators verify layer guarantees offline.
Target embedded and kiosk teams that cannot afford browser-scale memory footprints for secure agentic UIs.

## Research Evidence Base

| Paper | Relation | Grounding in This Design |
| :--- | :--- | :--- |
| [`2111.00169v2`](https://arxiv.org/abs/2111.00169v2) | `threat` | *Trojan Source* grounds BiDi, Tag, and Variation Selector rejection in `PN-ASSURE-03`. |
| [`2510.19207v2`](https://arxiv.org/abs/2510.19207v2) | `adopt` | *DataFilter* motivates strict separation between `UntrustedSlot` and `TrustedChrome` (`PN-ASSURE-01`). |
| [`W2967772953`](https://openalex.org/W2967772953) | `adopt` | *in-toto* grounds reproducible offline gate and replay proofs (`PN-ASSURE-05`). |
