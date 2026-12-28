# Prangri M3B Demand-Driven Controls Addendum

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-28
* **References:** [Component Architecture](./component-architecture.md) | [ADR-0010](../adr/0010-component-architecture.md) | [Feature Freeze](../features/freeze.md)

## Overview

This addendum specifies ten demand-driven **`M3B`** controls and composites across Batch 1 and Batch 2 for `crates/pn-widgets`. Each widget reuses existing `pn-core` accessibility roles (`Region`, `Button`, `ListBox`, `Option`, `Status`), `A11yStateFlags`, and `WidgetAction` variants. No changes touch `pn-core`, `pn-ffi`, or `pn-web`.

All ten widgets enforce `#![forbid(unsafe_code)]`, zero third-party dependencies, zero internal timers (`0 Hz` dormancy), and fail-closed Band 2 sealing.

## Widget Specifications

### 1. `ToggleControl` (`controls::toggle`)

* **Sharbh / SBC use case:** Boolean toggles in ADE settings, safety filters, and SBC diagnostics.
* **Variants:** `ToggleKind::Checkbox` (`[x]` / `[ ]`) and `ToggleKind::Switch` (`[ON ]` / `[OFF]`). Disabled renders `[-]`.
* **Bounds:** `MAX_TOGGLE_LABEL_BYTES = 512` (sanitized with `strip_unsafe_ui_chars` and `scrub_k_inv_12`).
* **Input & focus:** `FocusChanged` updates focus; `Enter` or `Space` flips `checked` and returns `WidgetAction::Activated`. `PointerUp` inside bounds toggles when enabled.
* **ARIA:** `A11yRole::Button` with `PRESSED` (when checked), `DISABLED`, `FOCUSED`, and `INVALID`.
* **Band 2:** Emits only `Chrome` and `GlyphGrid` ops (`0` Band 2 ops).

### 2. `SelectControl` (`controls::select`)

* **Sharbh / SBC use case:** Single-choice dropdown for workspace modes, backends, and target profiles.
* **Bounds:** `MAX_SELECT_OPTIONS = 256`, `MAX_SELECT_LABEL_BYTES = 512`. Reuses `ActionItem`, `RovingFocus`, and `SurfaceMetrics`.
* **Input & focus:** Closed trigger opens on `Enter`, `Space`, `Down`, or `Up`. Open list navigates enabled options with `Down`, `Up`, `Home`, `End`, closes on `Escape`, and commits on `Enter` or `Space`. Losing focus closes the popup.
* **ARIA:** Trigger uses `A11yRole::Button` (`EXPANDED` when open and unsealed). Open popup emits `A11yRole::ListBox` and `A11yRole::Option` (`SELECTED`, `DISABLED`).
* **Band 2:** Zero Band 2 ops. When `ctx.is_safety_sealed()` is `true`, popup rendering suppresses fail-closed.

### 3. `TreeView` (`composites::tree_view`)

* **Sharbh / SBC use case:** File explorer, diagnostic hierarchy, and SBC subsystem tree.
* **Bounds:** `MAX_TREE_NODES = 4_096`, `MAX_TREE_DEPTH = 32`, `MAX_TREE_LABEL_BYTES = 512`.
* **Safety:** Iterative ancestor check prevents cycles and ignores invalid `parent_index >= idx` fail-closed. Search uses `pn_core::folded_contains`.
* **Input & focus:** `Down`, `Up`, `Home`, `End` move across visible enabled nodes. `Right` expands or enters a branch. `Left` collapses or jumps to parent. `Enter` or `Space` toggles a branch and returns `WidgetAction::Activated`.
* **Rendering:** Uses `VirtualViewport` to paint only visible rows (`O(visible)`). Indents cap at depth `6`. Markers use `[-]` (expanded), `[+]` (collapsed), and ` * ` (leaf).
* **ARIA:** `A11yRole::ListBox` container with visible `A11yRole::Option` nodes (`EXPANDED`, `SELECTED`, `DISABLED`).

### 4. `StatusToastBar` (`composites::status_toast`)

* **Sharbh / SBC use case:** Persistent status segments and transient build/gate notifications without timers.
* **Bounds:** `MAX_STATUS_SEGMENTS = 12`, `MAX_TOASTS = 8`, `MAX_TOAST_BYTES = 256`.
* **Eviction:** When full, `push_toast` evicts the oldest non-`Fail` toast first, else the oldest toast.
* **Tickless `0 Hz` expiry:** Uses caller-supplied monotonic `now_ms`. `prune_expired(now_ms)` handles clock regression safely. `next_deadline_ms()` returns `None` when idle.
* **Markers & ARIA:** Non-color markers `[INFO]`, `[OK]`, `[WARN]`, `[FAIL]`. Container and toasts emit `A11yRole::Status` (`Assertive` for `Fail`, `Polite` otherwise).
* **Band 2:** Zero Band 2 ops. When `ctx.is_safety_sealed()` is `true`, toast cards suppress fail-closed while the status bar stays visible.

### 5. `ThemeCvdPicker` (`composites::theme_picker`)

* **Sharbh / SBC use case:** Select only among the `24` `G13`-audited `ALL_THEMES` presets plus `cvd_safe`. No arbitrary color picker exists.
* **Input & focus:** `Down` / `Right` and `Up` / `Left` wrap through `ALL_THEMES`. `Home` / `End` jump to ends. `c`, `C`, `Space`, or `Enter` toggles `cvd_safe`.
* **Rendering:** Displays theme slug, `[HC|DARK|LIGHT]`, `[CVD:ON|OFF]`, and four swatch tiles (`bg_canvas`, `fg_primary`, `focus_ring`, `status_pass`).
* **ARIA:** `A11yRole::ListBox` container, active `A11yRole::Option` (`SELECTED`), and CVD toggle `A11yRole::Button` (`PRESSED` when enabled).

### 6. `ProgressMeter` (`controls::progress`)

* **Sharbh / SBC use case:** Determinate build progress, gate completion, and bounded sparkline trends without timers.
* **Bounds:** `MAX_PROGRESS_BPS = 10_000`, `MAX_SPARKLINE_SAMPLES = 32`, `MAX_PROGRESS_LABEL_BYTES = 256`.
* **Tickless `0 Hz`:** Purely determinate `0..=10_000` basis points plus an optional static status tag. Zero animations or timers.
* **Rendering & ARIA:** ASCII bar (`[####....] 62%`), filled `FillRect` track/bar, optional sparkline columns, and `A11yRole::Status` (`Polite`).

### 7. `BreadcrumbTrail` (`controls::breadcrumb`)

* **Sharbh / SBC use case:** Path hierarchy in ADE editor headers, explorer views, and compact SBC screens.
* **Bounds:** `MAX_BREADCRUMB_SEGMENTS = 16`, `MAX_BREADCRUMB_LABEL_BYTES = 128`.
* **Folding:** `format_folded(max_chars)` displays full paths when space allows, else folds middle segments to `first / ... / last`.
* **Input & ARIA:** `Left` / `Right` / `Home` / `End` skip disabled segments; `Enter` / `Space` emits `WidgetAction::Activated`. Emits `A11yRole::Region` plus `A11yRole::Button` segment nodes.

### 8. `AccordionGroup` (`composites::accordion`)

* **Sharbh / SBC use case:** Collapsible inspector groups, diagnostics panels, and SBC configuration sections.
* **Bounds:** `MAX_ACCORDION_SECTIONS = 32`, `MAX_ACCORDION_TEXT_BYTES = 512`.
* **Modes:** Supports both single-open and multi-open expansion (`allow_multiple`).
* **Input & ARIA:** `Down` / `Up` / `Home` / `End` skip disabled headers; `Enter` / `Space` toggles expansion. Markers use `[-]` (expanded or disabled) and `[+]` (collapsed). Emits `A11yRole::Region` plus `A11yRole::Button` (`EXPANDED`, `DISABLED`, `FOCUSED`).

### 9. `DataTable` (`composites::data_table`)

* **Sharbh / SBC use case:** Gate ledgers, benchmark tables, and SBC telemetry lists with virtualized scrolling.
* **Bounds:** `MAX_TABLE_COLUMNS = 16`, `MAX_TABLE_ROWS = 4_096`, `MAX_TABLE_CELL_BYTES = 128`.
* **Sorting & search:** Deterministic folded sort permutation preserves raw row indices. Search uses `pn_core::folded_contains`.
* **Rendering & ARIA:** Sticky header (`[^]` / `[v]` sort marker), `VirtualViewport` `O(visible)` body rows, and scrollbar. Emits `A11yRole::ListBox` plus visible `A11yRole::Option` rows (`SELECTED`, `DISABLED`).

### 10. `DialogSheet` (`composites::dialog_sheet`)

* **Sharbh / SBC use case:** Non-safety confirmations, preferences dialogs, and mobile bottom sheets (`DEG-MOB-SHEET`).
* **Bounds:** `MAX_DIALOG_TEXT_BYTES = 1_024`. Wraps sanitized `title`, `body`, and a horizontal `ButtonBar`.
* **Input & focus:** `Escape` closes the sheet; `Left` / `Right` / `Home` / `End` / `Enter` / `Space` delegate to `ButtonBar` and close on activation.
* **Band 2 fail-closed:** Emits `0` Band 2 ops. When `ctx.is_safety_sealed()` is `true`, all rendering and ARIA emission stop immediately.

## Six-Surface `DEG-*` Matrix

| Component | `Desktop` | `Web-Canvas` | `Web-ARIA` | `Mobile / Tablet` | `TV 10-foot` | `512 MiB SBC` |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `controls.toggle` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| `controls.select` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| `composites.tree_view` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| `composites.status_toast_bar` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| `composites.theme_cvd_picker` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| `controls.progress_meter` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| `controls.breadcrumb_trail` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| `composites.accordion_group` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| `composites.data_table` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| `composites.dialog_sheet` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |

## Verification Criteria

* Add `crates/pn-widgets/tests/m3b_controls_suite.rs` (Batch 1) and `crates/pn-widgets/tests/m3b_batch2_suite.rs` (Batch 2) covering keyboard navigation, disabled states, Band 2 seal suppression, `DEG-SHADOW-FLAT`, `0 Hz` idle rules, `VirtualViewport` virtualization, `0 B` SBC cell projection, and `scrub_k_inv_12` ARIA scrubbing.
* Expand `WIDGET_CATALOG` from `18` to `23` (Batch 1) and `28` (Batch 2) unique entries.
* Add showcase scenes `desktop-m3b-controls` and `desktop-m3b-batch2` in `crates/pn-shell/src/showcase.rs` with locked `const` FNV-1a hashes so `VER-SURF-68-component-catalog-showcase` verifies `28/28` entries.
* Pass `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo test -p pn-widgets --no-default-features`, and all `cargo xtask` checks including `site check`.
