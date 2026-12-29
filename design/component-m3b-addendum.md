# Prangri M3B Demand-Driven Controls Addendum

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-28
* **References:** [Component Architecture](./component-architecture.md) | [ADR-0010](../adr/0010-component-architecture.md) | [Feature Freeze](../features/freeze.md)

## Overview

This addendum specifies twenty-five demand-driven **`M3B`** controls and composites across Batches 1 to 5 for `crates/pn-widgets`. Each widget reuses existing `pn-core` accessibility roles (`Region`, `Button`, `ListBox`, `Option`, `Status`, `Slider`, `Terminal`, `TextInput`, `TabList`, `Tab`), `A11yStateFlags`, and `WidgetAction` variants. No changes touch `pn-core`, `pn-ffi`, or `pn-web`.

All twenty-five widgets enforce `#![forbid(unsafe_code)]`, zero third-party dependencies, zero internal timers (`0 Hz` dormancy), and fail-closed Band 2 sealing.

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

### 11. `NumericStepper` (`controls::stepper`)

* **Sharbh / SBC use case:** Bounded integer inputs for timeouts, retry limits, and SBC thresholds.
* **Bounds:** `MAX_STEPPER_LABEL_BYTES = 256`, `MAX_STEPPER_UNIT_BYTES = 32`. Inverted `min > max` swaps fail-closed; `step < 1` clamps to `1`.
* **Input & ARIA:** `Up`/`Right` and `Down`/`Left` step; `PageUp`/`PageDown` use `page_step`; `Home`/`End` jump to bounds; `Enter` emits `WidgetAction::Activated`. Respects `disabled` and `read_only`. Emits `A11yRole::Slider`.
* **Band 2:** Emits `0` Band 2 ops and keeps `0 Hz` idle dormancy.

### 12. `ChipGroup` (`controls::chips`)

* **Sharbh / SBC use case:** Selectable filter tags, status badges, and removable ADE scope chips.
* **Bounds:** `MAX_CHIPS = 64`, `MAX_CHIP_LABEL_BYTES = 128`. Supports `multi_select` and single-select modes.
* **Input & ARIA:** `Left`/`Right`/`Home`/`End` skip disabled chips; `Enter`/`Space` toggles; `Backspace` removes removable enabled chips. Emits `A11yRole::Region` plus `A11yRole::Button` nodes (`PRESSED`, `DISABLED`, `FOCUSED`).
* **Band 2:** Emits `0` Band 2 ops and keeps `0 Hz` idle dormancy.

### 13. `ContextMenu` (`composites::context_menu`)

* **Sharbh / SBC use case:** Flat non-cascading popup action menu anchored to a point.
* **Bounds:** `MAX_MENU_ITEMS = 64`, `MAX_MENU_TEXT_BYTES = 128`. Popup rect clamps strictly inside `bounds`.
* **Input & ARIA:** `Down`/`Up`/`Home`/`End` skip separators and disabled items; `Enter`/`Space` activates and closes; `Escape` or focus loss closes. Emits `A11yRole::ListBox` plus `A11yRole::Option` nodes.
* **Band 2 fail-closed:** Emits `0` Band 2 ops, honors `DEG-SHADOW-FLAT`, and suppresses when closed or when `ctx.is_safety_sealed()` is `true`.

### 14. `LogStreamViewer` (`composites::log_stream`)

* **Sharbh / SBC use case:** Structured build, gate, and SBC diagnostic log streams.
* **Bounds:** `MAX_LOG_ENTRIES = 10_000` (`VecDeque` ring), `MAX_LOG_MESSAGE_BYTES = 512`.
* **Filtering & scrolling:** Severity threshold (`Trace..=Error`) plus `folded_contains` filter query. Uses `VirtualViewport` `O(visible)` rendering and `follow_tail` auto-scroll that pauses on upward scroll and resumes on `End`.
* **Markers & ARIA:** Non-color tags `[TRC]`, `[INF]`, `[WRN]`, `[ERR]`. Emits `A11yRole::Terminal` (`Polite`).

### 15. `ShortcutHelpSheet` (`composites::shortcut_sheet`)

* **Sharbh / SBC use case:** Filterable keybinding reference sheet for ADE and kiosk users.
* **Bounds:** `MAX_SHORTCUT_ENTRIES = 128`, `MAX_SHORTCUT_TEXT_BYTES = 128`. Filters across category, chord, and description with `folded_contains`.
* **Input & ARIA:** `Escape` closes; `Up`/`Down`/`PageUp`/`PageDown`/`Home`/`End` scroll via `VirtualViewport`. Emits `A11yRole::Region` plus visible `A11yRole::Option` rows.
* **Band 2 fail-closed:** Emits `0` Band 2 ops, honors `DEG-SHADOW-FLAT`, and suppresses when closed or when `ctx.is_safety_sealed()` is `true`.

### 16. `RangeSlider` (`controls::slider`)

* **Sharbh / SBC use case:** Single-value or dual-thumb range selection across bounded integer domains.
* **Bounds:** `MAX_SLIDER_LABEL_BYTES = 256`, `MAX_SLIDER_UNIT_BYTES = 32`. Inverted `min > max` and `low > high` normalize fail-closed; track ratio uses `i128` spans.
* **Input & ARIA:** `Left`/`Right`/`Up`/`Down` step; `PageUp`/`PageDown` use `page_step`; `Home`/`End` clamp to active thumb bounds; `Space` switches thumbs in range mode; `Enter` activates. Emits `A11yRole::Slider`.
* **Band 2:** Emits `0` Band 2 ops and keeps `0 Hz` idle dormancy.

### 17. `RadioGroup` (`controls::radio_group`)

* **Sharbh / SBC use case:** Mutually exclusive mode or target selection in vertical or horizontal layout.
* **Bounds:** `MAX_RADIO_OPTIONS = 32`, `MAX_RADIO_LABEL_BYTES = 256`. Non-color markers use `(o)`, `( )`, and `(-)`.
* **Input & ARIA:** `Up`/`Down`/`Left`/`Right`/`Home`/`End` skip disabled options; `Enter`/`Space` selects. Emits `A11yRole::ListBox` plus `A11yRole::Option` (`SELECTED`, `DISABLED`, `FOCUSED`).
* **Band 2:** Emits `0` Band 2 ops and keeps `0 Hz` idle dormancy.

### 18. `PaginationBar` (`controls::pagination`)

* **Sharbh / SBC use case:** Compact and wide page navigation for ledgers, search results, and telemetry views.
* **Bounds:** `MAX_PAGINATION_LABEL_BYTES = 128`, `MAX_PAGINATION_PAGES = 1_000_000`.
* **Input & ARIA:** `Left`/`Right` step by `1`; `PageDown`/`PageUp` step by `5`; `Home`/`End` jump to ends; `Enter`/`Space` activates. Emits `A11yRole::Region` plus `Prev`/`Next` `A11yRole::Button` nodes (`DISABLED` at bounds).
* **Band 2:** Emits `0` Band 2 ops and keeps `0 Hz` idle dormancy.

### 19. `PropertyInspector` (`composites::property_inspector`)

* **Sharbh / SBC use case:** Virtualized section/key/value inspector for ADE settings and SBC diagnostics.
* **Bounds:** `MAX_INSPECTOR_ROWS = 512`, `MAX_INSPECTOR_TEXT_BYTES = 256`. Filters with `folded_contains` across section, key, and value; tracks `filtered_count` in O(1) on `push_entry`.
* **Input & ARIA:** `Up`/`Down`/`PageUp`/`PageDown`/`Home`/`End` move active row inside `VirtualViewport`; `Enter`/`Space` activates editable (`[ED]`) rows and skips `[RO]` rows. Emits `A11yRole::ListBox` plus visible `A11yRole::Option` nodes.
* **Band 2:** Emits `0` Band 2 ops and keeps `0 Hz` idle dormancy.

### 20. `AlertBanner` (`composites::alert_banner`)

* **Sharbh / SBC use case:** Persistent inline alert bar with severity stripe, optional action, and optional `Escape` dismiss.
* **Bounds:** `MAX_ALERT_TEXT_BYTES = 512`. Reuses `ToastSeverity` and drops empty sanitized action labels.
* **Input & ARIA:** `Escape` dismisses when `dismissible`; `Enter`/`Space` activates optional action. Emits `A11yRole::Status` (`Assertive` for `Fail`, `Polite` otherwise).
* **Band 2:** Emits `0` Band 2 ops and keeps `0 Hz` idle dormancy.

### 21. `TextArea` (`controls::text_area`)

* **Sharbh / SBC use case:** Multi-line form input for commit messages, notes, and prompt drafts.
* **Bounds:** `MAX_TEXT_AREA_LINES = 512`, `MAX_TEXT_AREA_LINE_BYTES = 512`, `MAX_TEXT_AREA_TOTAL_BYTES = 16_384`.
* **Input & ARIA:** Arrow/Page/Home/End navigation inside `VirtualViewport`; `Enter` splits lines; `Backspace` deletes or merges; respects `disabled` and `read_only`. Emits `A11yRole::TextInput`.
* **Band 2:** Emits `0` Band 2 ops and keeps `0 Hz` idle dormancy.

### 22. `Combobox` (`controls::combobox`)

* **Sharbh / SBC use case:** Searchable dropdown selector with Unicode-folded filtering.
* **Bounds:** `MAX_COMBOBOX_OPTIONS = 256`, `MAX_COMBOBOX_QUERY_BYTES = 128`. Reuses `ActionItem`.
* **Input & ARIA:** Typing filters via `folded_contains` and opens the list; `Down`/`Up`/`Home`/`End` skip disabled matches; `Enter` commits and closes; `Escape` or focus loss closes. Emits `A11yRole::ListBox` plus visible `A11yRole::Option` nodes.
* **Band 2 fail-closed:** Emits `0` Band 2 ops, honors `DEG-SHADOW-FLAT`, and suppresses popup rendering when sealed.

### 23. `SegmentedControl` (`controls::segmented`)

* **Sharbh / SBC use case:** Compact horizontal mode switcher for views, filters, and presets.
* **Bounds:** `MAX_SEGMENTS = 12`, `MAX_SEGMENT_LABEL_BYTES = 64`. Non-color markers use `[*label*]`, `label`, and `[-] label`.
* **Input & ARIA:** `Left`/`Right`/`Home`/`End` skip disabled segments; `Enter`/`Space` selects. Emits `A11yRole::TabList` plus child `A11yRole::Tab` nodes (`SELECTED`, `DISABLED`, `FOCUSED`).
* **Band 2:** Emits `0` Band 2 ops and keeps `0 Hz` idle dormancy.

### 24. `TooltipPopover` (`composites::tooltip`)

* **Sharbh / SBC use case:** Anchored non-blocking contextual help card clamped inside viewport bounds.
* **Bounds:** `MAX_TOOLTIP_BYTES = 512`. `popover_rect` handles `u32::MAX` bounds without overflow.
* **Input & ARIA:** `Escape` or focus loss closes. Emits `A11yRole::Status` (`Polite`).
* **Band 2 fail-closed:** Emits `0` Band 2 ops, honors `DEG-SHADOW-FLAT`, and suppresses when closed or sealed.

### 25. `KpiStatCard` (`composites::stat_card`)

* **Sharbh / SBC use case:** Compact telemetry summary card with trend delta and clipped sparkline.
* **Bounds:** `MAX_STAT_TEXT_BYTES = 128`, `MAX_STAT_SAMPLES = 24`. Reuses `ToastSeverity` and clamps deltas to `-100_000..=100_000` bps.
* **Rendering & ARIA:** Top severity stripe, non-color `[+x.y%]`/`[-x.y%]`/`[ 0.0%]` delta tag, clipped sparkline bars, and `A11yRole::Status` (`Polite`).

### 26. `SplitDivider` (`controls::split_divider`)

* **Sharbh / SBC use case:** Interactive keyboard and pointer divider wrapping `SplitRatioKernel`.
* **Bounds:** `MAX_SPLITTER_LABEL_BYTES = 128`, `DEFAULT_SPLITTER_STEP_BP = 500`, `MIN_SPLITTER_STEP_BP = 50`, `MAX_SPLITTER_STEP_BP = 2_500`.
* **Input & ARIA:** Arrow keys adjust ratio along the split axis; `Home`/`End` jump to bounds; pointer drags preview and commit on release or revert on `Escape`. Emits `A11yRole::Splitter` (`FOCUSED`, `DISABLED`).

### 27. `TabPanelContainer` (`composites::tab_panel`)

* **Sharbh / SBC use case:** Accessible tab strip paired with a virtualized line-oriented panel body.
* **Bounds:** `MAX_TAB_PANELS = 16`, `MAX_PANEL_LINES = 512`, `MAX_PANEL_LINE_BYTES = 256`. Reuses `TabItem` and `VirtualViewport`.
* **Input & ARIA:** `Left`/`Right`/`Home`/`End` skip disabled tabs; `Up`/`Down`/`PageUp`/`PageDown` and `Wheel` scroll body lines. Emits `A11yRole::TabPanel`, `A11yRole::TabList`, and `A11yRole::Tab`.

### 28. `StepperWizard` (`composites::wizard`)

* **Sharbh / SBC use case:** Multi-step workflow indicator for onboarding, migrations, and airgap ceremonies.
* **Bounds:** `MAX_WIZARD_STEPS = 16`, `MAX_WIZARD_TEXT_BYTES = 160`. Non-color markers use `[ ]`, `[*]`, `[v]`, `[!]`, and `[-]`.
* **Input & ARIA:** Arrows, `Home`/`End`, and pointer clicks skip disabled steps; `Enter`/`Space` activates. Emits `A11yRole::Region` plus child `A11yRole::Option` nodes (`SELECTED`, `DISABLED`, `INVALID`).

### 29. `SearchFilterBar` (`composites::search_bar`)

* **Sharbh / SBC use case:** Composable query input with case/word toggles and wrapped match stepping.
* **Bounds:** `MAX_SEARCH_QUERY_BYTES = 256`, `MAX_SEARCH_PLACEHOLDER_BYTES = 128`. Reuses `TextEditPrimitive`.
* **Input & ARIA:** `Enter`/`Down` step forward; `Up` steps back; `Ctrl+I` and `Ctrl+W` toggle flags; `Escape` clears or dismisses. Emits `A11yRole::Region`, `A11yRole::TextInput`, and `A11yRole::Status` (`Polite`).

### 30. `EmptyStateCard` (`composites::empty_state`)

* **Sharbh / SBC use case:** Structured zero-data, offline, or error card with optional primary CTA button.
* **Bounds:** `MAX_EMPTY_STATE_TEXT_BYTES = 256`. Reuses `ToastSeverity` tags (`[i]`, `[v]`, `[!]`, `[X]`).
* **Rendering & ARIA:** Honors `DEG-SHADOW-FLAT`, emits `0` Band 2 ops, and emits `A11yRole::Region` plus optional `A11yRole::Button`.

### 31. `CalendarGrid` (`controls::calendar`)

* **Sharbh / SBC use case:** Pure-integer Gregorian month calendar picker with leap-year rules and bounds.
* **Bounds:** `MIN_CALENDAR_YEAR = 1970`, `MAX_CALENDAR_YEAR = 2100`, `MAX_CALENDAR_LABEL_BYTES = 128`. Uses Sakamoto weekday math.
* **Input & ARIA:** Arrows move day/week, `PageUp`/`PageDown` move month, `Home`/`End` jump edges, `Enter`/`Space` selects. Emits `A11yRole::ListBox` plus active `A11yRole::Option`.

### 32. `ColorSwatchPicker` (`controls::color_swatch`)

* **Sharbh / SBC use case:** CVD-safe 2D color swatch selector with non-color `#RRGGBB` labels.
* **Bounds:** `MAX_COLOR_SWATCHES = 32`, `MAX_SWATCH_COLUMNS = 8`, `MAX_SWATCH_LABEL_BYTES = 48`.
* **Input & ARIA:** 2D arrows and `Home`/`End` skip disabled swatches; `Enter`/`Space` selects. Emits `A11yRole::ListBox` plus child `A11yRole::Option` nodes.

### 33. `DrawerSheet` (`composites::drawer_sheet`)

* **Sharbh / SBC use case:** Non-modal edge-docked sheet (`Left`, `Right`, `Bottom`) with scrollable body lines.
* **Bounds:** `MAX_DRAWER_LINES = 256`, `MAX_DRAWER_TEXT_BYTES = 256`. `sheet_rect` clamps `u32::MAX` bounds safely.
* **Band 2 fail-closed:** Emits `0` Band 2 ops, honors `DEG-SHADOW-FLAT`, and suppresses ops and ARIA when closed or sealed.

### 34. `TerminalPane` (`composites::terminal_pane`)

* **Sharbh / SBC use case:** Virtualized ring-buffered scrollback pane with `[TAIL]`/`[HOLD]` status.
* **Bounds:** `MAX_TERMINAL_LINES = 2_048`, `MAX_TERMINAL_LINE_BYTES = 512`. Non-color prefixes use `"  "`, `"$ "`, and `"! "`.
* **Input & ARIA:** `Up`/`PageUp`/`Home` pause tail-follow; `End` resumes tail-follow. Emits `A11yRole::Terminal` (`Polite`).

### 35. `KanbanBoard` (`composites::kanban`)

* **Sharbh / SBC use case:** Multi-column task board with keyboard card transfer and priority badges.
* **Bounds:** `MAX_KANBAN_COLUMNS = 8`, `MAX_KANBAN_CARDS = 64`, `MAX_KANBAN_TEXT_BYTES = 128`. Badges use `[P0]`..`[P3]`.
* **Input & ARIA:** Arrows navigate columns and cards; `Ctrl+Left`/`Ctrl+Right` move enabled cards. Emits `A11yRole::Region`, `A11yRole::ListBox`, and `A11yRole::Option`.

### 36. `TimeInput` (`controls::time_input`)

* **Sharbh / SBC use case:** Segment-editable 12-hour or 24-hour wall-clock time picker.
* **Bounds:** `MAX_TIME_LABEL_BYTES = 128`. `TimeValue::new` clamps hours to `0..=23` and minutes/seconds to `0..=59`.
* **Input & ARIA:** `Left`/`Right` change segment, `Up`/`Down` wrap values, `Home`/`End` jump edges. Emits `A11yRole::Slider`.

### 37. `RatingControl` (`controls::rating`)

* **Sharbh / SBC use case:** Bounded integer score selector with ASCII star markers.
* **Bounds:** `MAX_RATING_STARS = 10`, `MAX_RATING_LABEL_BYTES = 128`. Non-color markers use `[*]`, `[ ]`, and `[-]`.
* **Input & ARIA:** Arrows, digits `0..=9`, `Home`/`End` adjust value; read-only blocks edits. Emits `A11yRole::Slider` (`READ_ONLY`, `DISABLED`).

### 38. `HotkeyRecorder` (`controls::hotkey_recorder`)

* **Sharbh / SBC use case:** Interactive keyboard shortcut capture control for keymap editors.
* **Bounds:** `MAX_HOTKEY_LABEL_BYTES = 64`. Formats chords such as `Ctrl+Shift+P`, `[Press key...]`, and `[Unbound]`.
* **Input & ARIA:** `Enter`/`Space` start capture, `Escape` cancels, `Backspace` clears idle binding. Emits `A11yRole::TextInput`.

### 39. `NotificationCenter` (`composites::notification_center`)

* **Sharbh / SBC use case:** Ring-buffered inbox with O(1) unread counter and unread-only filter.
* **Bounds:** `MAX_NOTIFICATIONS = 128`, `MAX_NOTIFICATION_TEXT_BYTES = 160`. Reuses `VirtualViewport` and `ToastSeverity`.
* **Input & ARIA:** `Ctrl+U` toggles unread filter, `Enter`/`Space` marks read, `Backspace` dismisses. Emits `A11yRole::ListBox` and `A11yRole::Option`.

### 40. `MetricBarChart` (`composites::bar_chart`)

* **Sharbh / SBC use case:** Overflow-safe horizontal bar chart using integer `u128` ratio scaling.
* **Bounds:** `MAX_CHART_BARS = 32`, `MAX_CHART_LABEL_BYTES = 64`. Zero `max_value` fails closed to `1`.
* **Input & ARIA:** Arrows and `Home`/`End` move active bar; `Enter`/`Space` activates. Emits `A11yRole::Region` and `A11yRole::Option`.

### 41. `PinCodeInput` (`controls::pin_code`)

* **Sharbh / SBC use case:** Fixed-length OTP/PIN verification entry with masking for secrets.
* **Bounds:** `MIN_PIN_CELLS = 4`, `MAX_PIN_CELLS = 8`, `MAX_PIN_LABEL_BYTES = 128`.
* **Input & ARIA:** Digits (or alphanumeric uppercased) fill and advance cursor; `Backspace` clears; `Enter` submits when complete. Emits `A11yRole::TextInput` (`INVALID`, `DISABLED`).

### 42. `AvatarBadge` (`controls::avatar_badge`)

* **Sharbh / SBC use case:** Compact initials avatar with non-color presence status tags.
* **Bounds:** `MAX_AVATAR_NAME_BYTES = 96`, `MAX_AVATAR_ROLE_BYTES = 64`. Tags use `[ON]`, `[BY]`, `[AW]`, and `[OF]`.
* **Input & ARIA:** Interactive badges activate on `Enter`/`Space`. Emits `A11yRole::Button` when interactive, else `A11yRole::Status`.

### 43. `SkeletonPlaceholder` (`controls::skeleton`)

* **Sharbh / SBC use case:** Deterministic non-animated loading skeleton (`0` timers, `0 Hz`).
* **Bounds:** `MAX_SKELETON_ROWS = 12`, `MAX_SKELETON_LABEL_BYTES = 128`. Variants: `Lines`, `Card`, `TableRows`, `MediaRow`.
* **Rendering & ARIA:** Emits zero ops and zero ARIA when inactive; emits `[LOADING]` and `A11yRole::Status` (`Polite`) when active.

### 44. `MarkdownViewer` (`composites::markdown_viewer`)

* **Sharbh / SBC use case:** Virtualized pure-Rust document viewer for release notes and READMEs.
* **Bounds:** `MAX_MARKDOWN_LINES = 1_024`, `MAX_MARKDOWN_LINE_BYTES = 256`. Reuses `VirtualViewport`.
* **Input & ARIA:** Arrows, `PageUp`/`PageDown`, `Home`/`End`, and `Wheel` scroll lines. Emits `A11yRole::Region` (`READ_ONLY`).

### 45. `FileDropZone` (`composites::file_drop_zone`)

* **Sharbh / SBC use case:** Safe attachment queue rejecting path traversal, control chars, and disallowed extensions.
* **Bounds:** `MAX_DROP_FILES = 32`, `MAX_DROP_EXTENSIONS = 16`, `MAX_DROP_NAME_BYTES = 128`.
* **Input & ARIA:** Arrows navigate, `Backspace` removes active entry, `Enter`/`Space` activates. Emits `A11yRole::Region` and `A11yRole::Option` via `synthetic_aria_child_id`.

### 46. `MeterGauge` (`controls::meter_gauge`)

* **Sharbh / SBC use case:** Threshold-aware signed integer gauge for CPU, memory, voltage, and quota telemetry.
* **Bounds:** `MAX_METER_LABEL_BYTES = 96`, `MAX_METER_UNIT_BYTES = 16`. Uses `i64::abs_diff` and `u128` ratio scaling.
* **Rendering & ARIA:** Emits `[OK]`, `[WRN]`, and `[CRIT]` tags with `A11yRole::Status` (`0` Band 2 ops, `0 Hz`).

### 47. `TagInput` (`controls::tag_input`)

* **Sharbh / SBC use case:** Deduplicated multi-tag chip entry reusing `TextEditPrimitive`.
* **Bounds:** `MAX_TAG_ITEMS = 24`, `MAX_TAG_BYTES = 48`, `MAX_TAG_LABEL_BYTES = 128`.
* **Input & ARIA:** `,` and `Enter` commit; `Backspace` edits draft or removes last tag. Emits `A11yRole::TextInput` and `A11yRole::Option`.

### 48. `CollapsibleSection` (`controls::collapsible`)

* **Sharbh / SBC use case:** Single-section expandable disclosure panel for compact inspector drawers.
* **Bounds:** `MAX_COLLAPSIBLE_LINES = 64`, `MAX_COLLAPSIBLE_TEXT_BYTES = 256`.
* **Input & ARIA:** `Enter`, `Space`, `Left`, and `Right` toggle state. Emits `A11yRole::Button` with `EXPANDED`.

### 49. `CommandBar` (`composites::command_bar`)

* **Sharbh / SBC use case:** Horizontal action toolbar with toggle buttons, separators, and `(+N)` overflow.
* **Bounds:** `MAX_COMMAND_BAR_ITEMS = 24`, `MAX_COMMAND_LABEL_BYTES = 48`.
* **Input & ARIA:** `Left`/`Right`/`Home`/`End` skip separators and disabled items. Emits `A11yRole::Region` and `A11yRole::Button` (`PRESSED`).

### 50. `TimelineFeed` (`composites::timeline_feed`)

* **Sharbh / SBC use case:** Chronological event stream with O(1) `VecDeque` ring eviction and `VirtualViewport`.
* **Bounds:** `MAX_TIMELINE_EVENTS = 256`, `MAX_TIMELINE_TEXT_BYTES = 160`.
* **Input & ARIA:** `Up`/`Down`/`Home`/`End` and `Wheel` navigate rows. Emits `A11yRole::ListBox` and `A11yRole::Option`.

### 51. `DualRangeSlider` (`controls::dual_range_slider`)

* **Sharbh / SBC use case:** Two-thumb signed integer interval selector for latency, budget, and thermal bounds.
* **Bounds:** `MAX_DUAL_SLIDER_LABEL_BYTES = 96`, `MAX_DUAL_SLIDER_UNIT_BYTES = 16`. Uses `i64::abs_diff` and `u128` scaling.
* **Input & ARIA:** `Tab`/`Up`/`Down` switch thumbs; `Left`/`Right`/`PageUp`/`PageDown`/`Home`/`End` adjust. Emits `A11yRole::Slider` root and two children.

### 52. `CopyableCodeChip` (`controls::copyable_chip`)

* **Sharbh / SBC use case:** Monospace copyable command/token chip with optional secret masking.
* **Bounds:** `MAX_COPY_LABEL_BYTES = 64`, `MAX_COPY_VALUE_BYTES = 256`.
* **Input & ARIA:** `Enter`/`Space` copy; `R` toggles visual reveal when masked. Emits `A11yRole::Button` (`PRESSED`) with masked/scrubbed ARIA text.

### 53. `LinkButton` (`controls::link_button`)

* **Sharbh / SBC use case:** Underlined navigation link with fail-closed URL scheme validation.
* **Bounds:** `MAX_LINK_LABEL_BYTES = 96`, `MAX_LINK_HREF_BYTES = 256`. Allows only `https://`, `http://`, `/`, and `#`.
* **Input & ARIA:** Invalid URLs render `[BLOCKED]` and stay disabled. Emits `A11yRole::Button` (`DISABLED` when invalid).

### 54. `TransferList` (`composites::transfer_list`)

* **Sharbh / SBC use case:** Two-column shuttle selector for feature flags, permissions, and plugin sets.
* **Bounds:** `MAX_TRANSFER_ITEMS = 64`, `MAX_TRANSFER_LABEL_BYTES = 64`. Deduplicates items by ID.
* **Input & ARIA:** `Left`/`Right` switch columns; `Enter`/`Space` or `Ctrl+Left`/`Ctrl+Right` transfer. Emits `A11yRole::ListBox` and `A11yRole::Option`.

### 55. `JsonTreeInspector` (`composites::json_inspector`)

* **Sharbh / SBC use case:** Read-only virtualized viewer for JSON/TOML payloads with cycle-safe expansion.
* **Bounds:** `MAX_JSON_NODES = 512`, `MAX_JSON_DEPTH = 16`, `MAX_JSON_TEXT_BYTES = 160`.
* **Input & ARIA:** Arrows/`Home`/`End` and `Wheel` navigate; `Left`/`Right`/`Enter` expand or collapse. Emits `A11yRole::ListBox` (`READ_ONLY`) and `A11yRole::Option`.

### 56. `RadialGaugeStrip` (`controls::radial_gauge`)

* **Sharbh / SBC use case:** Horizontal strip of percentage-bar metric gauges for ecosystem and runtime dashboards.
* **Bounds:** `MAX_GAUGE_METRICS = 8`, `MAX_GAUGE_TEXT_BYTES = 64`. Clamps percentages to `0..=100`.
* **Input & ARIA:** Static display with `0 Hz` idle. Emits `A11yRole::Region` and `A11yRole::Status`.

### 57. `ComparisonMatrix` (`composites::comparison_matrix`)

* **Sharbh / SBC use case:** Three-mode side-by-side comparison matrix (`Split` / `Baseline` / `Native`) with optional evidence toggle.
* **Bounds:** `MAX_COMPARE_ROWS = 16`, `MAX_COMPARE_TEXT_BYTES = 96`.
* **Input & ARIA:** `Left`/`Right` or `1`/`2`/`3` switch mode; `Enter`/`Space` toggle evidence. Emits `A11yRole::Region` and child nodes.

### 58. `BentoGrid` (`composites::bento_grid`)

* **Sharbh / SBC use case:** Twelve-column spotlight card grid with normalized spans and safe href checks.
* **Bounds:** `MAX_BENTO_CARDS = 12`, `MAX_BENTO_TEXT_BYTES = 160`. Validates `href` with `validate_safe_href`.
* **Input & ARIA:** Arrows/`Home`/`End` move focus; `Enter`/`Space` activate. Emits `A11yRole::Region` and `A11yRole::Button`.

### 59. `PipelineFlowDiagram` (`composites::pipeline_flow`)

* **Sharbh / SBC use case:** Horizontal multi-stage pipeline diagram with connector hairlines.
* **Bounds:** `MAX_PIPELINE_STAGES = 6`, `MAX_STAGE_TEXT_BYTES = 64`.
* **Input & ARIA:** `Left`/`Right`/`Home`/`End` navigate stages; `Enter`/`Space` activate. Emits `A11yRole::Region` and `A11yRole::Option`.

### 60. `IslandCtaCard` (`composites::island_cta`)

* **Sharbh / SBC use case:** Framed launch call-to-action card with pill badges and scheme-validated targets.
* **Bounds:** `MAX_CTA_BADGES = 6`, `MAX_CTA_TEXT_BYTES = 200`. Invalid schemes stay disabled.
* **Input & ARIA:** `Tab`/`Left`/`Right` switch actions; `Enter`/`Space` activate valid targets. Emits `A11yRole::Region` and `A11yRole::Button`.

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
| `controls.numeric_stepper` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| `controls.chip_group` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| `composites.context_menu` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| `composites.log_stream_viewer` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| `composites.shortcut_help_sheet` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| `controls.range_slider` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| `controls.radio_group` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| `controls.pagination_bar` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| `composites.property_inspector` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| `composites.alert_banner` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| `controls.text_area` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| `controls.combobox` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| `controls.segmented_control` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| `composites.tooltip_popover` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| `composites.kpi_stat_card` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| `controls.split_divider` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| `composites.tab_panel` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| `composites.stepper_wizard` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| `composites.search_filter_bar` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| `composites.empty_state_card` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| `controls.calendar_grid` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| `controls.color_swatch_picker` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| `composites.drawer_sheet` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| `composites.terminal_pane` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| `composites.kanban_board` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| `controls.time_input` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| `controls.rating_control` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| `controls.hotkey_recorder` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| `composites.notification_center` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| `composites.metric_bar_chart` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| `controls.pin_code_input` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| `controls.avatar_badge` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| `controls.skeleton_placeholder` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| `composites.markdown_viewer` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| `composites.file_drop_zone` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| `controls.meter_gauge` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| `controls.tag_input` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| `controls.collapsible_section` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| `composites.command_bar` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| `composites.timeline_feed` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| `controls.dual_range_slider` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| `controls.copyable_code_chip` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| `controls.link_button` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| `composites.transfer_list` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| `composites.json_tree_inspector` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| `controls.radial_gauge_strip` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `ReadOnly` | `DEG-SBC-QUANT` |
| `composites.comparison_matrix` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| `composites.bento_grid` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| `composites.pipeline_flow_diagram` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |
| `composites.island_cta_card` | `Full` | `Full` | `DEG-WEB-ARIA` | `DEG-MOB-SHEET` | `DEG-TV-DPAD` | `DEG-SBC-QUANT` |

## Verification Criteria

* Add `m3b_controls_suite.rs` (Batch 1), `m3b_batch2_suite.rs` (Batch 2), `m3b_batch3_suite.rs` (Batch 3), `m3b_batch4_suite.rs` (Batch 4), `m3b_batch5_suite.rs` (Batch 5), `m3b_batch6_suite.rs` (Batch 6), `m3b_batch7_suite.rs` (Batch 7), `m3b_batch8_suite.rs` (Batch 8), `m3b_batch9_suite.rs` (Batch 9), `m3b_batch10_suite.rs` (Batch 10), `m3b_batch11_suite.rs` (Batch 11), and `m3b_batch12_suite.rs` (Batch 12) under `crates/pn-widgets/tests/`. Cover keyboard navigation, disabled states, Band 2 seal suppression, `DEG-SHADOW-FLAT`, `0 Hz` idle rules, `VirtualViewport` virtualization, `0 B` SBC cell projection, and `scrub_k_inv_12` ARIA scrubbing.
* Expand `WIDGET_CATALOG` from `18` to `23` (Batch 1), `28` (Batch 2), `33` (Batch 3), `38` (Batch 4), `43` (Batch 5), `48` (Batch 6), `53` (Batch 7), `58` (Batch 8), `63` (Batch 9), `68` (Batch 10), `73` (Batch 11), and `78` (Batch 12) unique entries.
* Add showcase scenes `desktop-m3b-controls`, `desktop-m3b-batch2`, `desktop-m3b-batch3`, `desktop-m3b-batch4`, `desktop-m3b-batch5`, `desktop-m3b-batch6`, `desktop-m3b-batch7`, `desktop-m3b-batch8`, `desktop-m3b-batch9`, `desktop-m3b-batch10`, `desktop-m3b-batch11`, and `desktop-m3b-batch12` in `crates/pn-shell/src/showcase.rs` with locked `const` FNV-1a hashes so `VER-SURF-68-component-catalog-showcase` verifies `78/78` entries.
* Pass `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo test -p pn-widgets --no-default-features`, `pn-kit`, `pn-ffi` `steady_state_zero_alloc`, and all `cargo xtask` checks including `site check`.
