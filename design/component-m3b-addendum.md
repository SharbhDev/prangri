# Prangri M3B Demand-Driven Controls Addendum

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-28
* **References:** [Component Architecture](./component-architecture.md) | [ADR-0010](../adr/0010-component-architecture.md) | [Feature Freeze](../features/freeze.md)

## Overview

This addendum specifies five demand-driven **`M3B`** controls and composites for `crates/pn-widgets`. Each widget reuses existing `pn-core` accessibility roles (`Button`, `ListBox`, `Option`, `Status`), `A11yStateFlags`, and `WidgetAction` variants. No changes touch `pn-core`, `pn-ffi`, or `pn-web`.

All five widgets enforce `#![forbid(unsafe_code)]`, zero third-party dependencies, zero internal timers (`0 Hz` dormancy), and fail-closed Band 2 sealing.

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

## Six-Surface `DEG-*` Matrix

| Component | `Desktop` | `Web-Canvas` | `Web-ARIA` | `Mobile / Tablet` | `TV 10-foot` | `512 MiB SBC` |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `controls.toggle` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| `controls.select` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| `composites.tree_view` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| `composites.status_toast_bar` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| `composites.theme_cvd_picker` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |

## Verification Criteria

* Add `crates/pn-widgets/tests/m3b_controls_suite.rs` covering keyboard navigation, disabled states, Band 2 seal suppression, `DEG-SHADOW-FLAT`, `0 Hz` toast expiry, clock regression, `TreeView` virtualization and depth clamp, `ThemeCvdPicker` `0 B` SBC cell projection, and `scrub_k_inv_12` ARIA scrubbing.
* Expand `WIDGET_CATALOG` from `18` to `23` unique entries.
* Add showcase scene `desktop-m3b-controls` in `crates/pn-shell/src/showcase.rs` with a locked `const` FNV-1a hash so `VER-SURF-68-component-catalog-showcase` verifies `23/23` entries.
* Pass `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo test -p pn-widgets --no-default-features`, and all `cargo xtask` checks including `site check`.
