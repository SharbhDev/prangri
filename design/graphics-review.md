# Prangri Graphics Design — Consolidated 5-Stage Review Report

* **Author:** Sarvex ☠ Jatasra
* **Date:** 2027-01-01
* **Version:** `0.0.1`
* **Status:** Resolved
* **Standard:** ASD-STE100 Issue 9
* **References:** [Graphics Design](./graphics.md) | [Design Index](./README.md) | [Morph Design](./morph.md) | [Renderer Design](./renderer.md) | [Sharbh Graphics Review](https://github.com/Tantrh/sharbh/blob/main/design/graphics-review.md) | [Shulni Shaders Review](https://github.com/Tantrh/shulni/blob/main/design/rfc-shaders-review.md)

## Executive Verdict

**GO — All Findings Resolved in Place:** `8` Blockers, `7` Majors, `4` Nits resolved in [Graphics Design](./graphics.md).

This report consolidates all findings from Stages 5 (Initial Zoom Out and Inventive Catalyst), 6 (Comprehension), 7 (Design Critique, Structural, and Style), 8 (Intermediate Zoom Out), and 9 (Implementation Readiness and Codebase Details) across [Graphics Design](./graphics.md) (`FeatureRange: 1..306`, `DetailedRange: 307..370`).

## Blockers

### `PN-B1` — Premature `Gfx-M2`/`Gfx-M3` Implementation Plan Stacked on Unbuilt Prerequisite
* **Stages:** 5, 8, 9
* **Lines:** `L49–53`, `L68–103`, `L119–120`, `L205–243`, `L309–358`
* **Defect:** `crates/pn-core/src/fidelity.rs` does not exist yet, [Morph Design](./morph.md) remains `Proposed`, and `pn-render` contains only CPU `SoftwareCompositor`. Yet `Detailed Implementation Plan` locks `Gfx-M2`/`Gfx-M3` file layouts and unmeasured budgets (`Target <= 48 MiB` SDR cap, `Target >= 32 GiB` UMA / `Target >= 6–8 GiB` dGPU HDR gate, 5-pass `RenderGraphPlan`, `SrxShaderPack` loader, Dual Kawase blur, `Edr16Float`, and user `Shulni-FX` execution).
* **Fix:** Scope `Detailed Implementation Plan` strictly to `Gfx-M1` (`BackdropLeaf` and opacity guardrails above `morph.md`). Move `Gfx-M2`/`Gfx-M3` to a non-normative roadmap gated on live GPU `W1`–`W4` and Phase-0 measurements.

### `PN-B2` — Duplicate `morph.md` Deliverables, Premature `pn-web` Scope, and Incomplete Wave 3 ABI Sync
* **Stages:** 5, 8, 9
* **Lines:** `L17`, `L57`, `L64–66`, `L313–316`, `L323–327`, `L341–351`
* **Defect:** Items 2 and 4 repeat `begin_sealed_safety()` and `PacingMode::Interactive120Hz -> InteractiveNative` (already owned by `morph.md`). Item 7 expands `crates/pn-web/src/wgsl.rs` to validate `SrxShaderPack`, contradicting `renderer.md` (`Target <= 2.0 MiB` gzip, static `GLYPH_GRID_WGSL`). Item 8 edits `wave3/pn_core/abi/pn_core.h` without `.sn` sources, `crates/pn-ffi/src/wave3.rs` mirrors, or `cargo xtask abi sync` (breaks `G16-ABI-FLAT-SLAB`).
* **Fix:** Delete duplicated `morph.md` deliverables, keep `pn-web/src/wgsl.rs` on static `GLYPH_GRID_WGSL`, and defer Wave 3 C11 ABI updates until `Gfx-M1` Rust types stabilize.

### `PN-B3` — Circular Crate Dependency and Excluded `crates/pn-ffi` Gap
* **Stages:** 5, 7, 8, 9
* **Lines:** `L71`, `L78`, `L132–141`, `L151`, `L270–280`, `L332–335`, `L362–366`
* **Defect:** Mermaid draws `pn-render --> pn-ffi`, creating a cycle because `crates/pn-ffi` already depends on `pn-core` and `pn-render` for Wave 2/3 C11 `DualVerify`. `prangri/Cargo.toml:15-23` excludes `crates/pn-ffi` with empty `[dependencies]`, so `cargo fmt/clippy/test/deny --workspace` all skip it. Text alternates between `pn-ffi` and `pn-gpu-sys`.
* **Fix:** Keep `pn-ffi` strictly as the C11 parity harness. Place `Gfx-M1` `BackdropLeaf` FFI in one narrow excluded leaf crate that depends on `pn-core`/`pn-render` (inverting the arrow), add its `Cargo.toml` to Target Files, and add `--manifest-path` `fmt`/`clippy`/`test`/`deny` commands to Verification Plan.

### `PN-B4` — `UiTelemetryEvent`/`RingTelemetrySink` Mismatch and `ADR-0005` Namespace Leaks
* **Stages:** 5, 7, 9
* **Lines:** `L82`, `L109–117`, `L131–161`, `L199–203`, `L222–229`, `L318–322`
* **Defect:** Item 3 treats `UiTelemetryEvent` as an enum and leaves `RingTelemetrySink` unchanged; in `crates/pn-core/src/telemetry.rs:42-53,163-171`, `UiTelemetryEvent` is a flat struct and `RingTelemetrySink` stores only `pinned_startup`. CUJ 5 also cites Sharbh-only `SrxCapRing`, and prose leaks `srxd`, `Cedar`, `OrgMdm`, `P-13`, `CMD_UI_EFFECTS_YIELD`, `UiEffectsYieldAck`, and `shunya-dark` (violating `ADR-0005`).
* **Fix:** Replace Sharbh nouns with portable Prangri traits (`RingTelemetrySink`, `HostPolicyCeiling`, `SealedSafety`, `TrueBlackOled`, `ExternalYieldRequest`). Add explicit `Option<...>` fields to `UiTelemetryEvent` and a pinned fault slot to `RingTelemetrySink`.

### `PN-B5` — Optical Zone, Clear-Color, Minimum Opacity Floor, and HDR Contradictions
* **Stages:** 5, 6, 7
* **Lines:** `L23–30`, `L67`, `L70`, `L79`, `L89`, `L103–105`, `L113–115`, `L128–129`, `L187–194`, `L202`, `L213`, `L225`
* **Defect:** Prose uses bare `Layer 0` (violating the "no bare numeric layer names" rule) and mixes five numbering systems. `L25` labels `RenderBand 2` as `(SealedSafety)` instead of `Overlay / SealedSafety pass` (`display_list.rs:33-37`). `content_opacity_bps` lacks a minimum floor under `low_contrast_opt_in`. The `0.92 -> 1.0` linear-light snap lacks explanation. Pass 0 `(0,0,0,0)` clear leaks foreign windows or `#000000` when shaders pause on `SealedSafety`. Pass 2 SDR clamp contradicts Zone 1 HDR media previews.
* **Fix:** Collapse to `RenderBand 0..2` + `begin_sealed_safety()`. Enforce a hard `>= 5_000 bps` floor under `low_contrast_opt_in`. Explain the `0.92` APCA `|Lc| >= 75` snap inline. Clear Pass 0 to theme `bg_canvas` during suspension. Keep HDR media previews in the non-normative `Gfx-M3` roadmap as a scissor-clipped subpass.

### `PN-B6` — Unclosed Open Questions, Missing Signatures, and Boot Sentinel vs. `Dormant0Hz`
* **Stages:** 5, 7, 9
* **Lines:** `L73`, `L84`, `L95`, `L102`, `L106–110`, `L145`, `L162–203`, `L229–238`, `L311–341`
* **Defect:** `Q1`–`Q3` remain open while `DetailedRange` assumes constants (`Target <= 48 MiB`, HDR stem darkening). `BackdropLeaf`, `GpuRenderLeaf`, `ShaderPackManifestView`, `ShaderPassId`, `ClampReason`, and error enums lack signatures. `HdrSurfaceMode { Sdr8Bit, Edr16Float }` omits `Auto`. `graphics-boot-sentinel.v1` disarms after `3` presented frames, which falsely quarantines clean `Dormant0Hz` launches (`1` frame + quit) and races across multiple windows.
* **Fix:** Close `Q1`–`Q3` (deferring `Gfx-M2`/`Gfx-M3` constants behind Phase-0). Define `BackdropLeaf`, `BackdropLeafError`, and `ClampReason` for `Gfx-M1`. Split `HdrPolicyMode { Off, Auto }` from `HdrSurfaceMode`. Defer `graphics-boot-sentinel.v1` to `Gfx-M2` with Frame-0 fence / clean-exit disarm.

### `PN-B7` — Untagged Metrics and Invalid ADR Filename Pattern
* **Stages:** 7, 9
* **Lines:** `L60`, `L71`, `L79`, `L113`, `L116`, `L135`, `L217–218`, `L301`, `L352`
* **Defect:** Metrics lack `Target` or `Measured (...)` tags (`prangri/AGENTS.md`): `<= 8 KiB` (`L60`), `> 144 Hz` / `<= 144 Hz` (`L71`, `L113`, `L116`, `L217–218`), `0 B` (`L79`), `<= 250 ms` (`L135`), and `0 ms` (`L301`). Item 9 writes `adr/ADR-NNNN-graphics.md` instead of `adr/NNNN-graphics.md` (`prangri/adr/README.md:8`).
* **Fix:** Tag every performance, memory, latency, and bundle figure with `Target` or `Measured (...)`. Rename `adr/ADR-NNNN-graphics.md` to `adr/NNNN-graphics.md`.

### `PN-B8` — ASD-STE100 Issue 9 Violations and Undefined Acronyms / IDs
* **Stages:** 6, 7
* **Lines:** `L14`, `L36`, `L42`, `L50`, `L53`, `L56–57`, `L70`, `L77–89`, `L97`, `L102`, `L106–108`, `L118–128`, `L213–236`, `L244–275`, `L293`, `L302`, `L319–359`
* **Defect:** Overlong sentences (`> 25` words, e.g., `L70` = 34w, `L86` = 32w, `L106` = 39w, `L229` = 33w, `L235` = 35w, `L264` = 36w), non-TN `-ing` forms (`shipping`, `compositing`, `breaching`, `blending`, `rejecting`, `relaunching`), promotional `gaming-grade`, and verb `weakens` used as noun (`L102`). Undefined standalone terms: `P-13`, `INV-SURF-02`, `G17`/`G18`, `W1`–`W5`, `SRX_ABI_VERSION`, intermediate `F0`–`F4` names, `two-halves`, `MPO`, `LFC`, `EDR`, `PSS`, `APCA-W3`, `UMA`, `dGPU`, `iChannel0`, and Wave 3 `.sn` parity.
* **Fix:** Rewrite flagged lines under `<= 25` descriptive / `<= 20` procedural words in active simple tenses without `-ing` verbs or promotional words. Expand Glossary with every acronym, tier name, and internal ID.

## Majors

* **`PN-M1` (Stage 7 — Duplicate Authority):** `GraphicsFaultStage`, `GraphicsFaultRecord`, `VramAccounting`, and `graphics-boot-sentinel.v1` are defined normatively in both `prangri/design/graphics.md` and `design/graphics.md`. Add explicit Single-Authority rows (Prangri owns pure-data GPU DTOs; Sharbh owns host sentinel policy).
* **`PN-M2` (Stage 7 — Creation-Time Latch vs. Fullscreen Flip):** `L89` bans all mid-session `CAMetalLayer.setOpaque()` flips while `L97–98`/`L205–206` transition Regime 1 to Regime 2 on fullscreen. Narrow `L89` to "zero mid-scroll or per-frame flips" or keep fullscreen creation-latched.
* **`PN-M3` (Stages 5, 7 — `OffscreenPool` Thrash, Fence Timeout UAF, and 4K Dual Kawase):** Destroying targets on every `Dormant0Hz` typing pause causes 1-frame pop-in (`L214–215`). Freeing in-flight textures after `Target <= 250 ms` timeout risks GPU UAF (`L214`). `Target <= 1.0 ms` Dual Kawase at `1440p` becomes `Target ~2.25 ms` at 4K, exceeding `Target 480 Hz` (`Target 2.08 ms`) and `Target 540 Hz` (`Target 1.85 ms`). Retain pool briefly across short idle, use deferred-reclaim queue on timeout, and disable/rate-cap blur above `Target 144 Hz`.
* **`PN-M4` (Stages 7, 9 — Unauthenticated `SrxShaderPack` Crypto Split):** Zero-dep `pn-core` cannot link `blake3`/`ed25519-dalek`. Split structural parsing (`pn-core`) from cryptographic verification (host/leaf crate) and cross-reference `shulni/design/rfc-shaders.md`.
* **`PN-M5` (Stages 6, 7, 8, 9 — Unit Mismatch and Deferred Struct Weeds):** Prose uses float `0.85`/`0.80` while structs use unchecked `u16` `*_bps` instead of `morph.md`'s `Bps(u16)`. Remove `Gfx-M2`/`Gfx-M3` inline struct layouts (`VramAccounting`, `RenderGraphPlan`) from `Gfx-M1` Technical Plan §1 and standardize `ShaderCircuitBreaker` naming (`morph.md:122`).
* **`PN-M6` (Stages 7, 9 — `G17`/`G18` Bitmask Decision):** `G17`/`G18` are not live yet (`prangri/crates/pn-xtask/src/gates.rs:7` hardcodes `EXPECTED_LIVE_GATES = 20`). Lock all new checks as sub-checks inside `G17`/`G18` (`0` new top-level bits; `22` live gates post-`morph.md`).
* **`PN-M7` (Stage 9 — Concrete `two-halves` Test Assertions):** Enumerate exact test names and pass/fail bounds in `graphics_contract.rs` and `graphics_gates.rs`, plus the exact Tier-2 offscreen GPU command.

## Nits

* **`PN-N1` (Stage 5):** Remove compute/3D from Goals (`L103`) and Open Questions (`L121`); keep strictly in `Non-Goals`.
* **`PN-N2` (Stage 7):** Tag `Target 0 submits in the 1–55 Hz OLED LFC band` and add `cargo xtask plan check`, `cargo xtask agents check`, and `cargo xtask changelog check` to Verification Plan.
* **`PN-N3` (Stage 6):** Gloss `PN-AF-002`, `N-1`, `VRR`, `DWM`, `Dual Kawase`, and the `Target`/`Measured` convention.
* **`PN-N4` (Stage 7):** Drop passive `Rejected by author:` prefixes and decorative adverbs (`directly`, `cleanly`, `strictly`, `automatically`).

## Stage 8 Intermediate Zoom Out Disposition

| Proposed Stage 5–7 Mitigation | Disposition | Rationale |
| :--- | :---: | :--- |
| Scope Detailed Implementation Plan to `Gfx-M1` only | **KEEP** | Matches current CPU-only `SoftwareCompositor` reality and unmeasured Phase-0 gates. |
| Remove duplicate `begin_sealed_safety()` / `InteractiveNative` / `pn-web` / Wave 3 ABI | **KEEP** | Eliminates duplication with `morph.md` and `renderer.md`. |
| 3-state `OffscreenPool` (`Resident`/`Volatile`/`Evicted`) in `Gfx-M1` | **DEFER** | Zero live GPU backend exists; keep out of normative `Gfx-M1` spec. |
| `RGB10A2Unorm` PQ + scoped HDR subsurfaces in `Gfx-M1`/`Gfx-M2` | **DEFER** | Premature multi-surface compositor sync complexity; 1-line note under `Gfx-M3` roadmap only. |
| Speculative `pn-gpu-sys` scaffolding `GpuRenderLeaf` | **CUT/NARROW** | Keep `Gfx-M1` excluded leaf strictly to `BackdropLeaf`; defer `GpuRenderLeaf` to `Gfx-M2`. |
| PID/boot-nonce `graphics-boot-sentinel.v1` in `Gfx-M1` | **DEFER** | `Gfx-M1` runs no custom shaders or HDR swapchains; defer minimal sentinel to `Gfx-M2`. |
| Deferred `Gfx-M2`/`Gfx-M3` inline Rust structs in Technical Plan §1 | **CUT** | Reduces altitude drop and drift risk against `morph.md`. |

## Traceability Matrix

| Consolidated ID | Source Stage Findings |
| :--- | :--- |
| `PN-B1` | Stage 5 ZO-1; Stage 8 KEEP-1; Stage 9 IR-1 |
| `PN-B2` | Stage 5 ZO-2, ZO-5; Stage 8 KEEP-2; Stage 9 IR-5, CD-2 |
| `PN-B3` | Stage 5 ZO-3; Stage 7 D-1, ST-3; Stage 8 MAJ-1; Stage 9 IR-2, CD-1 |
| `PN-B4` | Stage 5 ZO-3; Stage 7 D-8; Stage 9 CD-3, CD-6 |
| `PN-B5` | Stage 5 IC-4; Stage 6 C-1, C-2, C-3; Stage 7 D-4; Stage 9 CD-5 |
| `PN-B6` | Stage 5 IC-1; Stage 7 D-3, D-5; Stage 9 IR-1, IR-2, IR-4 |
| `PN-B7` | Stage 7 ST-1, ST-2; Stage 9 IR-7, CD-4 |
| `PN-B8` | Stage 6 C-4, C-5, C-9, C-10; Stage 7 STY-1..22 |
| `PN-M1` | Stage 7 ST-4; Stage 9 IR-3 |
| `PN-M2` | Stage 5 IC-5; Stage 7 D-9 |
| `PN-M3` | Stage 5 IC-2; Stage 7 D-6, D-7 |
| `PN-M4` | Stage 7 D-2; Stage 9 IR-3 |
| `PN-M5` | Stage 6 C-7; Stage 7 D-8; Stage 8 NIT-1; Stage 9 IR-5 |
| `PN-M6` | Stage 5 IC-6; Stage 7 D-10; Stage 9 IR-4, CD-5 |
| `PN-M7` | Stage 9 IR-6 |
| `PN-N1`..`PN-N4` | Stage 5 ZO-7; Stage 6 C-12; Stage 7 ST-5, STY-23 |

## Resolution Ledger

| ID | Status | Resolution Applied in `graphics.md` |
| :--- | :---: | :--- |
| `PN-B1` | Resolved | Scoped `Detailed Implementation Plan` strictly to `Gfx-M1`; moved `Gfx-M2`/`Gfx-M3` to non-normative roadmap. |
| `PN-B2` | Resolved | Removed duplicate `morph.md` deliverables, `pn-web/src/wgsl.rs` changes, and premature Wave 3 C11 ABI edits. |
| `PN-B3` | Resolved | Kept `pn-ffi` for C11 parity only; added excluded leaf `crates/pn-backdrop-sys` depending on `pn-core` plus `--manifest-path` checks. |
| `PN-B4` | Resolved | Replaced Sharbh nouns with portable Prangri terms; added optional fields on flat `UiTelemetryEvent` and `pinned_fault` on `RingTelemetrySink`. |
| `PN-B5` | Resolved | Unified on `RenderBand 0..2` + `BackgroundPass`, added `>= 5_000 bps` floor, explained `9_200 bps` snap, and cleared suspended background to `bg_canvas`. |
| `PN-B6` | Resolved | Closed `Q1`–`Q3`, defined `Gfx-M1` `BackdropLeaf`/`ClampReason`/`HdrPolicyMode` APIs, and deferred boot sentinel to `Gfx-M2`. |
| `PN-B7` | Resolved | Tagged all performance/memory/refresh figures with `Target` or `Measured` and renamed `adr/NNNN-graphics.md`. |
| `PN-B8` | Resolved | Rewrote flagged lines in ASD-STE100 Issue 9 style and expanded the Glossary with acronyms and IDs. |
| `PN-M1` | Resolved | Updated Single-Authority table separating Prangri pure-data DTOs from Sharbh host sentinel policy. |
| `PN-M2` | Resolved | Narrowed `setOpaque()` ban to zero mid-scroll and per-frame flips. |
| `PN-M3` | Resolved | Noted brief idle pool retention, deferred-reclaim queue on timeout, and blur cap above `Target 144 Hz` in `Gfx-M2` roadmap. |
| `PN-M4` | Resolved | Split `SrxShaderPack` structural parsing (`pn-core`) from cryptographic verify (host or leaf crate). |
| `PN-M5` | Resolved | Standardized on `Bps` from `pn-core::fidelity`, `ShaderCircuitBreaker` naming, and removed deferred inline structs from §1. |
| `PN-M6` | Resolved | Locked new checks as sub-checks inside `G17`/`G18` (`0` new bits; `22` live gates post-`morph.md`). |
| `PN-M7` | Resolved | Added concrete test names, pass/fail assertions, and reserved Tier-2 GPU command. |
| `PN-N1`..`PN-N4` | Resolved | Removed compute/3D from Goals/Q&A, tagged OLED LFC target, added repo gate commands, glossed terms, and dropped passive prefixes. |
