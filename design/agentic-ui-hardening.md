# Prangri (`pn`) Deterministic Hardening, Wave 3 Retirement Gate, and `ADR-0008`

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Implemented
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-26
* **References:** [Core Principles](../principles/README.md) | [Architecture](./architecture.md) | [Roadmap](./roadmap.md) | [Feature Freeze](../features/freeze.md) | [Toolkit Dossiers](../dossiers/README.md) | [ADR Index](../adr/README.md) | [Plan Backlog](../plan/README.md) | [ABI Spec](../specs/abi.md) | [Seam Spec](../specs/seam.md) | [Renderer Spec](../specs/renderer.md)

---

## Overview

This design defines a phased engineering plan for **Prangri (`pn`)**, the GUI toolkit of the **Sharbh Trinity** (`Sharbh` / `srx`, `Shulni` / `.sn`, and `Prangri` / `pn`).

The plan keeps the **Sharbh Trinity** boundary and fixed invariants:

* `Apache-2.0` core license (`LICENSE:1-2`, `Cargo.toml:29`, `AGENTS.md:11`) and the closed eight-license SPDX allowlist.
* Resource caps (`Target`): `<= 32 MiB` SBC `VmRSS`, `<= 180 MiB` desktop PSS, `<= 2.0 MiB` gzip Web (`pn-web`), `0 Hz` idle dormancy, and zero-JS core.
* Flat-slab C11 ABI (`SRX_ABI_VERSION = 1u`) isolated inside `pn-ffi`, with `#![forbid(unsafe_code)]` across the ten bootstrap crates.
* Security and governance contracts: `INV-GUI-02`, `INV-GUI-08`, `VER-SURF-27`, `K-INV-12`, and `PN-AF-001`–`PN-AF-010`.

`ADR-0008` is **Accepted** (`875eae1`) under [adr/](../adr/README.md). Stages 0 through 3 (`19cff14`, `b2549e1`, `875eae1`, `ea09602`) and follow-up parity fixes (`f7e2e37`, `125c2b7`) are merged on `main`. Post-soak Rust oracle retirement is defined in [wave3-oracle-retirement.md](./wave3-oracle-retirement.md). Deferred scoped `AgentSnapshot` accessibility delivery stays outside this scope until `srx` specifies concrete consumer intents. Excluded web/arcade crates (`pn-arcade*`, `pn-island*`) are outside Phase 0 scope.

The plan tracks four execution stages in order:

1. **Stage 0 — Phase 0 Standalone PR (zero C11 ABI change):** Fix security, modal state, redaction, telemetry, shader, gate, license, and skill-template defects.
2. **Stage 1 — Dossier Batch 1 PR:** Add `gpui-kit` and `libghostty` as six-framework `Foundation` dossiers and update `dossiers/README.md` (`16` to `18`, `Foundation: 3` to `5`, `Interop: 0`).
3. **Stage 2 — Wave 3 Gate Wiring and Governance ADR:** Wire `SRX_CORE_BACKEND`, create `ADR-0008`, and update specs and `plan/` tasks.
4. **Stage 3 — `ADR-0008` Implementation:** Add `sn_overlay__overlay_pop_protected`, guard `sn_overlay__overlay_dismiss`, add bounded offline `dump-state` and `replay` CLI commands, and verify `SBC_SLAB` parity.

---

## The Problem

A five-track survey and live codebase audit found four groups of defects and gaps inside Prangri.

### 1. `SafetyModal` Bypasses, Orphan State, and Missing Key/Render Wiring

* `PrangriWorkbench::handle_key_chord` (`crates/pn-shell/src/workbench.rs:736-742`) reads `KeyContext::SafetyModal` from `overlays.top()`, then calls LIFO `self.overlays.pop()` (`crates/pn-core/src/overlay.rs:127`).
* That call bypasses `OverlayDispatcher::pop_protected()` (`crates/pn-core/src/overlay.rs:147`), allowing `Escape` to dismiss a `SafetyModal` (`VER-SURF-27`).
* Pushing a lower-layer overlay after a `SafetyModal` causes `Escape` or `Enter` to pop the wrong entry.
* Popping `LANE_B_QUARANTINE_MODAL_ID` leaves `lane_b_quarantine = Some(active: true)`. That blocks `handle_clipboard` (`crates/pn-shell/src/workbench.rs:780-782`) until restart. Orphan state also affects `optical_frontier`, `airgap_view.pending_receipt`, and `proximity_view.pairing_sheet`.
* `APPROVAL_ESC_MICRO_HINT` (`crates/pn-widgets/src/safety.rs:15-16`) reads `"Press Alt+A to minimize, or choose Allow or Deny."`. `KeyAction` and `KeybindingResolver::with_defaults()` (`crates/pn-platform/src/keymap.rs:79-121`) omit `Alt+A`. `KeyChord` (`crates/pn-platform/src/keymap.rs:28-46`) provides only `plain()` and `ctrl()`, not `alt()`.
* `PrangriWorkbench::step_frame` (`crates/pn-shell/src/workbench.rs:1027-1059`) emits `ShadowRect` unconditionally and skips `SafetyCapsuleCard::paint`. `SafetyCapsuleCard::paint` (`crates/pn-widgets/src/safety.rs:119`) already checks `allows_elevation_shadow()`, but omits `self.summary`. `ThreadTimelineWidget::paint` (`crates/pn-widgets/src/thread.rs:237`) checks only `!= SbcThemeId::ShunyaDark`, missing `HcDark` and `HcLight`.
* `ToggleRail` shares the `MorphWorkspace` path (`crates/pn-shell/src/workbench.rs:716-718,742-749`), and `PrangriWorkbench` lacks a `left_rail_open: bool` field. `OpenCommandPalette` (`crates/pn-shell/src/workbench.rs:730`) drops `OverlayError`.

### 2. Missing Secret Patterns and Missing Incident Telemetry

* `scrub_k_inv_12` (`crates/pn-core/src/telemetry.rs:64-136`) already scans linearly without per-character allocation (`eq_ignore_ascii_case`, lines `124-130`). However, it matches only `bearer ` (case-insensitive), `password=`/`token=`/`secret=`/`api_key=`, and `sk-`/`ghp_`/`AKIA`.
* It misses JSON `"token":"..."`, colon headers (`Authorization:`), `gho_`, `ghs_`, `glpat-`, `xoxb-`, `AIza`, JWTs (`eyJ`), PEM private key blocks, and URL userinfo credentials.
* `PrangriWorkbench` creates `RingTelemetrySink` (`crates/pn-shell/src/workbench.rs:167,216,281`) without calling `record(...)`.
* Four `a11y.push_input_update(...)` calls (`crates/pn-shell/src/workbench.rs:562-568,608-614,761-767,789-795`) discard their `A11yCommit` returns. Modal calls pass `A11yRole::TextInput` instead of `ModalDialog` or `SafetyBanner`.

### 3. Gate, Shader, JSON Escaper, and Ledger Drift

* `gate_g11_intent_reentrancy` (`crates/pn-shell/src/gates.rs:456-472`) returns literal `Err(SeamError::ReentrantDrain)` at line `467` instead of calling `drain_with` recursively. `PrangriWorkbench::intents` (`crates/pn-shell/src/workbench.rs:171,220,297`) never receives pushes or drains.
* `gate_g14_sbc_workloads` (`crates/pn-shell/src/gates.rs:492`) passes `TARGET_*` constants into `evaluate_g14_budget` and reports a pass, conflicting with `PN-AF-010`.
* `GLYPH_GRID_WGSL` (`crates/pn-web/src/wgsl.rs:71`) returns `mix(bg, fg, edge * 0.0)`. `validate_wgsl_static_contract` (`crates/pn-web/src/wgsl.rs:110-116`) checks only annotations and length.
* `SoftwareCompositor::submit_frame` (`crates/pn-render/src/compositor.rs:514-515`) already calls `list.finalize()?`, so calling it in `step_frame` only normalizes the error variant. `IntentQueue::drain_with` (`crates/pn-seam/src/intent.rs:129-146`) pops and discards a failing intent without metadata.
* `GateSuiteReport::to_json()` (`crates/pn-shell/src/gates.rs:62-80`, `push_json_escaped`) already escapes all C0 controls `< 0x20`. By contrast, `crates/pn-platform/src/state.rs:377-390` (`escape_json_str`) omits `< 0x20` escaping, and `crates/pn-xtask/src/abi.rs:456-465` escapes only `"` and `\`.
* Stale `MIT` core-license text remains in `principles/README.md:34`, `principles/cleanroom.md:1,8,13`, `principles/shulni.md:42`, and `features/freeze.md:56-57`. Authoritative license is `Apache-2.0` (`LICENSE:1-2`, `Cargo.toml:29`, `AGENTS.md:11`).
* Stale `pg-*` crate prefixes remain at `crates/pn-shell/src/bin/srx-gui.rs:405` and `crates/pn-site/src/prangri/proofs.rs:509`.
* `features/freeze.md` and `features/ledger.yaml` mark `PN-F-032` as `planned`, while `plan/README.md` marks `t-pn04-ime-dpi-spike` and `t-pn04-pn-ffi-leaf` as `done`.
* `dossiers/sources.md` lists `zed-industries/zed` (needs confirmation against any standalone `gpui` mirror), `marc2332/freya` (moved to `freya-rs/freya`), and `vizia` as "OpenGL legacy" (now Skia / `skia-safe`). `dossiers/gpui/README.md:10` points to `zed-industries/zed`. `.agents/skills/dossier-audit/SKILL.md:3,15` lists `5` frameworks instead of `6`.

### 4. Missing Offline Inspection and Wave 3 Parity Limits

* `SrxDisplayList`, `LayoutTree`, and `PrangriWorkbench` lack bounded JSON dumps. `DisplayOp::GlyphSlab` (`crates/pn-core/src/display_list.rs:64-74`) stores character counts instead of UTF-8 byte offsets. `SoftwareCompositor` fields `glyph_text`, `shaped_runs`, and `atlases` (`crates/pn-render/src/compositor.rs:30-32`) are private.
* `wave3/pn_core/src/overlay.sn` omits `overlay_pop_protected`, and `overlay_dismiss` (`overlay.sn:54`) lacks a `SafetyModal` guard.
* Wave 3 fixed-slab structs use small inline capacities (`SignalGraph64` = `64` with 64-bit masks, `OverlayStack32` = `32`, `TvGrid16` = `16`, `CodeEditor128` = `128`, `UnifiedDiff64` = `64`, `Palette32` = `32`, `IntentRing256` = `256`, `FrameSlab4096` = `4096`, `ObserverTable64` = `64`). Desktop Rust limits (`10_000` signals, `50_000` lines) cannot fit in frozen `SRX_ABI_VERSION = 1u` structs.
* `specs/seam.md:32` defines `SRX_GUI_BACKEND=gpui|srx-sbc`, colliding with `crates/pn-ffi/src/rollback.rs:13` (`SRX_GUI_BACKEND=rust|shulni|dual`).

---

## Goals

All Prangri goals use renderer, security, determinism, and budget metrics (`Target` until measured on named hardware). `SharbhDev/shulni` and `SharbhDev/sharbh` own LLM first-pass compile metrics.

### Stage 0 — Phase 0 Remediation (Zero C11 ABI Change)

* Tests pass for `SafetyModal`: `Escape` cannot dismiss it, lower-layer overlays cannot invert priority, `Alt+A` sets `OverlayState::Minimized` without clearing quarantine, and `resolve_safety_modal(id, Allow | Deny)` clears backing state so clipboard paste works.
* `SafetyCapsuleCard::paint` renders `title`, `summary`, and `APPROVAL_ESC_MICRO_HINT`. `ThreadTimelineWidget::paint` emits `0` `ShadowRect` ops on `ShunyaDark`, `HcDark`, and `HcLight`. `sanitize_lane_b_text` runs at the `workbench.rs` boundary before widget and modal construction.
* `scrub_k_inv_12` keeps linear zero-allocation scanning, emits `[REDACTED:secret]`, handles unclosed PEM headers by redacting to EOF, and redacts all listed token/key-value/header/URL patterns (including `xoxb-` and case-insensitive `Bearer `).
* `RingTelemetrySink::record` receives workbench security and rejection events (`safety_modal_esc_blocks`, `overlay_errors`, `sanitized_payload_count`, `stale_handle_rejects`). Modals emit `A11yRole::ModalDialog` or `A11yRole::SafetyBanner` and retain `A11yCommit` returns.
* `gate_g11_intent_reentrancy` executes recursive `drain_with` entry. `gate_g14_sbc_workloads` keeps `G14a_BudgetFormula` (`Target`, status `harness_ready`) in `live_gates` (`EXPECTED_LIVE_GATES = 20`) and tracks `G14b_HardwareMeasured` in `roadmap_gates` (`planned`).
* `GLYPH_GRID_WGSL` samples a packed `r8unorm` `8x16` font atlas (`< 2 KiB` raw, `Target`), re-exported from `pn-sbc` through `pn-render` to `pn-web`, with structural binding checks.
* `PrangriWorkbench` drives `self.intents` (`DrainError` carries the failed `UiIntent`). Existing `push_json_escaped` and upgraded `state.rs::escape_json_str` handle RFC 8259 escaping.
* Zero stale `MIT` core-license lines in `principles/` and `features/freeze.md`, zero stale `pg-*` lines at `srx-gui.rs:405` and `proofs.rs:509`, `PN-F-032` set to `done`, `dossiers/sources.md` updated (`gpui`, `freya`, `vizia`), and `.agents/skills/dossier-audit/SKILL.md` updated from `5` to `6` frameworks.

### Stage 1 — Dossier Batch 1

* Add two complete six-framework `Foundation` dossiers: `dossiers/gpui-kit/README.md` (`https://github.com/longbridge/gpui-kit`, `Apache-2.0`; mark `Disqualified` if transitive SPDX audit finds copyleft or `OFL-1.1`) and `dossiers/libghostty/README.md` (`https://github.com/ghostty-org/ghostty`, `MIT`; proprietary icons excluded, `pn-ffi` isolated).
* Update `dossiers/README.md` totals (`16` to `18`, `Foundation: 3` to `5`, `Interop: 0` unchanged).

### Stage 2 — Wave 3 Gate Wiring and Governance ADR

* Rename `crates/pn-ffi/src/rollback.rs` env var to `SRX_CORE_BACKEND=rust|shulni|dual`, reconciling `specs/seam.md` and `design/roadmap.md`.
* Create `adr/0008-abi-parity-and-snapshot-replay.md` and align `specs/` and `plan/`.

### Stage 3 — `ADR-0008` (Proposed) `SBC_SLAB` Parity and Offline Inspection

* Preserve all existing `SRX_ABI_VERSION = 1u` struct layouts (`srx_overlay__OverlayStack32_t = 592u`, `srx_intent__IntentItem_t = 8u`, `srx_res_* = 16u/24u` for scalar/`FrameSlice` results, `232u` for `srx_res_tv__TvGrid16_tv__TvErr_t`).
* Add `sn_overlay__overlay_pop_protected` and guard `sn_overlay__overlay_dismiss` against `SafetyModal`.
* Achieve `0` mismatches under `DualVerify` on existing `SBC_SLAB` limits (`pn-wave3-soak` iteration cap), keeping `DESKTOP_ARENA` Rust-authoritative.
* Produce byte-identical canonical JSON and FNV-1a hashes across repeated `srx-gui dump-state` and `srx-gui replay --events` runs (`Target`: `<= 32 MiB` SBC `VmRSS`).

---

## Non-Goals

* No binary TLV card IR, `OpOrigin` band gating, or `ADR-0010` inside `pn` now. Translate agent surfaces in `srx` onto existing `pn` widgets until a measured gap appears.
* No LLM first-pass compile metrics inside `pn`.
* No full six-framework dossiers for `ratatui`, `zylix`, `warp-warpui`, `egui-snarl`, or workflow apps (`comfyui`, `n8n`, `langflow`, `rivet`, `flowise`, `xyflow`, `retejs`). Do not append those 15 out-of-scope entries to `dossiers/sources.md`. Keep `dossiers/README.md` at `Interop: 0`.
* No JSON/JSONL parser inside **runtime renderer crates** (`pn-core`, `pn-layout`, `pn-render`, `pn-widgets`, `pn-sbc`, `pn-web`). Offline CLI/state tooling (`srx-gui replay`, `pn-platform::state`) reuses the existing bounded `JsonParser`.
* No QuickJS, expression evaluator, RFC 6902 `copy`/`move`/`test`, or wall-clock timers inside `pn-*`.
* No `AG-UI`, `MCP Apps` iframe, `W3C WebMCP` JS shim, or vision/OCR/VLM runtimes inside `pn-*`.
* No `.sn` compiler syntax, LSP, or `--output-json` compiler work inside `SharbhDev/prangri`.
* No contract or scope changes to frozen `PN-F-001`–`032` without an accepted ADR. Accuracy/status reconciliation of existing rows (`PN-F-032` to `done` and defect notes) is allowed in Phase 0.
* No `DESKTOP_ARENA` C11 sparse-graph ABI migration in this wave. Note: `SN-PREREQ-1..3` are already closed (`plan/README.md`, `specs/abi.md:54`).
* No `ADR-0009` (`A11yNodeSnapshot`, `buffer_rev` CAS, `ExportAudience` allowlist, `dispatch_a11y_action`, or `EditableA11yThrottle` consolidation) in this wave. Defer until `srx` specifies concrete consumer intents.
* No `srx_diag_record_t` or parallel `_diag` C11 ABI wrappers under `SRX_ABI_VERSION = 1u`. Reconstruct bounds diagnostics caller-side inside `pn-ffi`.
* No new Cargo dependencies across `pn-core`, `pn-seam`, `pn-widgets`, `pn-web`, or standalone `pn-ffi` (`[dependencies]` stays empty).

---

## Open Questions

None.

### Locked Architectural Decisions

1. **ABI versioning policy:** Keep `SRX_ABI_VERSION = 1u` additive-only with existing struct layouts frozen.
2. **Wave 3 retirement scope:** Retire duplicate Rust code per submodule only after `DualVerify` parity passes on fixed `SBC_SLAB` limits (`DESKTOP_ARENA` stays Rust-authoritative).
3. **Minimal Cargo DAG:** Call `sanitize_lane_b_text` at the `workbench.rs` boundary (no cross-crate `SanitizedText`). Keep `pn-ffi` zero-dependency standalone. Re-export the `8x16` font ROM (`pn-sbc::font`) through `pn-render` so `pn-web` adds zero `pn-sbc` edge.
4. **Lean C11 surface and unified doc:** Cut `srx_diag_record_t` and parallel `_diag` wrappers; reconstruct bounds caller-side inside `pn-ffi`. Keep this specification as one lean unified document.
5. **Defer `ADR-0009`:** Ship Phase 0 modal `A11yRole` and `A11yCommit` retention now. Defer `A11yNodeSnapshot`, `buffer_rev` CAS, `ExportAudience`, and `dispatch_a11y_action` until `srx` defines consumer intents.
6. **Linear secret scrubbing (`K-INV-12`):** Run linear zero-allocation `scrub_k_inv_12` emitting `[REDACTED:secret]`, including redact-to-EOF on unclosed PEM blocks.
7. **Lean offline `dump-state` and `replay` defaults:** Emit `schema_version: 1`, `overlay_stack`, `modal_state`, `pane_rects`, `telemetry_ring`, `display_op_count`, bounded scrubbed `display_ops` summary, and `truncation_reason` with defaults `max_bytes = 65_536`, `max_ops = 1_024`, `max_events = 1_024`, and `max_file_bytes = 262_144`.

---

## Critical User Journeys (CUJs)

### CUJ 1: Protected `SafetyModal` Without Priority Inversion or Clipboard Lock

* **Given:** A `PrangriWorkbench` session has an active `LaneBQuarantine` `SafetyModal` and a lower-layer `Tooltip` pushed after it under `ShunyaDark` or `HcDark`.
* **When:** The user presses `Escape`, presses `Alt+A` to minimize, re-opens the modal via `Alt+A` toggle or Command Palette, chooses `Allow` or `Deny`, and pastes sanitized clipboard text.
* **Then:** `Escape` neither dismisses the `SafetyModal` nor pops the `Tooltip` out of order. `RingTelemetrySink` records the blocked `Escape`. `Alt+A` sets `OverlayState::Minimized` while keeping quarantine blocking active. Re-opening restores the modal focus trap. `Allow` or `Deny` clears `lane_b_quarantine`, and the subsequent paste succeeds.

### CUJ 2: Deterministic Offline Snapshot and Replay

* **Given:** A CI job runs `srx-gui` against a bounded `ReplayEvent` file using explicit deterministic timestamps.
* **When:** The CI job runs `srx-gui replay --events fixture.json` and `srx-gui dump-state` twice on the same commit.
* **Then:** Both runs emit byte-identical RFC 8259 JSON and matching FNV-1a digests, with `truncation_reason` set whenever a cap triggers.

### CUJ 3: Real-Path Gate Checks, Web Glyph Parity, and `SBC_SLAB` Parity

* **Given:** CI runs `cargo test --workspace`, `srx-gui gates --json`, `cargo xtask abi check`, `cargo xtask gates check`, and `cargo xtask site check`.
* **When:** `gate_g11_intent_reentrancy`, `G14a_BudgetFormula`, `GLYPH_GRID_WGSL`, and `SBC_SLAB` `DualVerify` run.
* **Then:** `G11` tests recursive `drain_with` entry. `G14a` reports `Target` formula status (`harness_ready`) while `G14b` stays `planned` in `roadmap_gates`. `GLYPH_GRID_WGSL` samples the packed `r8unorm` atlas. `DualVerify` reports `0` mismatches on `SBC_SLAB`.

---

## Technical Plan (Architecture)

### 0. System Boundary and Stage Flow (`Sharbh Trinity`)

`Sharbh` (`srx`) owns agent orchestration, `AG-UI`, `MCP`, `WebMCP`, and agent-to-widget translation above `StranglerSeam`. `Shulni` (`.sn`, `SharbhDev/shulni`) owns language syntax, LSP, and compiler diagnostics. `Prangri` (`pn`) remains a deterministic renderer with bounded offline inspection hooks.

```mermaid
flowchart LR
    Srx["srx (AG-UI, MCP, Policy)"] --> Seam["StranglerSeam (ViewModel)"]
    Seam --> Core["pn-seam / pn-core"]
    Core --> Shell["pn-shell (Dump / Replay)"]
    Core --> Ffi["pn-ffi / Wave 3 (.sn)"]
```

Execution order aligns prose, goals, and implementation stages:

```mermaid
flowchart TD
    S0["Stage 0: Phase 0 Standalone PR"] --> S1["Stage 1: Dossier Batch 1 PR"]
    S1 --> S2["Stage 2: ADR-0008 and SRX_CORE_BACKEND"]
    S2 --> S3["Stage 3: ADR-0008 SBC_SLAB Parity"]
```

### 1. Stage 0 — Phase 0 Security, Telemetry, Shader, Gate, and Ledger Fixes

* **Overlay state machine (no `SafetyDecisionToken` conflation):**
  * Route `KeyAction::DismissOverlay` in `crates/pn-shell/src/workbench.rs:736-742` through `OverlayDispatcher::pop_protected()` (`crates/pn-core/src/overlay.rs:147`).
  * Add `KeyChord::alt()` in `crates/pn-platform/src/keymap.rs:28-46` and bind `Alt+A` to `KeyAction::MinimizeSafetyModal` under `KeyContext::SafetyModal`.
  * Track `OverlayState::Active | Minimized` on `OverlayEntry`. `Alt+A` toggles `Minimized` without clearing quarantine or clipboard blocking; Command Palette also offers a re-open action.
  * Add `resolve_safety_modal(id, Allow | Deny)` to remove the `SafetyModal` and clear backing state (`lane_b_quarantine`, `optical_frontier`, `airgap_view.pending_receipt`, `proximity_view.pairing_sheet`).
  * Guard `OverlayDispatcher::pop()` (`overlay.rs:127`) and `OverlayDispatcher::dismiss(id)` so they cannot remove `OverlayLayer::SafetyModal`.
* **Widget sanitization and shadow gating:**
  * Call `sanitize_lane_b_text` at the `crates/pn-shell/src/workbench.rs` boundary before constructing `ThreadTimelineWidget`, `SafetyCapsuleCard`, and overlay modals (zero new crate edges).
  * Route `OverlayLayer::SafetyModal` rendering in `workbench.rs:1027-1059` through `SafetyCapsuleCard::paint` (rendering `self.summary`, `self.title`, and `APPROVAL_ESC_MICRO_HINT`). Call `self.compositor.set_glyph_buffer(glyph_buf)` after overlay rendering so `GlyphSlab` offsets stay valid.
  * Update `ThreadTimelineWidget::paint` (`crates/pn-widgets/src/thread.rs:237`) to check `theme.allows_elevation_shadow()` (`SafetyCapsuleCard::paint` at `safety.rs:119` already checks it).
* **Linear `scrub_k_inv_12` and workbench telemetry:**
  * Keep the existing linear zero-allocation loop in `crates/pn-core/src/telemetry.rs:64-136`. Change output marker to `[REDACTED:secret]` and update `scrub_tests` (`telemetry.rs:265-278`).
  * Add missing patterns: `=` and `:` key-value pairs (`password`, `token`, `secret`, `api_key`, JSON `"token":"..."`), `Authorization:` headers, case-insensitive `Bearer `, prefixes `sk-`, `ghp_`, `gho_`, `ghs_`, `glpat-`, `xoxb-`, `AIza`, JWT (`eyJ`), PEM private key blocks (redact-to-EOF if unclosed), and URL userinfo (`://user:pass@`).
  * Wire `RingTelemetrySink::record` in `workbench.rs` with bounded counters (`safety_modal_esc_blocks`, `overlay_errors`, `sanitized_payload_count`, `stale_handle_rejects`). Omit `a11y_commits_dropped` because no dropping A11y queue exists.
* **Workbench pipeline, A11y roles, and JSON escaping:**
  * Add `left_rail_open: bool` to `PrangriWorkbench` so `ToggleRail` differs from `MorphWorkspace`. Record `OverlayError` on `OpenCommandPalette`.
  * Change `IntentQueue::drain_with` (`crates/pn-seam/src/intent.rs:129-146`) to return `DrainError { failed_index, intent, cause, remaining }` so callers decide retry or drop without silent loss or head-of-line blocking.
  * Call `list.finalize()?` before `ops_submitted` calculation in `step_frame` to normalize error variants.
  * Change modal A11y roles in `workbench.rs:562-568,608-614` to `A11yRole::ModalDialog` or `A11yRole::SafetyBanner` and retain `A11yCommit` returns.
  * Reuse `crates/pn-shell/src/gates.rs:62-80` (`push_json_escaped`) and add C0 `< 0x20` escaping to `crates/pn-platform/src/state.rs:377-390` (`escape_json_str`). Provide `write_json_escaped(&mut impl core::fmt::Write, &str) -> core::fmt::Result` to avoid per-string allocation.
* **Re-entrancy, budget gates, and WebGPU atlas:**
  * Rewrite `gate_g11_intent_reentrancy` (`gates.rs:456-472`) using `RefCell` for recursive `drain_with` entry asserting `Err(SeamError::ReentrantDrain)`.
  * Keep `G14-sbc-workloads` as `G14a_BudgetFormula` (`Target`, status `harness_ready`) in `.srx/gates.yaml` `live_gates` (`EXPECTED_LIVE_GATES = 20` in `crates/pn-xtask/src/gates.rs:7`), and add `G14b_HardwareMeasured` to `roadmap_gates` (`planned`).
  * Re-export the clean-room `8x16` font ROM (`PN-F-021`, `crates/pn-sbc/src/font.rs`, `< 2 KiB` raw, `Target`) through `pn-render` so `pn-web` consumes it with zero `pn-sbc` edge. Pack it into an `r8unorm` atlas (`@group(0) @binding(0)` texture, `@group(0) @binding(1)` sampler) sampled by `GLYPH_GRID_WGSL`. Note that `contains_font_binaries: false` (`crates/pn-shell/src/gates.rs:427`) checks bundled external font files (`.ttf`, `.otf`, `.woff2`), not the built-in clean-room ROM. Check structural `@group`/`@binding`, `textureSample(`, and return derivation in `validate_wgsl_static_contract`.
* **License, fixture, and skill hygiene:**
  * Update stale `MIT` text to `Apache-2.0` (`principles/README.md:34`, `principles/cleanroom.md:1,8,13`, `principles/shulni.md:42`, `features/freeze.md:56-57`). No fragile `MIT` regex check in `pn-xtask/src/docs.rs`.
  * Fix `pg-*` to `pn-*` at `crates/pn-shell/src/bin/srx-gui.rs:405` and `crates/pn-site/src/prangri/proofs.rs:509`.
  * Set `PN-F-032` to `done` in `features/freeze.md` and `features/ledger.yaml` to match `plan/README.md`.
  * Fix the three stale entries in `dossiers/sources.md` (`gpui`, `freya`, `vizia`) and `dossiers/gpui/README.md:10` (confirming canonical upstream `gpui` URL first).
  * Update `.agents/skills/dossier-audit/SKILL.md:3,15` from `5` to `6` frameworks (adding `Go-to-Market (GTM) Strategy`) and run `cargo xtask agents render` (requires `srx-flow`).

### 2. Stage 1 — Dossier Batch 1

* Create `dossiers/gpui-kit/README.md` (`https://github.com/longbridge/gpui-kit`, `Apache-2.0`; verify transitive SPDX; mark `Disqualified` if copyleft or `OFL-1.1` appears).
* Create `dossiers/libghostty/README.md` (`https://github.com/ghostty-org/ghostty`, `MIT`; proprietary icons excluded; `pn-ffi` isolated).
* Update `dossiers/README.md` (`16` to `18`, `Foundation: 3` to `5`, `Interop: 0` unchanged).

### 3. Stage 2 — Wave 3 Gate Wiring and Proposed ADR

* Rename `ENV_GUI_BACKEND` in `crates/pn-ffi/src/rollback.rs:13` to `SRX_CORE_BACKEND` (`rust`, `shulni`, `dual`), keeping `SRX_GUI_BACKEND` (`gpui`, `srx-sbc`) free for `specs/seam.md:32`. Reconcile `design/roadmap.md:58`.
* Run `DualVerify` strictly from `pn-ffi` (`pn-wave3-soak`, `100_000` max iterations, `0` mismatches) on `SBC_SLAB` fixed limits only: `IntentRing256`, `FrameSlab4096`, `ObserverTable64`, `SignalGraph64`, `OverlayStack32`, `TvGrid16`, `CodeEditor128`, `UnifiedDiff64`, `Palette32`.
* Keep `DESKTOP_ARENA` (`10_000` signals, `50_000` lines) Rust-authoritative until a later slab-backed ABI wave. After a submodule deletes its Rust duplicate in a separate post-soak PR, rollback uses the prior release tag.

### 4. Stage 3 — `ADR-0008` (Proposed) ABI Parity and Offline Inspection

* Preserve `SRX_ABI_VERSION = 1u` struct sizes and offsets: `srx_overlay__OverlayStack32_t = 592u`, `srx_intent__IntentItem_t = 8u`, `srx_res_* = 16u/24u` (scalar/`FrameSlice`), and `srx_res_tv__TvGrid16_tv__TvErr_t = 232u`.
* Append `sn_overlay__overlay_pop_protected` and guard `sn_overlay__overlay_dismiss` against `SafetyModal` in `wave3/pn_core/src/overlay.sn` and `wave3/pn_core/abi/pn_core.h`. Reconstruct bounds and capacity diagnostics caller-side inside `pn-ffi` without adding parallel `_diag` C11 wrappers.
* Change `DisplayOp::GlyphSlab` producers and `SoftwareCompositor::draw_glyph_slab` (`compositor.rs:321-326`) from `.chars().count()` to validated UTF-8 byte offsets (`is_char_boundary`), and expose read-only getters on `SoftwareCompositor` for `glyph_text`, `shaped_runs`, and `atlases`.
* Add lean offline CLI commands `srx-gui dump-state` and `srx-gui replay --events` in `pn-shell` reusing `gates.rs::push_json_escaped`, `scrub_k_inv_12`, `pn-platform::state::JsonParser`, `read_regular_file_capped_nofollow`, and `write_atomic_nofollow` (`srx-gui.rs:64-219`).
* Emit `schema_version: 1`, `overlay_stack`, `modal_state`, `pane_rects`, `telemetry_ring`, `display_op_count`, a bounded scrubbed `display_ops` summary, and `truncation_reason`. Enforce default caps: `max_bytes = 65_536`, `max_ops = 1_024`, `max_events = 1_024`, and `max_file_bytes = 262_144`.

---

## Alternatives Considered

### Alternative A: Binary TLV Card IR and `OpOrigin` Band Gating Inside `pn` Now (`ADR-0010`)

* **Pros:** Allows agents to emit dynamic cards into a bounded binary slab while blocking `AgentSurface` writes to `RenderBand::Overlay`.
* **Cons:** Expands frozen `features/freeze.md` before any concrete `srx` agent surface exists and adds catalog negotiation debt before Phase 0 fixes.
* **Reason for Rejection:** Deferred: translate agent surfaces inside `srx` onto existing `pn` widgets until a measured gap appears.

### Alternative B: LLM First-Pass Compile Metrics Inside `pn`

* **Pros:** Tracks whether coding agents generate valid `.sn` UI code on the first attempt.
* **Cons:** Conflates `.sn` compiler ergonomics and `srx` prompting with renderer duties, lacks a pinned corpus, and encourages LLM-tokenization-driven syntax additions in `pn`.
* **Reason for Rejection:** Judge `pn` strictly by deterministic diff fidelity, non-tautological gates, `0 Hz` idle dormancy (`Target`), and memory/bundle caps.

### Alternative C: Expanding Dossier Batch 1 Beyond Two Entries

* **Pros:** Covers `zylix`, `warp-warpui`, `egui-snarl`, `ratatui`, and workflow apps in full six-framework dossiers.
* **Cons:** Workflow apps are outside `pn` toolkit scope, `tauri-wry` duplicates `PN-AF-001`, `ratatui` changes `Interop: 0`, and six-framework upkeep competes with Phase 0 fixes.
* **Reason for Rejection:** Limit Batch 1 to `gpui-kit` and `libghostty` and keep `dossiers/README.md` at `Interop: 0`.

### Alternative D: A2UI / `json-render` JSONL and RFC 6902 Patch Parsing Inside `pn-core`

* **Pros:** Reuses open agent-to-UI wire protocols directly.
* **Cons:** RFC 6902 `copy`/`move` enables memory-amplification DoS, partial patches break catalog invariants, and text parsing adds allocation churn on `512 MiB` SBCs (`<= 32 MiB` `Target`).
* **Reason for Rejection:** `srx` parses and validates external wire protocols; runtime `pn-*` renderer crates stay parser-free.

### Alternative E: Embedding QuickJS (`Hashbrown`) or Expression Engines / Timers (`DivKit`)

* **Pros:** Enables client-side expressions and computed UI state without host round-trips.
* **Cons:** Violates zero-JS core (`PN-AF-009`), `#![forbid(unsafe_code)]`, determinism (`P-05`), and `0 Hz` idle (`PN-AF-007`).
* **Reason for Rejection:** Incompatible with Rank 1 and Rank 3 Prangri invariants.

### Alternative F: Hosting `MCP Apps` Iframes or `W3C WebMCP` JS Shims Inside `pn-web`

* **Pros:** Interoperates directly with browser-hosted MCP UIs and draft `document.modelContext.registerTool`.
* **Cons:** Conflicts with `X-Frame-Options: DENY`, `<= 2.0 MiB` gzip Web (`Target`, `PN-AF-002`), `pn-sbc`, and zero-JS core (`PN-AF-009`).
* **Reason for Rejection:** Keep `MCP Apps` and `WebMCP` out-of-process in `srx`.

### Alternative G: Bumping `SRX_ABI_VERSION = 2u` or Widening `srx_res_*` Unions

* **Pros:** Carries structured error payloads inline inside every `Result` return.
* **Cons:** Breaks `.srx/abi-golden.yaml` sizes and offsets across all ten Wave 3 packages before `v1.0.0`.
* **Reason for Rejection:** Keep `SRX_ABI_VERSION = 1u` additive-only with existing struct layouts frozen.

### Alternative H: Scoped A11y Delivery and `AgentSnapshot` Now (`ADR-0009`)

* **Pros:** Specifies `A11yNodeSnapshot`, `buffer_rev` CAS, `ExportAudience` allowlists, and `dispatch_a11y_action` ahead of host demand.
* **Cons:** Invents public enums, bitmasks, and action mappings before `srx` defines concrete consumer intents.
* **Reason for Rejection:** Deferred to `Future Improvements`. Ship Phase 0 modal `A11yRole` and `A11yCommit` retention now.

### Alternative I: Blanket Wave 3 Rust Deletion or Deferring All Retirement to `v0.3.0`

* **Pros:** Blanket deletion satisfies `PN-AF-008` immediately; deferring avoids touching `pn-ffi` now.
* **Cons:** Blanket deletion breaks desktop capacities against fixed `64`/`128` Wave 3 slabs; deferring requires maintaining two implementations until `v0.3.0`.
* **Reason for Rejection:** Retire per submodule on `SBC_SLAB` only after `DualVerify` passes `0` mismatches.

### Alternative J: Parallel `srx_diag_record_t` and `_diag` C11 ABI Wrappers

* **Pros:** Returns structured diagnostic structs alongside every Wave 3 call.
* **Cons:** Doubles the `SRX_ABI_VERSION = 1u` export surface with zero consuming host.
* **Reason for Rejection:** Reconstruct bounds and capacity diagnostics caller-side inside `pn-ffi`. Keep only `sn_overlay__overlay_pop_protected` and guarded `sn_overlay__overlay_dismiss`.

### Alternative K: Inline `String` Glyph Text on `DisplayOp` or Replay Variants in `UiIntent`

* **Pros:** Makes each draw op self-contained and reuses `UiIntent` for replay.
* **Cons:** `DisplayOp` must stay `Copy`, and `srx_intent__IntentItem_t` is locked at `8 bytes`.
* **Reason for Rejection:** Join detached glyph/`ShapedRun` text in offline `pn-shell` dumps and keep replay inside `ReplayEvent`.

### Alternative L: Non-JSON Binary Replay Format or External Dev-Only Replay Crate

* **Pros:** Keeps all JSON parsing strictly outside `pn-shell` and shrinks replay payloads.
* **Cons:** Reduces human readability of fixtures when `crates/pn-platform/src/state.rs` already maintains a bounded zero-dependency `JsonParser`.
* **Reason for Rejection:** Reuse `pn-platform::state::JsonParser` in the offline `srx-gui` CLI while keeping runtime renderer crates parser-free.

### Alternative M: Cross-Crate `SanitizedText` and Additional Cargo Dependencies

* **Pros:** Carries a compile-time `SanitizedText` newtype across crates and lets `pn-ffi` import `pn_core::A11yCoalescer` directly.
* **Cons:** Breaks standalone zero-dependency `pn-ffi`, adds new edges to `pn-core`/`pn-seam`/`pn-widgets`, or adds a direct `pn-sbc` edge to `pn-web`.
* **Reason for Rejection:** Call `sanitize_lane_b_text` at the `workbench.rs` boundary, keep `pn-ffi` zero-dependency standalone, and re-export `pn-sbc::font` through `pn-render`.

---

## Non-Functional Requirements

### Security and Privacy

* **Hostile-input confinement (`INV-GUI-02`):** Sanitize every untrusted external string before widget or modal rendering.
* **Protected approvals (`INV-GUI-08`, `VER-SURF-27`):** `Escape`, `pop()`, `dismiss(id)`, and `wave3/pn_core` `overlay_dismiss` cannot dismiss `SafetyModal`. `Alt+A` sets `OverlayState::Minimized` without clearing quarantine. Only `resolve_safety_modal(id, Allow | Deny)` clears backing state.
* **Secret scrubbing (`K-INV-12`):** Linear `scrub_k_inv_12` replaces matched secrets (`Bearer ` case-insensitive, `=`/`:` key-value, JSON `"token":"..."`, `Authorization:`, `sk-`/`ghp_`/`gho_`/`ghs_`/`glpat-`/`xoxb-`/`AIza`, JWT, PEM with redact-to-EOF, URL userinfo) with `[REDACTED:secret]`.
* **Execution boundary and licensing:** Zero Chromium/WebView (`PN-AF-001`), zero runtime scripts/iframes/JS (`PN-AF-009`), `Apache-2.0` core with closed eight-license SPDX allowlist, and `#![forbid(unsafe_code)]` across the ten bootstrap crates.

### Performance, Memory, and Token Economics

All budgets below are **`Target`** until measured on named hardware (`PN-AF-010`).

* **Memory caps (`Target`):** `<= 32 MiB` SBC `VmRSS`, `<= 180 MiB` desktop PSS.
* **Web bundle (`Target`):** `<= 2.0 MiB` gzip `pn-web` with zero `wgpu`/`naga` (`PN-AF-002`) and one `< 2 KiB` raw clean-room `8x16` font ROM atlas.
* **Idle dormancy (`Target`):** `0 Hz` idle (`0` timers when detached).
* **Snapshot streaming (`Target` / `Estimate`):** `srx-gui dump-state` streams via `core::fmt::Write` bounded by `max_bytes = 65_536`, `max_ops = 1_024`, `max_events = 1_024`, and `max_file_bytes = 262_144`. For reference (`Estimate`: `65,536 ops * 200-300 bytes/op`), unbounded JSON materialization would consume `~13-20 MiB` transient memory.

### Rollout, Compatibility, and Rollback

* **Stage 0:** Zero C11 ABI changes; `.srx/abi-golden.yaml` stays unchanged.
* **Stage 3 (`ADR-0008`):** Existing `SRX_ABI_VERSION = 1u` struct sizes and offsets stay frozen.
* **Schema versioning:** `FrameSnapshotBundle` and `ReplayEvent` carry `schema_version: 1` and reject unknown future versions fail-closed.
* **One-restart fallback:** `SRX_CORE_BACKEND=rust|shulni|dual` enables one-restart fallback between Rust and Wave 3 `.sn` implementations before deletion; post-deletion rollback uses the prior release tag.

---

## Risks and Mitigations

| Risk / Failure Mode | Impact | Limit | Mitigation |
| :--- | :--- | :--- | :--- |
| `scrub_k_inv_12` false positives on benign identifiers (`token=...`, `eyJ...`) | Masks diagnostic text | Regex-free byte scan | Document known mask trade-off and verify corpus tests in `telemetry.rs`. |
| Unclosed PEM header (`-----BEGIN ... PRIVATE KEY-----`) | Could stall or skip redaction | Single-pass `O(n)` scan | Redact to end of field without backtracking. |
| `max_bytes` truncation hides active controls | Agent misses interactive button | Streaming budget cap | Emit `truncation_reason` and always prioritize active overlays first. |
| `DualVerify` runtime overhead | Slows CI soak runs | `pn-wave3-soak` cap (`100_000`) | Run `DualVerify` only in CI and `pn-ffi`, never in default desktop builds. |
| `SBC_SLAB` vs. `DESKTOP_ARENA` divergence | Desktop limits exceed `.sn` | Fixed Wave 3 inline arrays | Keep `DESKTOP_ARENA` Rust-authoritative until a slab-backed ABI wave. |

---

## Additional Resources

* EGM session provenance: finalized brainstorm brief (`concepts_brief.md`, 2026-12-25) and five-track survey evidence (`research_evidence.md`, 2026-12-25), archived outside the repository.
* Workspace governance: [AGENTS.md](../AGENTS.md), [principles/README.md](../principles/README.md), [features/freeze.md](../features/freeze.md), [dossiers/README.md](../dossiers/README.md), [dossiers/sources.md](../dossiers/sources.md), [specs/abi.md](../specs/abi.md), [specs/seam.md](../specs/seam.md), [specs/renderer.md](../specs/renderer.md), `.srx/abi-golden.yaml`, and [plan/README.md](../plan/README.md).

---

## Future Improvements

* **Deferred Scoped A11y Delivery and `AgentSnapshot`:** Re-evaluate when `srx` specifies concrete agent consumer intents. Assign the next free ADR number when promoted (`ADR-0009` is now morph policy). Covers `A11yNodeSnapshot`, `SurfaceId`/`surface_epoch`, `buffer_rev` CAS, `ExportAudience` allowlist, `dispatch_a11y_action`, and `EditableA11yThrottle` consolidation.
* **Conditional Binary TLV Card IR and `OpOrigin`:** Re-evaluate only if `srx`-side translation onto existing `pn` widgets hits a measured gap. Assign the next free ADR number when promoted (`ADR-0010` is component architecture and `ADR-0012` is testing adoption).
* **Physical `G14b_HardwareMeasured` Runner (`PN-F-031`):** Attach timed `512 MiB` Pi Zero 2 W runs to promote `G14b` out of `roadmap_gates`.
* **Downstream `srx-telemetry` Ring Attachment:** Attach host telemetry aggregation downstream of `RingTelemetrySink`.
* **Upstream `.sn` `--output-json` Diagnostics:** Track compiler diagnostics and LLM first-pass compile harnesses in `SharbhDev/shulni` and `SharbhDev/sharbh`.

---

## Detailed Implementation Plan

### Target Files to Create or Modify

Paths are relative to the `SharbhDev/prangri` repository root in execution order (`Stage 0` through `Stage 3`). Each item lists public contract changes and rationales without implementation code.

#### Stage 0 — Phase 0 Standalone PR (Zero C11 ABI Change)

1. `crates/pn-seam/src/posture.rs` (`Modify`)
   * **Scope:** Seam sanitization module.
   * **Changes:** Keep `sanitize_lane_b_text` inside `pn-seam` (zero new crate edges) and enforce it at the `crates/pn-shell/src/workbench.rs` boundary.
2. `crates/pn-seam/src/intent.rs` (`Modify`)
   * **Scope:** Bounded intent queue.
   * **Changes:** Update `IntentQueue::drain_with` to return `DrainError { failed_index, intent, cause, remaining }` without silently discarding the failed intent. Add recursive re-entrancy unit tests.
3. `crates/pn-core/src/overlay.rs` (`Modify`)
   * **Scope:** Overlay stack.
   * **Changes:** Add `OverlayState::Active | Minimized`, `resolve_safety_modal(id, Allow | Deny)`, and capsule metadata (`summary`, `risk_tier`, `cvd_safe`) on `OverlayEntry`. Guard `pop()` (`line 127`) and `dismiss(id)` against `OverlayLayer::SafetyModal`. Add priority-inversion tests.
4. `crates/pn-core/src/telemetry.rs` (`Modify`)
   * **Scope:** Telemetry ring and secret scrubber.
   * **Changes:** Keep the linear zero-allocation loop. Change marker to `[REDACTED:secret]` and update `scrub_tests` (`lines 265-278`). Add `:` key-value, JSON `"token":"..."`, `Authorization:`, `gho_`, `ghs_`, `glpat-`, `xoxb-`, `AIza`, JWT (`eyJ`), PEM (redact-to-EOF if unclosed), and URL userinfo patterns. Add `SecurityCounters` (`safety_modal_esc_blocks`, `overlay_errors`, `sanitized_payload_count`, `stale_handle_rejects`).
5. `crates/pn-platform/src/state.rs` (`Modify`) and `crates/pn-shell/src/gates.rs` (`Modify`)
   * **Scope:** JSON escaping reuse.
   * **Changes:** Add C0 `< 0x20` escaping to `state.rs::escape_json_str` (`lines 377-390`). Expose `write_json_escaped(&mut impl core::fmt::Write, &str) -> core::fmt::Result` in `gates.rs` (reusing `push_json_escaped`, lines `62-80`) for `snapshot.rs` (Stage 3). Do not create `pn-core/src/json.rs` or edit `pixeldiff.rs`.
6. `crates/pn-platform/src/keymap.rs` (`Modify`)
   * **Scope:** Keybinding resolver.
   * **Changes:** Add `KeyChord::alt()` (`lines 28-46`), add `KeyAction::MinimizeSafetyModal`, and bind `Alt+A` under `KeyContext::SafetyModal` to match `APPROVAL_ESC_MICRO_HINT`.
7. `crates/pn-widgets/src/safety.rs` (`Modify`)
   * **Scope:** Safety Capsule widget.
   * **Changes:** Render `self.summary` with `self.title` and `APPROVAL_ESC_MICRO_HINT`. (`allows_elevation_shadow()` is already checked at `line 119`.) Keep `&str` inputs sanitized at `workbench.rs`.
8. `crates/pn-widgets/src/thread.rs` (`Modify`)
   * **Scope:** Thread timeline widget.
   * **Changes:** Replace `theme != SbcThemeId::ShunyaDark` (`line 237`) with `theme.allows_elevation_shadow()`. Keep `&str` inputs sanitized at `workbench.rs`.
9. `crates/pn-render/src/lib.rs` (`Modify`), `crates/pn-sbc/src/font.rs` (`Modify`), `crates/pn-web/src/wgsl.rs` (`Modify`)
   * **Scope:** Clean-room font ROM re-export and static WebGPU shader contract.
   * **Changes:** Re-export the clean-room `8x16` font ROM (`PN-F-021`, `crates/pn-sbc/src/font.rs`, `< 2 KiB` raw, `Target`) from `pn-render` so `pn-web` consumes it with zero `pn-sbc` edge. Pack it into an `r8unorm` atlas (`@group(0) @binding(0)` texture, `@group(0) @binding(1)` sampler) and sample it in `GLYPH_GRID_WGSL` (`line 71`). Note that `contains_font_binaries: false` (`crates/pn-shell/src/gates.rs:427`) checks bundled external font files, not the built-in ROM. Extend `validate_wgsl_static_contract` to check structural `@group`/`@binding`, `textureSample(`, and return derivation.
10. `crates/pn-shell/src/workbench.rs` (`Modify`)
    * **Scope:** Workbench state machine and frame driver.
    * **Changes:**
      * Call `sanitize_lane_b_text` before constructing `ThreadTimelineWidget`, `SafetyCapsuleCard`, and overlay modals.
      * Route `KeyAction::DismissOverlay` (`lines 736-742`) through `pop_protected()`.
      * Route `Alt+A` through `OverlayState::Minimized` (keeping quarantine active; add Command Palette re-open entry).
      * Route `Allow`/`Deny` through `resolve_safety_modal`, clearing `lane_b_quarantine`, `optical_frontier`, `airgap_view.pending_receipt`, and `proximity_view.pairing_sheet`.
      * Add `left_rail_open: bool` for `ToggleRail` and record `OverlayError` on `OpenCommandPalette`.
      * Route `SafetyModal` rendering (`lines 1027-1059`) through `SafetyCapsuleCard::paint` and call `self.compositor.set_glyph_buffer(glyph_buf)` after overlay rendering.
      * Wire `RingTelemetrySink::record`, `PrangriWorkbench::intents`, and `list.finalize()?` before `ops_submitted`.
      * Change modal A11y roles (`lines 562-568,608-614`) to `ModalDialog` or `SafetyBanner` and retain `A11yCommit` returns.
11. `crates/pn-shell/src/gates.rs`, `.srx/gates.yaml`, `crates/pn-xtask/src/gates.rs` (`Modify`)
    * **Scope:** Automated verification gates and gate manifest.
    * **Changes:** Rewrite `gate_g11_intent_reentrancy` (`lines 456-472`) using `RefCell` for recursive `drain_with` entry. Keep `G14-sbc-workloads` as `G14a_BudgetFormula` (`Target`, `harness_ready`) in `live_gates` (`EXPECTED_LIVE_GATES = 20`), and add `G14b_HardwareMeasured` to `roadmap_gates` (`planned`). Add regression tests for `SafetyModal` `Escape`-block, priority inversion, `Alt+A` minimize quarantine retention, and post-resolution paste.
12. `crates/pn-shell/src/bin/srx-gui.rs` (`Modify`) and `crates/pn-site/src/prangri/proofs.rs` (`Modify`)
    * **Scope:** CLI preview fixture and static site proof text.
    * **Changes:** Replace `pg-*` crate prefixes with `pn-*` at `srx-gui.rs:405` and `proofs.rs:509`.
13. `principles/README.md`, `principles/cleanroom.md`, `principles/shulni.md`, `features/freeze.md`, `features/ledger.yaml` (`Modify`)
    * **Scope:** Normative license and feature ledgers.
    * **Changes:** Update stale `MIT` core-license lines to `Apache-2.0`. Set `PN-F-032` to `done` to match `plan/README.md` and note defect-affected `PN-F-*` rows.
14. `dossiers/sources.md` (`Modify`) and `dossiers/gpui/README.md` (`Modify`)
    * **Scope:** Research sources ledger and `gpui` dossier.
    * **Changes:** Update `gpui` (verify canonical `zed-industries/zed` versus standalone mirror first), `freya` (`freya-rs/freya`), and `vizia` (Skia / `skia-safe`). Do not append the 15 out-of-scope workflow/orchestrator tools.
15. `.agents/skills/dossier-audit/SKILL.md`, `AGENTS.md`, `GEMINI.md`, `.claude/`, `.codex/`, `.cursor/`, `.gemini/`, `.opencode/` (`Modify` via `cargo xtask agents render`; requires `srx-flow`)
    * **Scope:** Agent skill template and rendered runtime projections.
    * **Changes:** Update `dossier-audit` from `5` to `6` frameworks (adding `Go-to-Market (GTM) Strategy`) and re-render projections. (`crates/pn-xtask/src/docs.rs:344-366` already checks all 6 headings.)

#### Stage 1 — Dossier Batch 1 PR

16. `dossiers/gpui-kit/README.md` (`Create`)
    * **Scope:** External toolkit dossier (`Foundation`).
    * **Changes:** Write six-framework ASD-STE100 dossier for `https://github.com/longbridge/gpui-kit` (`Apache-2.0`), recording transitive SPDX audit (`Disqualified` if copyleft or `OFL-1.1` appears).
17. `dossiers/libghostty/README.md` (`Create`)
    * **Scope:** External toolkit dossier (`Foundation`).
    * **Changes:** Write six-framework ASD-STE100 dossier for `https://github.com/ghostty-org/ghostty` (`MIT`), excluding proprietary icons and noting `pn-ffi` isolation.
18. `dossiers/README.md` (`Modify`) and `README.md` (`Modify` via `cargo xtask docs sync`)
    * **Scope:** Dossier index and inventory sync.
    * **Changes:** Update totals (`16` to `18`, `Foundation: 3` to `5`, `Interop: 0` unchanged) and add `gpui-kit` and `libghostty` rows.

#### Stage 2 — Wave 3 Gate Wiring and Proposed ADR

19. `crates/pn-ffi/src/rollback.rs`, `specs/seam.md`, `design/roadmap.md` (`Modify`)
    * **Scope:** Wave 3 backend selector rename.
    * **Changes:** Rename `ENV_GUI_BACKEND` in `rollback.rs:13` to `SRX_CORE_BACKEND=rust|shulni|dual` and align `specs/seam.md:32` and `design/roadmap.md:58`.
20. `adr/0008-abi-parity-and-snapshot-replay.md` (`Create`), `adr/README.md` (`Modify`), `features/freeze.md` (`Modify`), `features/ledger.yaml` (`Modify`)
    * **Scope:** Governance ADR and feature ledger.
    * **Changes:** Define `ADR-0008` and register `PN-F-033` (lean offline snapshot/replay).
21. `specs/abi.md`, `specs/renderer.md` (`Modify`)
    * **Scope:** Normative crate specifications.
    * **Changes:** Record `SBC_SLAB` parity scope, UTF-8 byte offsets on `GlyphSlab`, `overlay_pop_protected`, guarded `overlay_dismiss`, and `SRX_CORE_BACKEND`.
22. `plan/epics/e-pn08-hardening.md` (`Create`), `plan/tasks/t-pn08-phase0.md` (`Create`), `plan/tasks/t-pn08-batch1.md` (`Create`), `plan/tasks/t-pn08-adr0008.md` (`Create`), `plan/README.md` (`Modify` via `cargo xtask plan sync`), `CHANGELOG.d/2026-12-25-agentic-ui-hardening.md` (`Create`)
    * **Scope:** Backlog DAG and changelog fragment.
    * **Changes:** Add acyclic TOML tasks and changelog fragment; re-sync `plan/README.md`.

#### Stage 3 — `ADR-0008` Implementation and `SBC_SLAB` Parity

23. `wave3/pn_core/src/overlay.sn`, `wave3/pn_core/abi/pn_core.h`, `wave3/pn_core/pn_core_harness.c`, `wave3/pn_core/sn.lock`, `.srx/abi-golden.yaml`, `crates/pn-ffi/src/wave3.rs` (`Modify`)
    * **Scope:** Wave 3 overlay safety parity (`SRX_ABI_VERSION = 1u`).
    * **Changes:** Add `sn_overlay__overlay_pop_protected` and guard `sn_overlay__overlay_dismiss` against `SafetyModal`. Keep `srx_overlay__OverlayStack32_t = 592u`. Reconstruct bounds and capacity diagnostics caller-side inside `pn-ffi`. Re-lock `.srx/abi-golden.yaml` via `cargo xtask abi sync`.
24. `crates/pn-render/src/compositor.rs` (`Modify`), `crates/pn-core/src/display_list.rs` (`Modify`), `crates/pn-shell/src/workbench.rs` (`Modify`), `crates/pn-widgets/src/safety.rs` (`Modify`), `crates/pn-widgets/src/thread.rs` (`Modify`)
    * **Scope:** UTF-8 byte offsets and read-only snapshot getters.
    * **Changes:** Expose read-only getters on `SoftwareCompositor` (`glyph_text`, `shaped_runs`, `atlases`). Convert `.chars().count()` to validated `.len()` byte offsets (`is_char_boundary`) across `compositor.rs:321-326`, `workbench.rs`, `safety.rs`, and `thread.rs`.
25. `crates/pn-shell/src/snapshot.rs` (`Create`), `crates/pn-shell/src/replay.rs` (`Create`), `crates/pn-shell/src/lib.rs` (`Modify`), `crates/pn-shell/src/bin/srx-gui.rs` (`Modify`)
    * **Scope:** Offline inspection and replay CLI (zero `pn-ffi` dependency).
    * **Changes:** Implement lean bounded `dump-state` (emitting `schema_version: 1`, `overlay_stack`, `modal_state`, `pane_rects`, `telemetry_ring`, `display_op_count`, bounded scrubbed `display_ops` summary, and `truncation_reason`; reusing `write_json_escaped` and `scrub_k_inv_12`) and `replay --events` (reusing `pn-platform::state::JsonParser`, `read_regular_file_capped_nofollow`, and `write_atomic_nofollow` at `srx-gui.rs:64-219`). Enforce default caps: `max_bytes = 65_536`, `max_ops = 1_024`, `max_events = 1_024`, and `max_file_bytes = 262_144`. Exit codes: `0` pass, `1` I/O or runtime error, `2` schema error, `3` invariant violation, `4` parity mismatch.
26. Post-soak Rust oracle submodule deletion PRs are **deferred to a separate gated plan** listing exact file paths once `SBC_SLAB` `DualVerify` passes `0` mismatches.

### Verification Plan

* **Build, Format, and Lint:**
  * `cargo fmt --all -- --check`
  * `cargo clippy --workspace --all-targets -- -D warnings`
  * `cargo test --workspace`
  * `cargo test --manifest-path crates/pn-ffi/Cargo.toml`
* **Wave 3 C11 UBSan Harnesses (`specs/abi.md` flags):**
  * `cc -std=c11 -pedantic-errors -Wall -Wextra -Werror -ffp-contract=off -fsanitize=undefined wave3/pn_core/pn_core_harness.c -o target/pn_core_harness && ./target/pn_core_harness`
  * `cc -std=c11 -pedantic-errors -Wall -Wextra -Werror -ffp-contract=off -fsanitize=undefined wave3/pn_seam/pn_seam_harness.c -o target/pn_seam_harness && ./target/pn_seam_harness`
* **Targeted Regression Tests:**
  * `SafetyModal` `Escape`-block, priority inversion, `Alt+A` minimize quarantine retention, Command Palette re-open, `SafetyCapsuleCard` `summary`, `ThreadTimelineWidget` shadow gating, and post-resolution paste.
  * `scrub_k_inv_12` linear corpus (all patterns in Stage 0 #4, `xoxb-`, case-insensitive `Bearer `, unclosed PEM redact-to-EOF).
  * Re-entrancy and budget gates: recursive `gate_g11_intent_reentrancy`, `G14a_BudgetFormula` (`harness_ready`), `G14b_HardwareMeasured` (`planned`), and `GLYPH_GRID_WGSL` `r8unorm` atlas sampling checks.
  * Offline CLI (`ADR-0008`): bounded `dump-state` truncation (`truncation_reason`), byte-identical JSON and FNV-1a hashes across repeated runs, and `replay --events` exit codes `0`/`1`/`2`/`3`/`4`.
* **Governance, ABI, Dossier, and Site Checks:**
  * `cargo xtask agents check`
  * `cargo xtask docs check`
  * `cargo xtask plan check`
  * `cargo xtask gates check`
  * `cargo xtask changelog check`
  * `cargo xtask abi check`
  * `cargo xtask sbom --check`
  * `cargo xtask site check`
  * `pn-site check --repo .`
  * `cargo run --bin srx-sbc -- workloads --json`
  * `cargo run --bin srx-gui -- gates --json`
* **Git Worktree and Signing:**
  * Create each PR in a dedicated worktree under `~/Knowledge/worktrees/prangri-<slug>` with SSH-signed commits (repo-local identity per `AGENTS.md`), without `--no-gpg-sign` or `--no-verify`.
