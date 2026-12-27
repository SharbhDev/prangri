# Prangri (`pn`) Three-Layer Component and Widget Architecture

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Proposed
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-26
* **References:** [Core Principles](../principles/README.md) | [Architecture](./architecture.md) | [Roadmap](./roadmap.md) | [Renderer](./renderer.md) | [Agentic UI Hardening](./agentic-ui-hardening.md) | [Feature Freeze](../features/freeze.md) | [Six-Surface Matrix](../features/matrix.md) | [ADR Index](../adr/README.md) | [Brand Tokens](../brand/tokens.toml)

---

## Overview

This document specifies a zero-dependency, `#![forbid(unsafe_code)]`, `Apache-2.0` three-layer widget architecture for **Prangri (`pn`)**. Prangri is the Left Wing GUI toolkit of the Sharbh Trinity (`Sharbh` ADE, `Shulni` language, `Prangri` GUI toolkit). The three acyclic submodules (`primitives`, `controls`, `composites`) live inside `crates/pn-widgets/src/`.

Currently, `crates/pn-widgets` exports **9** widgets across **8** source modules (`safety.rs` contains both `SafetyCapsuleCard` and `TileWallboardWidget`). Five `wave3/pn_widgets` Shulni (`.sn`) modules mirror **6** of those widgets (`VirtualViewport128`, `UnifiedDiff64`, `Palette32`, `SafetyCapsuleState`, `TileWallboard`, `CodeEditor128`) at `SRX_ABI_VERSION = 1u`. The crate lacks shared text-buffer composition, headless interaction primitives, atomic controls, and cross-surface degradation contracts.

This design serves three aligned workloads across six surfaces (`Desktop`, `Web-Canvas`, `Web-ARIA`, `Mobile / Tablet`, `TV 10-foot`, `512 MiB SBC`):

* **Sharbh ADE workbenches:** Code editing, diffs, palettes, plans, timelines, and safety approvals.
* **Low-memory SBC HMIs:** `512 MiB` ARM boards running `RGB565` or `C8` indexed palettes.
* **Core general UI controls:** Reusable text inputs, action lists, and split tab strips.

Fixed Prangri constraints apply to every layer:

* **License and dependencies:** Keep core code `Apache-2.0`, runtime crates zero-dependency, and `#![forbid(unsafe_code)]` active.
* **Resource budgets (`Target`):** `<= 32 MiB` SBC `VmRSS`, `<= 180 MiB` desktop idle PSS, and `<= 2.0 MiB` gzip `pn-web`.
* **Pacing (`Target`):** `120 Hz` desktop interaction, `<= 2 Hz` TV wallboard, and `0 Hz` tickless idle dormancy (`PN-AF-007`).
* **Visual authority:** Emit every control and widget through the closed 10-primitive `SrxDisplayList`.
* **ABI stability:** Preserve `wave3/pn_widgets` `SRX_ABI_VERSION = 1u` parity and the 8-byte C11 `srx_intent__IntentItem_t` ABI.
* **Security and contrast:** Enforce `INV-GUI-02` sanitization, sealed Band 2 `SafetyModal` (`INV-GUI-08`, `VER-SURF-27`), `K-INV-12` redaction, and `G13` contrast checks.

The document defines the full catalog upfront for coherence. Delivery runs across Milestones **`M0`–`M4`**. `M1` builds 5 cohesive primitive modules. `M2` delivers 3 core controls (`TextField`, `ActionList`/`ButtonBar`, `SplitTabStrip`). `M3A` migrates existing widgets. `M3B` adds demand-driven controls only after per-widget addenda.

### Terminology and Inline Glossary

Delivery phases use **`M0`–`M4`** to avoid collision with Shulni `Wave 2`/`Wave 3` and renderer gates `W1`–`W5`. Control groups use **`Core`** (`M2` and existing widgets) and **`Demand-Driven`** (`M3B` backlog).

| Term | Definition |
| :--- | :--- |
| `ADE` | Agentic Development Environment (`Sharbh` center application). |
| `srx` | Sharbh host namespace prefix (`srx-*` binaries and adapters per [ADR-0005](../adr/0005-namespace-and-governance.md)). |
| `StranglerSeam` | Thin `pn-seam` host boundary translating `srx` state into Prangri views and actions. |
| `Lane B` | Untrusted text and agent output path requiring `INV-GUI-02` sanitization. |
| `C8` / `C8Palette` | 256-slot indexed color palette used by `pn-sbc` low-memory surfaces. |
| `NormalizedTileGrid` | `pn-core` 2D focus grid enforcing Tarjan SCC = `1` reachability for TV D-pads. |
| `ShunyaDark` | Zero-shadow dark theme preset used on low-memory and forced-contrast surfaces. |
| `ADR-0008` | Accepted record ([ADR-0008](../adr/0008-abi-parity-and-snapshot-replay.md)) for `SBC_SLAB` Wave 3 parity, guarded overlay dismiss, and offline snapshot replay (`PN-F-033`). |
| `G13` | `pn-sbc` algebraic contrast gate checking `44` quantized states (`22` themes x `2` `cvd_safe`). |
| `G14b` | Physical hardware measurement gate for SBC `VmRSS` and timing budgets. |
| `W5` | Web bundle and `WebGpu`-to-`Canvas2dBackend` failover benchmark gate (`W5-webgpu-failover`). |
| `pn-site` | Excluded pure-Rust static site validator invoked through `cargo xtask site check`. |
| `Wave 3` / Rust oracle | Shulni `.sn` modules in `wave3/pn_widgets` dual-run against Rust code before Rust deletion (`PN-AF-008`). |

---

## The Problem

A source audit of `crates/pn-*`, `wave3/pn_widgets`, `features/freeze.md`, `specs/abi.md`, and [agentic-ui-hardening.md](./agentic-ui-hardening.md) shows six structural defects.

### 1. Broken Multi-Widget Text Composition

Existing widgets (`editor.rs`, `diff.rs`, `palette.rs`, `plan.rs`, `safety.rs`, `thread.rs`) reset `glyph_cursor = 0u32`. They count `.chars().count()` instead of UTF-8 byte lengths. They emit `DisplayOp::GlyphSlab` without writing into a shared buffer (`AmbientUsageBadge::paint_with_offset` is a manual workaround). `SoftwareCompositor::draw_glyph_slab` (`crates/pn-render/src/compositor.rs:362-382`) already slices UTF-8 bytes after `ADR-0008`, but widgets still lack a shared `PaintContext` buffer. Composing multiple widgets in one frame corrupts offsets or blanks rows.

### 2. Missing Input, Focus Restoration, and Clearable Layout

* `pn_sbc::KeyEvent` (`crates/pn-sbc/src/input.rs:14-31`) has 15 keyboard variants (no `F6`, pointer, wheel, or cancel events). No `HitMap` exists in the ten runtime crates.
* `pn-seam::UiIntent` (`crates/pn-seam/src/intent.rs:47-66`) maps to the ABI-locked 8-byte C11 `srx_intent__IntentItem_t` (`wave3/pn_seam/abi/pn_seam.h:90-95`). Fine-grained widget interactions cannot fit inside that C11 ABI struct.
* `LayoutTree` (`crates/pn-layout/src/tree.rs:124-354`) has no `clear()` method. `compute(&self, ...)` allocates scratch `Vec`s on every frame.
* `OverlayDispatcher` (`crates/pn-core/src/overlay.rs`) records `traps_focus` without saving the trigger node for focus restoration. No unified `Escape` precedence chain coordinates IME preedit, popovers, filters, overlays, and `SafetyModal`.
* Only `CodeEditorWidget` tracks `ime_preedit_active: bool` (without preedit text or clause ranges). `CommandPaletteWidget` has no IME state and runs raw ASCII-byte `fuzzy_score`.

### 3. Fragmented Sanitizers, Coarse A11y Roles, and Missing Tokens

* `pn-widgets` depends only on `pn-core`, `pn-layout`, and `pn-sbc`. `pn-seam` depends only on `pn-sbc` (not `pn-core`), matching Locked Decision #3 of [agentic-ui-hardening.md](./agentic-ui-hardening.md).
* `pn-core/src/a11y.rs:29-41` (`is_unsafe_a11y_char`) and `pn-core/src/overlay.rs:58-70` (`is_unsafe_title_char`) already block `U+E0000..=U+E007F`. However, `plan.rs`, `thread.rs`, and `usage.rs` duplicate incomplete helpers. `pn-platform/src/clipboard.rs:106` and `pn-seam/src/posture.rs:197` also omit `U+E0000..=U+E007F`.
* `A11yRole` (`crates/pn-core/src/a11y.rs:7-24`) defines only `8` variants and `3` trait methods. It cannot represent inputs, tabs, splitters, menus, or modal dialogs.
* `ThemeSwatches` (`crates/pn-sbc/src/theme.rs:138-145`) exposes only `6` colors. `C8Palette` populates only slots `0..=36`. It lacks `focus_ring`, status hues, disabled, and selection slots.

### 4. Divergent Render Pipelines and CSP Limits

* `pn_sbc::SbcScene` (`crates/pn-sbc/src/scene.rs`) renders `[Option<DirtyGrid>; 4]` directly. It does not consume `SrxDisplayList`.
* `pn-web` `WebGpu` (`crates/pn-web/src/wgsl.rs`, `host.rs`) packs only `DisplayOp::GlyphSlab` and drops the other 9 `DisplayOp` variants.
* `Canvas2dBackend` (`crates/pn-web/src/canvas2d.rs`) lacks a `set_glyph_buffer(&mut self, glyph_text: &str)` method.
* `DOCUMENT_CSP` (`crates/pn-web/src/security.rs:27`) enforces `style-src 'self'`, which blocks inline `style="..."` geometry attributes for IME and ARIA overlays.
* `DEFAULT_TILE_CACHE_BYTES` (`4 MiB`) on top of a `7.91 MiB` (`8.29 MB`) 1080p `RGB565` double buffer threatens the `<= 32 MiB` SBC `VmRSS` cap (`Target`).

### 5. Band 2 Security and `0 Hz` Dormancy Gaps

* `CodeEditorWidget` emits its caret (`crates/pn-widgets/src/editor.rs:283-290`) and `DisplayOp::ImeUnderline` (`editor.rs:293-301`; also `crates/pn-shell/src/workbench.rs:1058`) into `RenderBand::Overlay`. `TileWallboardWidget` emits its `STALE` badge (`crates/pn-widgets/src/safety.rs:365`) into `RenderBand::Overlay`.
* Without sealing Band 2 behind `OverlayDispatcher`, popovers or edits can starve or occlude `SafetyModal` (`INV-GUI-08`, `VER-SURF-27`).
* Pointer drags risk TOCTOU clickjacking if `SafetyModal` mounts before pointer-up.
* `FramePacer::idle_timers()` (`crates/pn-render/src/pacer.rs:84-86`) returns hardcoded `0`. Dirty-flag loops spin silently at `120 Hz` (`Target`) with no `DirtyReason` record.

### 6. Governance Freeze and Wave 3 `.sn` Parity

* `features/freeze.md` locks `PN-F-001`–`PN-F-033`. `plan/epics/e-pn07-standalone-ga.md` occupies `e-pn07`. `e-pn08-hardening.md`, `PN-F-033`, and [ADR-0008](../adr/0008-abi-parity-and-snapshot-replay.md) are landed on `main`, and [ADR-0009](../adr/0009-morph.md) is accepted. External-agent IPC remains deferred.
* `SN-PREREQ-1..3` are already closed (`specs/abi.md:51`). The active Wave 3 gate is `SBC_SLAB` soak retirement.
* `wave3/pn_widgets/abi/pn_widgets.h` locks **5** `.sn` modules covering **6** widgets at `SRX_ABI_VERSION = 1u`. Duplicating widgets in both Rust and `.sn` violates `PN-AF-008`.

---

## Goals

All performance, memory, and bundle metrics below are **`Target`** budgets until measured on physical hardware.

### M0 — Governance and Docs Amendment

* Build directly on `main`, where `ADR-0008`, `e-pn08-hardening`, `PN-F-033`, and `ADR-0009` (`0009-morph.md`) are already accepted.
* Record `adr/0010-component-architecture.md`, `PN-F-034`–`PN-F-036`, and `plan/epics/e-pn09-component-architecture.md` with no ID collisions.
* Document the amendment to [renderer.md](./renderer.md) §3 replacing DOM chrome with a single-authority ARIA shadow mirror.
* Sync `README.md` via `cargo xtask docs sync` and add `CHANGELOG.d/` fragments for every milestone.

### M1 — Five Cohesive Primitive Modules (`primitives/`)

* Organize `crates/pn-widgets/src/` into acyclic `primitives/`, `controls/`, and `composites/` modules. Preserve 100% of existing root `pub use` exports.
* Ship `--no-default-features` as the `0 B` vector-tile SBC baseline (`Target`). Make `desktop-vector-tiles` an additive opt-in enabled by `default`.
* Implement 5 cohesive `primitives/` modules (`context.rs`, `input.rs`, `focus.rs`, `text_edit.rs`, `viewport.rs`) using integer `u32`/`u64` handle IDs with zero raw pointers or cycles.
* Share `pn-core::sanitize` inside `pn-core` (`0` new Cargo edges). Strip `U+E0000..=U+E007F` in `pn-platform/src/clipboard.rs` and `pn-seam/src/posture.rs`.
* Seal Band 2 (`RenderBand::Overlay`) behind `OverlayPaintToken`, `BAND2_RESERVED_OPS = 512`, and `BAND2_RESERVED_CLIPS = 4`. Enforce `SafetyModal`-first `EscPrecedence`, `Alt+A` unblock, and lazy `300 ms` cooldown on `PointerDown`, `PointerUp`, and `Key` confirm.
* Allocate `C8Palette` slots `37..=44` (normal) and `45..=52` (CVD). Verify all `44` quantized theme states in `G13`.
* Add `DisplayListCellBackend` in `pn-render` projecting `SrxDisplayList` onto `pn_sbc::DirtyGrid` (`0 B` vector tiles, `Target`).
* Add `LayoutTree::clear()` and `LayoutTree::compute_into(&mut self, viewport, out)` preserving `&self` `compute()`.

### M2 — Core Controls (`TextField`, `ActionList`/`ButtonBar`, `SplitTabStrip`) and `pn-web` Mirror

* Deliver `TextField` (IME preedit, validation hook, forced-colors border; no ISO-8601 masking), `ActionList`/`ButtonBar`, and `SplitTabStrip`.
* Define the `wasm32`-clean `pn-shell` host boundary binding `pn-widgets` and `pn-web`.
* Project internal `AriaMirrorSnapshot` nodes (`16` `A11yRole` variants, zero deferred agent IPC) to `pn-web` `sr-only` ARIA nodes under `VER-SURF-67` (`style-src 'self'`).
* Add `Canvas2dBackend::set_glyph_buffer(&mut self, glyph_text: &str)` and non-latching per-frame Canvas2D routing in `WebSurfaceHost`. Keep `pn-web` `<= 2.0 MiB` gzip (`Target`).

### M3A — Existing Widget Migration and Workbench Integration

* Migrate all **9** existing widgets (across **8** modules) onto `PaintContext` and optional `AriaMirrorBuilder` (`None` when detached). Keep legacy `.paint()` shims delegating to `paint_with_context`.
* Move `CodeEditorWidget` caret and `ImeUnderline` into `RenderBand::GlyphGrid`. Move `TileWallboardWidget` `STALE` into `RenderBand::Chrome`. Keep `0` `wave3_dual_run_parity` mismatches.
* Integrate `PaintContext`, `HitMap`, `PointerCapture`, `FocusScope`, `EscPrecedence`, and `DirtyReason` inside `crates/pn-shell/src/workbench.rs`.

### M3B — Demand-Driven Catalog Backlog

* Defer remaining documented controls and composites until a concrete Sharbh ADE or SBC HMI screen adds a per-widget addendum and test spec.

### M4 — Three-Tier Verification and Showcase Gate

* Verify `100%` of registered widgets in Tier 1 (`G13` 44-state contrast) and Tier 2 (headless replay, A11y, Band 2 seal, two-tick `0 Hz` dormancy).
* Register `VER-SURF-68-component-catalog-showcase` (`EXPECTED_LIVE_GATES = 21`) with a Rust `const` golden hash table inside `crates/pn-shell/src/showcase.rs`.

---

## Non-Goals

* **No dual interactive HTML DOM controls on `pn-web`:** `SrxDisplayList` remains the single visual and event authority.
* **No deferred external-agent IPC in `M1`–`M2`:** Omit `surface_id`, `epoch`, `WidgetEvent::A11yAction`, `STALE_A11Y_EPOCH`, and `ActionOrigin`.
* **No `pn-seam -> pn-core` Cargo edge:** Preserve `pn-seam`'s `pn-sbc`-only dependency graph.
* **No `#[repr(C)]` POD mandate on heap-owning Rust structs:** Reserve `#[repr(C)]` for `wave3/pn_widgets/abi/pn_widgets.h`.
* **No ISO-8601 date/time masking in `M2` `TextField`:** Provide a generic validator hook only.
* **No runtime Markdown parser or arbitrary OKLCH picker:** `srx` parses Markdown upstream; `ThemeCvdPicker` selects among `22` `G13`-audited presets.
* **No `features/widgets.yaml` or `.srx/showcase-goldens.yaml` parser:** Zero-dependency `pn-xtask` cannot import `pn-widgets`. Keep Rust `const` tables.
* **No `RGBA8` `CachedVectorTile` cache on `pn-sbc`:** Keep SBC at `0 B` vector tiles (`Target`).
* **No consumer CRUD suites:** Exclude calendars, WYSIWYG editors, editable node-graph IDEs, floating tear-off docking, cascading submenus, and 3D charts.
* **No anti-feature regressions (`PN-AF-001`–`PN-AF-010`):** Zero WebViews, zero `wgpu`/`naga` in `pn-web`, zero bundled `OFL-1.1` fonts, zero copyleft crates, zero background timers, zero permanent dual Rust/`.sn` code, and zero client JS on `prangri.dev`.

---

## Open Questions

None. All brainstorm and review decisions are resolved and reflected in this document.

---

## Critical User Journeys (CUJs)

### CUJ 1: Keyboard Input, CJK IME Preedit, and `EscPrecedence`

* **Given:** A user opens `CommandPaletteWidget` containing a `TextField` and starts CJK or dead-key IME composition (`PreeditState` active, `BufferRev` frozen).
* **When:** The user presses `Escape` once during preedit, presses `Escape` again to clear the filter, presses `Escape` a third time to close, and presses `F6`/`Shift+F6`.
* **Then:** The first `Escape` cancels only IME preedit; `Enter` during preedit commits text instead of confirming; the third `Escape` closes the overlay and restores focus to `trigger_node_id` (or `fallback_landmark_id`); and `F6`/`Shift+F6` cycles landmarks via `pn_sbc::FocusRing`.

### CUJ 2: Mid-Drag `SafetyModal` Mount, `Alt+A` Minimize, and `300 ms` Cooldown

* **Given:** A user drags a `SplitTabStrip` divider (`PointerCapture` active, `>= 4 px` dead-zone cleared) when a Band 2 `SafetyModal` mounts at `mount_ms`.
* **When:** The user releases the pointer over `Allow` at `mount_ms + 50 ms`, presses `PointerDown` at `mount_ms + 20 ms` then `PointerUp` at `mount_ms + 305 ms`, presses `Escape`, minimizes with `Alt+A`, reopens, and clicks `Allow` after expiry.
* **Then:** Mounting `SafetyModal` cancels `PointerCapture` and reverts the preview; `EscPrecedence` step 1 blocks `Escape` (`VER-SURF-27`) and displays `APPROVAL_ESC_MICRO_HINT` without dismissing lower popovers; both premature pointer sequences fail the lazy `300 ms` cooldown (requiring a fresh `PointerDown` after `modal_cooldown_until_ms`); clock regression (`now_ms < mount_ms`) re-anchors the deadline safely; `Alt+A` unblocks `HitMap` and `pn-web` `inert` without resolving the decision; and a fresh click after reopen resolves the modal.

### CUJ 3: Single-Authority `pn-web` Under `VER-SURF-67` CSP

* **Given:** A browser user loads the `wasm32` `pn-shell` host binding `pn-widgets` and `pn-web` with a screen reader active (`DOCUMENT_CSP`: `style-src 'self'`, zero inline JS).
* **When:** The user navigates controls, pastes HTML containing an `sk-` secret token, and opens a `SafetyModal`.
* **Then:** `Canvas2dBackend` renders all 10 `DisplayOp` variants through `SrxDisplayList` with `0` inline `style="..."` violations and `<= 2.0 MiB` gzip (`Target`); the hidden IME `<textarea>` owns keyboard/IME via coarse static CSS grid classes; the `sr-only` ARIA mirror emits `AriaShadowPatch` updates and a `polite` announcement naming stripped HTML and redacted secret counts; non-safety mirror subtrees become `inert` only while `has_active_unminimized_safety_modal()` is `true`; and `ADR-0008` replay matches desktop hashes.

### CUJ 4: Six-Surface Degradation on `512 MiB` SBC and `10-Foot` TV

* **Given:** One scene (`SplitTabStrip`, `ActionList`, `PlanChecklist`, `SafetyCapsuleCard`) runs on a `512 MiB` ARM SBC (`ShunyaDark`/`HcDark`) and a `10-foot` TV (`1080p`, D-pad).
* **When:** Both surfaces render the scene and process directional navigation and resize inputs.
* **Then:** On SBC, `DisplayListCellBackend` lowers `SrxDisplayList` to `pn_sbc::DirtyGrid` (`8x16` cells, `0` `ShadowRect` ops, `0 B` vector tiles, `<= 32 MiB` `VmRSS` `Target`) passing all `44` `G13` states; on TV, `DEG-TV-DPAD` enforces `5%` overscan, `>= 64 pt` targets, `NormalizedTileGrid` Tarjan SCC = `1`, `<= 2 Hz` redraws (`Target`), and structural border/glyph focus markers.

### CUJ 5: Tickless `0 Hz` Dormancy and `M4` Showcase Gate

* **Given:** CI runs `srx-gui showcase --verify` and headless suites across all registered `WidgetSpec` entries.
* **When:** Two idle `step_frame` ticks execute with no input, followed by a synthetic 1-pixel drift test on one showcase strip.
* **Then:** Both idle ticks assert `painted == false && ops_submitted == 0` with `FramePacer::next_deadline_us` returning `None` (any accidental dirty flag logs `DirtyReason` and `dirty_source_widget_id`); Tier 1 verifies `44` `G13` states; Tier 2 verifies replay, `AriaMirrorSnapshot`, `HitMap`, and Band 2 sealing; and Tier 3 flags the mismatched hash against the Rust `const` table in `crates/pn-shell/src/showcase.rs`, writing a `P6` PPM and `pn-diff` heatmap.

---

## Technical Plan (Architecture)

### 1. Crate Topology and Additive Cargo Features

Zero-dependency shared contracts live in `pn-core`. `pn-sbc` stays zero-dependency. `pn-seam` stays `pn-sbc`-only (no `pn-seam -> pn-core` edge).

```mermaid
flowchart TD
    Core["pn-core: IR, A11y, sanitize, events"]
    Layout["pn-layout: clearable flex layout"]
    Sbc["pn-sbc: ComponentTokens, DirtyGrid"]
    Prim["pn-widgets::primitives (5 modules)"]
    Ctrl["pn-widgets::controls (M2, M3B)"]
    Comp["pn-widgets::composites (ADE, SBC)"]
    Render["pn-render: DisplayList, CellBackend"]
    Web["pn-web: Canvas2D, ARIA mirror"]
    Shell["pn-shell: workbench, showcase"]

    Core --> Layout
    Core --> Prim
    Layout --> Prim
    Sbc --> Prim
    Prim --> Ctrl
    Ctrl --> Comp
    Prim --> Comp
    Comp --> Shell
    Core --> Render
    Sbc --> Render
    Core --> Web
    Layout --> Web
    Render --> Web
    Render --> Shell
    Web --> Shell
```

Inside `crates/pn-widgets/src/`:

* **`primitives/`:** Five cohesive zero-paint modules (`context.rs`, `input.rs`, `focus.rs`, `text_edit.rs`, `viewport.rs`). Structs use integer `u32`/`u64` handle IDs (no raw pointers, no cycles). No fake `#[repr(C)]` POD mandate on heap-owning Rust structs.
* **`controls/`:** Atomic UI units owning one primary `A11yRole`, built strictly from `primitives/` and `ComponentTokens`.
* **`composites/`:** Domain assemblies (existing **9** widgets across **8** modules moved here with root `pub use` module and type re-exports intact).
* **Additive Cargo features:** `--no-default-features` builds the `0 B` tile SBC baseline (`Target`). `desktop-vector-tiles` moves from `crates/pn-widgets` to `crates/pn-render` (`default = ["desktop-vector-tiles"]`), with `default-features = false` on internal `pn-render` edges (`pn-diff`, `pn-web`, `pn-shell`) per [blood-heroui-upgrades.md](./blood-heroui-upgrades.md) to prevent workspace feature-unification leaks into SBC builds.

### 2. Single Visual Authority, Sealed `PaintContext`, and Event Dispatch

`SrxDisplayList` (10 ops) is the single visual and event authority on every surface.

```mermaid
flowchart LR
    Input["OS, Web, TV, SBC events"] --> Cap["PointerCapture, Esc chain"]
    Cap --> Kernel["Layer 1 primitives"]
    Kernel --> Paint["PaintContext, optional ARIA"]
    Paint --> DL["SrxDisplayList (10 ops)"]
    Paint --> A11y["AccessKit, Web ARIA mirror"]
    DL --> Desk["Desktop, TV, Web Canvas"]
    DL --> Grid["SBC DirtyGrid (0 B tiles)"]
```

#### Retained Widget Ownership and Event Dispatch

`PrangriWorkbench` owns retained widget instances indexed by stable `WidgetId(u64)`. Events flow deterministically without widening `pn-seam::UiIntent`:

1. Host translates OS/Web/TV/SBC input into `pn_core::WidgetEvent` (reusing `pn_sbc::KeyEvent`, extended with `KeyEvent::F6`).
2. `EscPrecedence` and `PointerCapture` inspect the event first (`SafetyModal` cooldown and active drag checks).
3. `HitMap` routes pointer events back-to-front by `RenderBand`, then paint order; `FocusScope` routes key and IME events to the focused widget.
4. Parent composite inspects or delegates to the child widget, which updates state and returns `Option<WidgetAction>`.
5. `WidgetAction` (closed enum: `None`, `Redraw`, `TextChanged { widget_id }`, `Submitted { widget_id }`, `Activated { widget_id, item_index }`, `SplitChanged { widget_id, ratio_bp }`, `DismissOverlay { overlay_id }`, `ModalDecision { overlay_id, approved }`) bubbles to `PrangriWorkbench`.
6. `PrangriWorkbench` translates only coarse host outcomes onto `pn-seam::UiIntent` (whose C11 wire form `srx_intent__IntentItem_t` remains 8 bytes).

#### Sealed `PaintContext` and Buffer Caps

`PaintContext` replaces local `glyph_cursor = 0u32` loops with one shared UTF-8 byte buffer:

* `PaintContext` holds a **private** `list: &'a mut SrxDisplayList`, shared `glyph_buf: &'a mut String`, `shaped_runs: &'a mut Vec<(u64, String)>`, `hit_map: &'a mut HitMap`, optional `aria: Option<&'a mut AriaMirrorBuilder>` (`None` on SBC and normal `120 Hz` frames), and `render: &'a RenderContext` (no unused lifetime).
* Regular widgets emit only `RenderBand::Chrome` or `RenderBand::GlyphGrid` via typed methods (`push_chrome_op`, `push_glyph_op`, `push_glyph_text`).
* Band 2 emission (`push_band2_op`) requires a single-use `OverlayPaintToken` minted exclusively by `OverlayDispatcher::begin_band2_pass`.
* Before issuing `OverlayPaintToken`, `OverlayDispatcher` auto-closes lingering Band 0/1 clips on the list without modifying the `SrxDisplayList` struct layout.
* `SoftwareCompositor::draw_shaped_run` (`compositor.rs:412-425`) uses direct indexed lookup instead of `O(R^2)` linear search with `.clone()`.

| Constant | Value | Purpose |
| :--- | :---: | :--- |
| `BAND2_RESERVED_OPS` | `512` | Op slots reserved inside `MAX_DISPLAY_OPS` for `SafetyModal`. |
| `BAND2_RESERVED_CLIPS` | `4` | Clip depth reserved inside `MAX_CLIP_DEPTH` for Band 2. |
| `MAX_GLYPH_BUF_BYTES` | `262_144` | Fail-closed per-frame UTF-8 glyph buffer cap (`256 KiB`). |
| `MAX_HIT_ENTRIES` | `4_096` | Fail-closed per-frame `HitMap` entry cap. |
| `MAX_ARIA_NODES` | `2_048` | Fail-closed pull-only `AriaMirrorSnapshot` node cap. |
| `MAX_SHAPED_RUNS` | `2_048` | Fail-closed per-frame shaped run table cap. |
| `DRAG_DEADZONE_PX` | `4` | Manhattan pixel threshold before drag activation. |
| `MODAL_COOLDOWN_MS` | `300` | Lazy input-acceptance cooldown after `SafetyModal` mount. |

### 3. Five Cohesive `primitives/` Modules (`M1`)

All `M1` primitives are `#![forbid(unsafe_code)]`, deterministic under `ADR-0008` replay, and hold zero internal timers:

1. **`primitives/context.rs`:** `SurfaceProfile` (all 6 variants, where `WebAria` shares `WebCanvas` metrics with ARIA projection), `SurfaceMetrics`, `RenderContext`, sealed `PaintContext`, `OverlayPaintToken` adapter, and `WidgetAction`. Omits `tile_requests`.
2. **`primitives/input.rs`:** Flat `HitMap` (bounded by `MAX_HIT_ENTRIES`, blocking hits outside Band 2 only while `has_active_unminimized_safety_modal()` is `true`) and `PointerCapture` (`DRAG_DEADZONE_PX = 4`, drag abort on `SafetyModal` mount, lazy `MODAL_COOLDOWN_MS = 300` enforced on `PointerDown`, `PointerUp`, and `Key` confirm, requiring fresh `PointerDown` after expiry, re-anchoring when `now_ms < mount_ms`).
3. **`primitives/focus.rs`:** `FocusScope` (ordered focusable `WidgetId`s reusing `pn_sbc::FocusRing` for `F6`/`Shift+F6` landmarks), 1D `RovingFocus` (2D TV delegates to `pn_core::NormalizedTileGrid`), and `EscPrecedence`.
   * **`EscPrecedence` order (step 1 blocks bypass):**
     1. If `OverlayDispatcher::has_active_unminimized_safety_modal()` is `true`: allow only IME preedit cancel when focus is inside the modal; otherwise block (`VER-SURF-27`), emit `APPROVAL_ESC_MICRO_HINT`, and log telemetry.
     2. Active `PreeditState` in the focused `TextEditPrimitive` (cancels preedit only; `BufferRev` unchanged).
     3. Open transient `Popover` / `Menu` below Band 2.
     4. Active non-empty filter or multi-selection in the focused composite.
     5. Dismissible overlay via `OverlayDispatcher::pop_protected()` (and non-LIFO `OverlayDispatcher::dismiss(id)`).
   * `OverlayDispatcher` stores private `trigger_node_id: Option<u64>` and `fallback_landmark_id: Option<u64>` inside `StoredOverlay` via additive `push_with_trigger` (keeping `OverlayEntry` unchanged). On close, `dismiss(id)`, or `Alt+A` minimize, focus restores to `trigger_node_id` or `fallback_landmark_id`.
   * **BloodHeroUI-derived amendments ([blood-heroui-upgrades.md](./blood-heroui-upgrades.md)):** Add `FocusModality { Pointer, Keyboard, Programmatic }` with a ring-visibility policy helper inside `pn-widgets` (`primitives/focus.rs`): `HcDark`, `HcLight`, and `TV 10-foot` always show rings; `512 MiB SBC` follows `Keyboard`/`Programmatic`; un-triggered `Programmatic` defaults to visible on non-text controls; `TextField` shows caret and border only on `Pointer`. Pre-increment `StoredOverlay::next_order` from `0` so overlay `mount_generation` is strictly `>= 1` (static controls use `0`), paired with a typed `LocalEditGuard` struct (`<= 1_023` UTF-8 bytes, `!ime_preedit_active`, `is_focused`, `is_enabled`, `!is_readonly`, `!safety_modal_active`, revision and generation match). Reuse shared `pn-core::text_fold::fold_char` (`< 1.5 KiB` `Target`, `11` lowercase / `15` total ligatures) for `CommandPaletteWidget` (exact `wave3` ASCII parity) and `ActionList` folded substring filtering.
4. **`primitives/text_edit.rs`:** `TextEditPrimitive` (UTF-8 buffer with `is_char_boundary` and grapheme-cluster validation on `ImePreedit`, `BufferRev` freeze during composition, `Enter`/`Esc`/shortcut suppression while composing, `INV-GUI-02` paste sanitization), `SelectionModel` (single/multi/range over `u32`), and `SplitRatioKernel` (wrapping `pn_layout::split_pane_rects`, `0.05..=0.95` clamp, `HairlineRule` preview on SBC/TV).
5. **`primitives/viewport.rs`:** Moved from `crates/pn-widgets/src/viewport.rs` (re-exported at root) preserving exact `VirtualViewport` math for `wave3_dual_run_parity`.

`DragReorderKernel`, `TypeaheadBuffer`, `AsyncViewState`, `FormFieldState`, and `DeadlineSource` are deferred out of `M1`. Time-dependent checks use caller-supplied `now_ms` and existing `FramePacer::next_deadline_us` (`crates/pn-render/src/pacer.rs:54`).

### 4. `A11yRole` (16 Variants), `pn-web` Host/ARIA, `pn-sbc` Cell Backend, and `C8Palette`

#### Lightweight `AriaMirrorNode` (`pn-core::a11y`)

Expand `A11yRole` from `8` to **16** variants consumed by `M2` and existing widgets: `Window`, `Pane`, `Region`, `TextInput`, `Terminal`, `Button`, `ListBox`, `Option`, `TabList`, `Tab`, `TabPanel`, `Splitter`, `Status`, `SafetyBanner`, `ModalDialog`, `Tile`. Pair with `A11yStateFlags(u16)` and `A11yLivePoliteness` (`Off`, `Polite`, `Assertive`).

Keep `pn_core::A11yCoalescer` as the event coalescer. Add pull-only `AriaMirrorNode` (wrapping `A11yNodeSpec` with `bounds`, `flags`, `live`, `label`, `value_text`, `description`—all passed through `pn-core::sanitize` and `scrub_k_inv_12`) and `AriaMirrorSnapshot` (`focus_node_id`, `safety_modal_active`, `nodes`). Do not add `surface_id`, `epoch`, `A11yAction`, `STALE_A11Y_EPOCH`, or `ActionOrigin` while external-agent IPC stays deferred.

#### `pn-web` Composition Host, Focus Arbitration, and `Canvas2dBackend`

* **Composition boundary:** A `wasm32`-clean Cargo feature slice of `pn-shell` (excluding `pn-diff` and native CLI binaries) binds `pn-widgets` and `pn-web`.
* **Focus arbitration:** `<canvas>` owns pointer input and painted visuals (`SrxDisplayList`). The hidden IME `<textarea>` owns keyboard and IME composition, positioned via coarse static CSS grid classes under `style-src 'self'` (zero inline `style="..."`). The `sr-only` ARIA mirror receives `AriaShadowPatch` deltas and stays non-interactive.
* **`SafetyModal` `inert`:** `WebDomBridge` sets `inert` on non-safety mirror subtrees only when `has_active_unminimized_safety_modal()` is `true`. `INV-GUI-02` strips and `K-INV-12` redactions emit `polite` live announcements.
* **`Canvas2dBackend` routing:** Add `Canvas2dBackend::set_glyph_buffer(&mut self, glyph_text: &str)`. `WebSurfaceHost` routes frames containing non-glyph `DisplayOp` variants to `Canvas2dBackend` per frame **without** latching `WebGpuFailoverMachine`, keeping `W5-webgpu-failover` intact.
* **Doc amendment:** `M0` records an explicit amendment superseding [renderer.md](./renderer.md) §3 (replacing live DOM chrome with the non-visual ARIA mirror).

#### `pn-sbc` `DisplayListCellBackend` and `ComponentTokens` (`C8Palette` `37..=52`)

* **`DisplayListCellBackend`:** Add `crates/pn-render/src/cell_backend.rs` implementing `pn_core::RenderBackend` (keeping `pn-sbc` zero-dependency). It lowers `SrxDisplayList`, `glyph_buf`, and `C8Palette` onto `pn_sbc::DirtyGrid` (`8x16` cells, `0 B` vector tiles).
* **`ComponentTokens` and `C8Palette`:** `build_theme_palette(id)` packs both banks into one 256-slot table. Allocate slots **`37..=44`** (normal) and **`45..=52`** (CVD) for `focus_ring`, `status_pass`, `status_warn`, `status_fail`, `status_info`, `disabled_fg`, `selection_bg`, and `selection_fg`.
* **Token ownership (`ADR-0005`):** Source `prangri-dark` and `prangri-light` anchors directly from [brand/tokens.toml](../brand/tokens.toml). Derive the remaining 20 Trinity themes deterministically from each theme's base 6 `ThemeSwatches` via quantized RGB blending until upstream `SharbhDev/sharbh` publishes extended slots.
* **Per-role `G13` floors:** Enforce `4.5:1` standard / `7.0:1` high-contrast for text (`selection_fg`), `3.0:1` for `focus_ring` and status graphics, `Delta E OK >= 0.12` across status hues, and dimmed text **plus** mandatory structural glyph markers (`>`, `[x]`, `[-]`) for `disabled_fg` and forced-colors focus states.

### 5. `LayoutTree`, Shared `pn-core::sanitize`, and Band 2 Cleanup

* **`crates/pn-layout/src/tree.rs`:** Add `LayoutTree::clear(&mut self)` (retaining capacities) and additive `LayoutTree::compute_into(&mut self, viewport: Rect, out: &mut Vec<ComputedBox>)` (retaining scratch `Vec`s). Keep `&self` `compute()` intact. Defer `FlexWrap`, `SizeSpec::Intrinsic`, and `anchor_popover_rect`.
* **Shared sanitizer (`pn-core::sanitize`):** Move the existing predicate from `a11y.rs:29-41` and `overlay.rs:58-70` (already blocking `U+E0000..=U+E007F`) into `crates/pn-core/src/sanitize.rs` as `is_unsafe_ui_char` and `strip_unsafe_ui_chars`. Delete duplicates in `plan.rs`, `thread.rs`, and `usage.rs`. Add `U+E0000..=U+E007F` checks to `pn-platform/src/clipboard.rs:106` and `pn-seam/src/posture.rs:197`. Keep full ANSI stripping at `pn-seam` and `workbench.rs`.
* **Band 2 cleanup (`M3A`):** Move `CodeEditorWidget` caret (`editor.rs:283-290`) and `DisplayOp::ImeUnderline` (`editor.rs:293-301`; also `workbench.rs:1058`) into `RenderBand::GlyphGrid`. Move `TileWallboardWidget` `STALE` (`safety.rs:365`) into `RenderBand::Chrome`. Update `wave3_dual_run_parity.rs` expectations atomically.

### 6. `WIDGET_CATALOG` and Six-Surface `DEG-*` Matrix

One Rust table `const WIDGET_CATALOG: &[WidgetSpec]` in `crates/pn-widgets/src/catalog.rs` is the sole catalog source. A workspace unit test verifies unique IDs, valid `A11yRole` entries, and all six surface columns (no `features/widgets.yaml`).

| Milestone & Layer | Component | `shulni_tier` | `Desktop` | `Web-Canvas` | `Web-ARIA` | `Mobile / Tablet` | `TV 10-foot` | `512 MiB SBC` |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **`M1` `primitives`** | `context`, `input`, `focus`, `text_edit`, `viewport` | Host (future `.sn`) | `Full` | `Full` | `Mirror` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| **`M2` `controls`** | `TextField` (no ISO-8601 mask) | Host | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| **`M2` `controls`** | `ActionList` / `ButtonBar` | Host | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| **`M2` `composites`** | `SplitTabStrip` | Host | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| **`M3A` existing (6)** | `VirtualViewport`, `CodeEditor`, `UnifiedDiff`, `CommandPalette`, `SafetyCapsuleCard`, `TileWallboard` | `Wave 3` `.sn` (`5` mods) | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `Wallboard: Full` | `DEG-SBC-QUANT` |
| **`M3A` existing (3)** | `PlanChecklist`, `ThreadTimeline`, `AmbientUsageBadge` | Host | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| **`M3B` backlog** | Demand-driven controls and composites | Host | Per addendum | Per addendum | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | Per addendum | `DEG-SBC-QUANT` |

Named degradation rules (`DEG-*`):

* `DEG-SHADOW-FLAT`: Emit `0` `ShadowRect` ops when `!theme.allows_elevation_shadow()` (`ShunyaDark`, `HcDark`, `HcLight`, SBC).
* `DEG-SBC-QUANT`: Project `SrxDisplayList` via `DisplayListCellBackend` onto `DirtyGrid` (`8x16` cells, `0 B` vector tiles `Target`, `G13` 44-state floor).
* `DEG-TV-DPAD`: Enforce `5%` overscan, `>= 64 pt` targets, `NormalizedTileGrid` Tarjan SCC = `1`, and `<= 2 Hz` (`Target`).
* `DEG-MOB-SHEET`: Enforce `>= 44 pt` targets; collapse splits and dialogs into single-column sheets.
* `DEG-WEB-ARIA`: Paint on `<canvas>` via `SrxDisplayList`; mirror non-interactive `sr-only` ARIA nodes under `VER-SURF-67` CSP.
* `DEG-IDLE-0HZ`: Zero internal widget timers; `FramePacer::next_deadline_us` governs wakeups.
* `DEG-SAFE-TEXT`: Apply `pn-core::sanitize` and `scrub_k_inv_12` before paint, A11y, or ARIA output.

### 7. Observability and Three-Tier Verification Pyramid

* **Telemetry (`pn-core::telemetry`, `pn-render::compositor`):** Add `DirtyReason` and `dirty_source_widget_id: u64` to `WorkbenchFrameReport` and `RingTelemetrySink`. Track `display_list_cap_hits`, `clip_overflows`, `layout_cap_hits`, `inv_gui_02_drops`, and `modal_cooldown_rejections`. Reuse `CompositorStats` (`compositor.rs:16`, which already tracks `tile_misses`) and add `tile_evictions: u64`. Add `SoftwareCompositor::new_with_tile_budget(...)`.
* **Tier 1 (Algebraic `G13`):** Verify all `44` quantized states (`22` themes x `2` `cvd_safe`) across `C8Palette` slots `37..=52` and per-role floors.
* **Tier 2 (Headless behavioral):** Run `ADR-0008` replay checks asserting state hashes, `AriaMirrorSnapshot` roles/redaction, `HitMap` bounds, Band 2 sealing (`0` unauthorized ops), forced-colors markers, `pn-web` `AriaShadowPatch`/CSP checks, and two-tick `0 Hz` dormancy (`painted == false && ops_submitted == 0`).
* **Tier 3 (Sparse showcase anchors):** Build compact strips (`640x360` desktop/web/TV, `384x256` SBC) across `SharbhDark`, `SharbhLight`, `ShunyaDark`, and `HcDark`. Check `(scene_id, surface, theme, display_list_hash, pixel_fnv1a64)` against a Rust `const` table in `crates/pn-shell/src/showcase.rs`. Emit `P6` PPM and `pn-diff` heatmaps only on mismatch or `--dump-ppm`.

---

## Alternatives Considered

### Alternative A: Full General-Purpose Ecosystem Kit (60–100+ Controls)

* **Pros:** Covers broad consumer web and desktop catalogs immediately.
* **Cons:** Exceeds solo-maintainer capacity, risks `<= 32 MiB` SBC `VmRSS` (`Target`) and `<= 2.0 MiB` gzip `pn-web` (`Target`), and drags unrelated CRUD maintenance into Prangri.
* **Reason for Rejection:** Scope focus favors ADE, SBC HMI, and core controls over consumer calendar, WYSIWYG, or 3D suites.

### Alternative B: Headless Primitives Only

* **Pros:** Minimizes `crates/pn-widgets` size.
* **Cons:** Duplicates accessibility, sanitization, and `G13` logic across every downstream host rebuilding ADE and SBC widgets.
* **Reason for Rejection:** Keeping core controls and domain composites in `pn-widgets` preserves consistent security and accessibility contracts.

### Alternative C: Mirror Every New Widget 1:1 into `wave3/pn_widgets`

* **Pros:** Maintains immediate structural symmetry between Rust and `.sn`.
* **Cons:** `wave3/pn_widgets/abi/pn_widgets.h` uses fixed inline slabs at `SRX_ABI_VERSION = 1u`. Mirroring every composite prematurely causes ABI churn and permanent dual-implementation debt (`PN-AF-008`).
* **Reason for Rejection:** Keeping `wave3/pn_widgets` scoped to its 5 graduated modules preserves ABI stability until `SBC_SLAB` soak ends.

### Alternative D: Immediate Multi-Crate Split

* **Pros:** Enforces Cargo-level crate boundaries immediately.
* **Cons:** Inflates workspace crate count and maintenance overhead before compile times or external reuse require it.
* **Reason for Rejection:** Acyclic intra-crate submodules plus additive Cargo features enforce layering with lower overhead.

### Alternative E: Dual Live Interactive HTML/ARIA Controls on `pn-web`

* **Pros:** Uses native browser form widgets and traversal.
* **Cons:** `DOCUMENT_CSP` (`style-src 'self'`) blocks inline geometry styles; browser top-layer dialogs can occlude Band 2 `SafetyModal`; and dual DOM/Canvas focus diverges from `ADR-0008` replay.
* **Reason for Rejection:** Single-authority `SrxDisplayList` painting with a non-interactive `sr-only` ARIA mirror preserves CSP compliance, Band 2 sealing, and replay determinism.

### Alternative F: In-Crate Markdown Parser, Arbitrary OKLCH Picker, and SBC Vector Tiles

* **Pros:** Bundles richer standalone formatting, arbitrary colors, and vector charts directly in `pn-widgets`.
* **Cons:** Runtime Markdown parsing risks quadratic DoS; arbitrary OKLCH colors invalidate `C8` 256-slot palettes and `G13` proofs; and `RGBA8` vector tiles threaten `<= 32 MiB` SBC `VmRSS` (`Target`).
* **Reason for Rejection:** Parse Markdown upstream in `srx`, constrain colors to `22` `G13`-audited presets, and keep SBC at `0 B` vector tiles (`Target`).

### Alternative G: Build All 35+ Controls Upfront in `M2`

* **Pros:** Delivers the full catalog in one milestone.
* **Cons:** Locks ergonomics before live Sharbh consumers, `ADR-0008` replay, and physical `G14b` measurements validate requirements.
* **Reason for Rejection:** Delivering `M1` primitives and 3 `M2` core controls first reduces rework before `M3B` demand-driven expansion.

### Alternative H: Full Cartesian Pixel-Golden Matrix (`P6` PPMs)

* **Pros:** Snapshots every widget across every theme and surface combination.
* **Cons:** Uncompressed `1280x720` `P6` PPMs occupy `2.64 MiB` (`2.76 MB`) each, inflating repository size and failing dozens of baselines per 1 px change.
* **Reason for Rejection:** The three-tier verification pyramid isolates contrast, logic, and rasterizer regressions with a compact Rust `const` hash table.

---

## Non-Functional Requirements

### Security and Privacy

* **Hostile-input quarantine (`INV-GUI-02`):** `pn-core::sanitize` strips disallowed controls, BiDi overrides, and Unicode Tags (`U+E0000..=U+E007F`). `pn-platform/src/clipboard.rs` and `pn-seam/src/posture.rs` enforce the same range. External drops fail closed unless routed through `pn-platform::quarantine_clipboard`.
* **Sealed Band 2 (`INV-GUI-08`, `VER-SURF-27`):** `PaintContext` requires `OverlayPaintToken` for Band 2 writes and reserves `512` ops and `4` clips. `SafetyModal` ranks first in `EscPrecedence`, aborts active drags, and enforces lazy `300 ms` cooldown on `PointerDown`, `PointerUp`, and `Key` confirm. `Alt+A` minimizes and unblocks input.
* **Secret redaction (`K-INV-12`):** `AriaMirrorNode` text, live announcements, and `RingTelemetrySink` entries pass through `scrub_k_inv_12`.
* **Strict CSP (`VER-SURF-67`):** `pn-web` uses static CSS classes (`style-src 'self'`), zero inline `style="..."` attributes, and zero inline JS.

### Performance, Memory, and Bundle Budgets

* **SBC (`512 MiB` ARM, `Target`):** `<= 32 MiB` `VmRSS`, `0 B` vector tile cache (`--no-default-features`), and `0` steady-state heap allocations in `LayoutTree::clear()` + `compute_into()`.
* **Desktop (`Target`):** `<= 180 MiB` idle PSS, `120 Hz` pacing (`<= 8.33 ms`), `O(len)` UTF-8 `GlyphSlab` slicing, direct indexed `draw_shaped_run`, and `<= 2 MiB` optional `VectorTileCache`.
* **Web (`pn-web`, `Target`):** `<= 2.0 MiB` gzip initial WASM core (verified via `W5` bundle checks).
* **Idle dormancy (`PN-AF-007`, `Target`):** `0 Hz` redraws with zero autonomous widget timers, checked by two-tick assertions (`painted == false && ops_submitted == 0`).

### Rollout, Compatibility, and Rollback

* **Compatibility:** Preserve 100% of root `pn-widgets` `pub use` exports, `wave3/pn_widgets` `SRX_ABI_VERSION = 1u` (`0` parity mismatches), and 8-byte C11 `srx_intent__IntentItem_t`.
* **Revertability:** Land each milestone (`M0` -> `M1` -> `M2` -> `M3A` -> `M4`) as an atomic PR inside `~/Knowledge/worktrees/prangri-<slug>` so any milestone reverts cleanly without blocking Sharbh Track A (`gpui 0.3.x`).

---

## Risks and Mitigations

| Risk | Impact | Mitigation |
| :--- | :--- | :--- |
| Band 2 bypass or cooldown TOCTOU (`INV-GUI-08`) | Premature or spoofed `SafetyModal` approval | Private `PaintContext::list`, `OverlayPaintToken`, `BAND2_RESERVED_OPS/CLIPS`, Step-1 `EscPrecedence`, lazy `300 ms` check on `PointerDown`/`PointerUp`/`Key`. |
| SBC `VmRSS` growth above `32 MiB` (`Target`) | SBC OOM or swap thrashing | `--no-default-features` (`0 B` vector tiles), `DisplayListCellBackend` (`DirtyGrid`), fail-closed buffer caps, `Option<&mut AriaMirrorBuilder>`. |
| `style-src 'self'` coarse IME positioning | Imperfect CJK candidate window offset on `pn-web` | Coarse static CSS grid classes align hidden `<textarea>` without inline styles; document residual offset limit in `pn-web`. |
| WASM bundle creep from Unicode tables | `pn-web` exceeds `2.0 MiB` gzip (`Target`) | Zero third-party Unicode crates; minimal case-fold tables and `W5` gzip size gate on every release build. |
| Wave 3 dual-run parity drift | `wave3_dual_run_parity` CI failure | Migrate caret/`ImeUnderline`/`STALE` atomically with `wave3_dual_run_parity.rs` and preserve `VirtualViewport` math. |
| Non-`prangri` Trinity theme contrast drift | `G13` failure across 20 external themes | Deterministic RGB derivation formula verified by `G13` across all `44` quantized states and `Delta E OK >= 0.12`. |
| Deferred external-agent IPC scope creep | Blocked `M1`–`M2` delivery | Exclude `surface_id`, `epoch`, `A11yAction`, and `ActionOrigin` while external-agent IPC stays deferred. |

---

## Additional Resources

* [Prangri Layered Architecture](./architecture.md)
* [Agentic UI Hardening Design](./agentic-ui-hardening.md)
* [GPU Renderer and `StranglerSeam` Design](./renderer.md)
* [Low-Memory SBC GUI Architecture](./sbc.md)
* [Feature Freeze and Anti-Features](../features/freeze.md)
* [Six-Surface Capability Matrix](../features/matrix.md)
* [C11 Flat-Slab ABI Specification](../specs/abi.md)
* [Prangri Brand Token Manifest](../brand/tokens.toml)

---

## Future Improvements

* **Wave 3 `DESKTOP_ARENA` `.sn` graduation:** After `SBC_SLAB` soak ends, graduate `M1` primitives into `wave3/pn_widgets` and delete duplicate Rust logic per `PN-AF-008`.
* **Full-op `pn-web` `WebGPU` shaders:** Extend `crates/pn-web/src/wgsl.rs` beyond `GlyphSlab` so `WebSurfaceHost` renders all 10 ops on `WebGPU`.
* **Optional desktop/web `CachedVectorTile` charts:** Add bounded (`<= 2 MiB` `Target`), feature-gated chart producers with mandatory tabular `AriaMirrorNode` summaries.
* **Physical `G14b` hardware benchmarks:** Replace `Target` labels with `Measured (<hardware>, <command>)` once physical Pi Zero 2 W runners attach under `PN-F-031`.
* **Deferred `M3B` controls and external-agent IPC:** Add controls and external-agent IPC only after per-widget addenda and security sign-off.

---

## Detailed Implementation Plan

`ADR-0008` Stage 0/3 (`e-pn08-hardening`, `PN-F-033`, and UTF-8 byte-sliced `draw_glyph_slab`) are already landed on `main`. Each milestone below lands as an atomic signed PR inside `~/Knowledge/worktrees/prangri-<slug>`.

### Target Files to Create or Modify

#### M0 — Governance, Docs Amendment, and Plan Registration

1. `adr/0010-component-architecture.md` (`Create`), `adr/README.md` (`Modify`), `design/renderer.md` (`Modify`)
   * Record the three-layer architecture, single visual authority, `M0`–`M4` schedule, and explicit amendment superseding [renderer.md](./renderer.md) §3.
2. `features/freeze.md` (`Modify`), `features/ledger.yaml` (`Modify`), `features/matrix.md` (`Modify`)
   * Register `PN-F-034` (`M1` primitives and `DisplayListCellBackend`), `PN-F-035` (`M2` core controls and `pn-web` mirror), and `PN-F-036` (`M4` showcase gate).
3. `plan/epics/e-pn09-component-architecture.md` (`Create`), `plan/tasks/t-pn09-m1-primitives.md` (`Create`), `plan/tasks/t-pn09-m2-core-controls.md` (`Create`), `plan/tasks/t-pn09-m3-migration.md` (`Create`), `plan/tasks/t-pn09-m4-verification.md` (`Create`), `plan/README.md` (`Modify`), `.srx/ste-glossary.toml` (`Modify`), `README.md` (`Modify` via `cargo xtask docs sync`), `CHANGELOG.d/20261226-component-arch-m0.md` (`Create`)
   * Register the acyclic epic and task DAG, add new technical names to `.srx/ste-glossary.toml`, sync `README.md` inventory (`srx:sync:start:readme_inventory`), and record the `M0` changelog fragment.

#### M1 — Shared Contracts, Five Primitive Modules, Layout, Tokens, and Cell Backend

4. `crates/pn-core/src/sanitize.rs` (`Create`), `crates/pn-core/src/lib.rs` (`Modify`), `crates/pn-platform/src/clipboard.rs` (`Modify`), `crates/pn-seam/src/posture.rs` (`Modify`)
   * Extract `is_unsafe_ui_char` and `strip_unsafe_ui_chars` from `a11y.rs:29-41` and `overlay.rs:58-70` into `pn-core/src/sanitize.rs`. Add `U+E0000..=U+E007F` checks to `clipboard.rs:106` and `posture.rs:197` without adding a `pn-seam -> pn-core` edge.
5. `crates/pn-core/src/a11y.rs` (`Modify`), `crates/pn-core/src/overlay.rs` (`Modify`), `crates/pn-core/src/telemetry.rs` (`Modify`), `crates/pn-core/src/event.rs` (`Create`), `crates/pn-core/src/lib.rs` (`Modify`)
   * Expand `A11yRole` to `16` variants; add `A11yStateFlags(u16)`, `A11yLivePoliteness`, `AriaMirrorNode`, `AriaMirrorSnapshot`, and `AriaMirrorBuilder` (no deferred external-agent IPC). Reuse `pn_core::A11yCoalescer`. Add `OverlayDispatcher::push_with_trigger`, `has_active_unminimized_safety_modal()`, `dismiss(id)`, and `begin_band2_pass`. Add `DirtyReason`, `dirty_source_widget_id`, and failure counters to `RingTelemetrySink`. Define `WidgetEvent` reusing `pn_sbc::KeyEvent`.
6. `crates/pn-layout/src/tree.rs` (`Modify`)
   * Add `LayoutTree::clear(&mut self)` and `LayoutTree::compute_into(&mut self, viewport: Rect, out: &mut Vec<ComputedBox>)`. Keep `&self` `compute()` intact.
7. `crates/pn-sbc/src/input.rs` (`Modify`), `crates/pn-sbc/src/theme.rs` (`Modify`), `crates/pn-sbc/src/lib.rs` (`Modify`), `brand/tokens.toml` (`Modify`)
   * Add `KeyEvent::F6`. Add `ComponentTokens` and populate `C8Palette` slots `37..=44` (normal) and `45..=52` (CVD). Sync `prangri-*` anchor keys in `brand/tokens.toml` and extend `G13` per-role audits across `44` states.
8. `crates/pn-render/src/compositor.rs` (`Modify`), `crates/pn-render/src/cell_backend.rs` (`Create`), `crates/pn-render/src/lib.rs` (`Modify`)
   * Add `tile_evictions: u64` to `CompositorStats` (`compositor.rs:16`), add `SoftwareCompositor::new_with_tile_budget(...)`, replace `draw_shaped_run`'s linear search with direct indexed lookup (`compositor.rs:412-425`), and implement `DisplayListCellBackend` (`pn_core::RenderBackend` -> `pn_sbc::DirtyGrid`).
9. `crates/pn-widgets/Cargo.toml` (`Modify`), `crates/pn-widgets/src/lib.rs` (`Modify`), `crates/pn-widgets/src/catalog.rs` (`Create`), `crates/pn-widgets/src/viewport.rs` (`Delete`), `crates/pn-widgets/src/primitives/mod.rs` (`Create`), `crates/pn-widgets/src/primitives/context.rs` (`Create`), `crates/pn-widgets/src/primitives/input.rs` (`Create`), `crates/pn-widgets/src/primitives/focus.rs` (`Create`), `crates/pn-widgets/src/primitives/text_edit.rs` (`Create`), `crates/pn-widgets/src/primitives/viewport.rs` (`Create`), `crates/pn-widgets/tests/primitives_suite.rs` (`Create`), `CHANGELOG.d/20261226-component-arch-m1.md` (`Create`)
   * Move `desktop-vector-tiles` to `crates/pn-render/Cargo.toml` (`default = ["desktop-vector-tiles"]`, no defaults = `0 B` SBC baseline, `default-features = false` on internal `pn-render` edges per [blood-heroui-upgrades.md](./blood-heroui-upgrades.md)). Move `viewport.rs` to `primitives/viewport.rs` with root `pub use primitives::viewport;` re-export. Implement the 5 cohesive primitive modules, closed `WidgetAction`, sealed `PaintContext`, `WIDGET_CATALOG`, and unit tests.

#### M2 — Core Controls (`TextField`, `ActionList`/`ButtonBar`, `SplitTabStrip`) and `pn-web` Mirror

10. `crates/pn-widgets/src/controls/mod.rs` (`Create`), `crates/pn-widgets/src/controls/text_field.rs` (`Create`), `crates/pn-widgets/src/controls/action_list.rs` (`Create`), `crates/pn-widgets/src/composites/mod.rs` (`Create`), `crates/pn-widgets/src/composites/split_tab_strip.rs` (`Create`), `crates/pn-widgets/tests/core_controls_suite.rs` (`Create`)
    * Implement `TextField` (generic validator hook, no ISO-8601 masking), `ActionList`/`ButtonBar`, and `SplitTabStrip`. Register all three in `WIDGET_CATALOG`.
11. `crates/pn-web/src/dom.rs` (`Modify`), `crates/pn-web/src/canvas2d.rs` (`Modify`), `crates/pn-web/src/host.rs` (`Modify`), `crates/pn-web/src/security.rs` (`Modify`), `crates/pn-web/src/lib.rs` (`Modify`), `crates/pn-shell/Cargo.toml` (`Modify`), `CHANGELOG.d/20261226-component-arch-m2.md` (`Create`)
    * Add `AriaShadowPatch` (`sr-only` static CSS, `inert` gated on `has_active_unminimized_safety_modal()`, `polite` live redaction announcements). Add `Canvas2dBackend::set_glyph_buffer(&mut self, glyph_text: &str)` and non-latching per-frame Canvas2D routing in `WebSurfaceHost`. Add `wasm32`-clean feature slice in `crates/pn-shell/Cargo.toml` binding `pn-widgets` and `pn-web`.

#### M3A — Existing Widget Migration and Workbench Integration

12. `crates/pn-widgets/src/editor.rs` (`Modify`), `crates/pn-widgets/src/diff.rs` (`Modify`), `crates/pn-widgets/src/palette.rs` (`Modify`), `crates/pn-widgets/src/safety.rs` (`Modify`), `crates/pn-widgets/src/plan.rs` (`Modify`), `crates/pn-widgets/src/thread.rs` (`Modify`), `crates/pn-widgets/src/usage.rs` (`Modify`), `crates/pn-widgets/src/lib.rs` (`Modify`), `crates/pn-ffi/tests/wave3_dual_run_parity.rs` (`Modify`), `crates/pn-shell/src/workbench.rs` (`Modify`), `CHANGELOG.d/20261226-component-arch-m3a.md` (`Create`)
    * Move existing widget modules into `crates/pn-widgets/src/composites/` with root `pub use` module and type re-exports preserved (or wrap in place while preserving module paths). Keep legacy `.paint()` shims delegating to `paint_with_context`. Move `editor.rs:283-290` caret and `editor.rs:293-301` `ImeUnderline` (plus `workbench.rs:1058`) into `RenderBand::GlyphGrid`, and `safety.rs:365` `STALE` into `RenderBand::Chrome`. Delete duplicate helpers in `plan.rs`, `thread.rs`, and `usage.rs`. Sync `wave3_dual_run_parity.rs`. Wire `PaintContext`, `HitMap`, `PointerCapture`, `FocusScope`, `EscPrecedence`, and `DirtyReason` in `workbench.rs`.

#### M3B — Demand-Driven Backlog (No Files Scheduled Here)

* Remaining controls (`Button`, `Checkbox`, `Switch`, `RadioGroup`, `Select`, `Slider`, `Tabs`, `Breadcrumb`, `Menu`, `Disclosure`, `ThemeCvdPicker`, `Badge`, `ProgressBar`, `NotificationStrip`, `Tooltip`, `Popover`, non-safety `Dialog`/`Sheet`, `DataTable`, `TreeView`, `Sparkline`/`BarGauge`) and composites (`SplitPane`, `DockTabGroup`, `InspectorPanel`, `StatusBar`, `ToolCallTraceCard`, `StreamLogPane`, `CompactStatusDeck`) are backlog items. Each item requires a separate per-widget addendum listing target files and tests before coding begins.

#### M4 — Showcase Gate Graduation and Final Governance Sync

13. `crates/pn-shell/src/showcase.rs` (`Create`), `crates/pn-shell/src/lib.rs` (`Modify`), `crates/pn-shell/src/bin/srx-gui.rs` (`Modify`)
    * Implement compact covering-array showcase scenes with a Rust `const` golden hash table inside `showcase.rs`. Add `srx-gui showcase --verify` and `--dump-ppm <dir>`.
14. `.srx/gates.yaml` (`Modify`), `crates/pn-shell/src/gates.rs` (`Modify`), `crates/pn-xtask/src/gates.rs` (`Modify`), `README.md` (`Modify` via `cargo xtask docs sync`), `CHANGELOG.d/20261226-component-arch-m4.md` (`Create`)
    * Register live gate `VER-SURF-68-component-catalog-showcase` and bump `EXPECTED_LIVE_GATES` from `20` to `21`. Sync `README.md` and record the `M4` changelog fragment.

### Verification Plan

Run each milestone exit checklist inside its dedicated worktree (`~/Knowledge/worktrees/prangri-<slug>`).

* **M0 Exit Checklist:**
  * `cargo xtask docs sync && cargo xtask docs check`
  * `cargo xtask plan check && cargo xtask agents check && cargo xtask changelog check`
  * `cargo xtask site check` (runs `pn-site check --repo .` with zero JS/WASM and zero broken links)
* **M1 Exit Checklist:**
  * `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings`
  * `cargo test -p pn-core -p pn-layout -p pn-sbc -p pn-render -p pn-widgets`
  * `cargo test -p pn-widgets --no-default-features` (verifies `0 B` SBC vector-tile baseline)
  * Targeted assertions (CUJ 1, 2, 4): `primitives_suite` verifies `EscPrecedence` step-1 block, `Alt+A` unblock, lazy `300 ms` `PointerDown`/`PointerUp`/`Key` cooldown + clock-regression re-anchor, `OverlayPaintToken` + `BAND2_RESERVED_OPS/CLIPS`, `is_char_boundary` IME validation, `DisplayListCellBackend` `0 B` tiles, `G13` 44-state slots `37..=52`, and `LayoutTree::compute_into`.
* **M2 Exit Checklist:**
  * `cargo test -p pn-widgets --test core_controls_suite`
  * `cargo test -p pn-web` (verifies CUJ 3: `AriaShadowPatch`, `inert` gated on `has_active_unminimized_safety_modal()`, `VER-SURF-67` CSP, `Canvas2dBackend::set_glyph_buffer`, non-latching Canvas2D routing)
  * `cargo check --target wasm32-unknown-unknown --no-default-features -p pn-web` (and `wasm32` feature slice of `pn-shell`)
* **M3A Exit Checklist:**
  * `cargo test --workspace`
  * `cargo test --manifest-path crates/pn-ffi/Cargo.toml` (standalone ABI build check)
  * `SRX_SN_BIN=<path/to/srx-sn> cargo test --manifest-path crates/pn-ffi/Cargo.toml --all-features` (verifies `0` Wave 3 `pn_widgets` parity mismatches after band migration)
* **M4 Exit Checklist:**
  * `cargo run --bin srx-gui -- showcase --verify` (verifies CUJ 5: two-tick `0 Hz` dormancy + Rust `const` golden hashes)
  * `cargo run --bin srx-gui -- gates --json` (`VER-SURF-68-component-catalog-showcase` passing)
  * `cargo run --bin srx-sbc -- workloads --json`
  * `cargo xtask gates check && cargo xtask abi check && cargo xtask docs check && cargo xtask plan check && cargo xtask changelog check && cargo xtask site check`
* **Git Worktree and Signing:**
  * Use repo-local identity `Sarvex ☠ Jatasra <sarvex.jatasra@gmail.com>` with SSH signing (`gpg.format=ssh`, `commit.gpgsign=true`). Never pass `--no-gpg-sign` or `--no-verify`.
