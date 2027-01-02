//! Pure-Rust Prangri retained ADE widget primitives: virtual viewport, code editor,
//! unified diff viewer, command palette, sealed `SafetyCapsuleCard`, plan checklist,
//! ambient usage badge, and TV tile wallboard.

#![forbid(unsafe_code)]

use pn_core::{MAX_A11Y_LABEL_BYTES, is_unsafe_ui_char, sanitize_bounded_ui_text};

pub mod catalog;
pub mod composites;
pub mod controls;
pub mod diff;
pub mod editor;
pub mod fidelity;
pub(crate) mod kit_paint;
pub mod palette;
pub mod plan;
pub mod primitives;
pub mod safety;
pub mod shadcn_map;
pub mod thread;
pub mod usage;

pub use catalog::{ShulniTier, WIDGET_CATALOG, WidgetSpec};
pub use composites::{
    ASSURANCE_CARD_SCHEMA_VER, ASSURANCE_V1_CAP_BIT, AccordionGroup, AccordionSection, AlertBanner,
    AlertDialog, AppSidebar, AssuranceBannerColors, AssuranceBannerTone, AssuranceBannerViewModel,
    AssuranceCardError, AssuranceCardExtV1, AssuranceTrustRank, AttachmentCard, BentoCard,
    BentoGrid, CarouselPager, ChartBar, ChatBubble, ChatMarker, ChatMessage, CodeBlockPane,
    CommandBar, CommandBarItem, CommandBarItemKind, ComparisonMatrix, ComparisonMode,
    ComparisonRow, ContentCard, ContextMenu, CtaBadge, DataTable, DatePickerField, DialogSheet,
    DrawerEdge, DrawerSheet, DropRejectReason, DropdownMenu, DroppedFile, EXT_TAG_ASSURANCE_CARD,
    EmptyStateCard, FileDropZone, HoverCard, IslandCtaCard, JsonTreeInspector, JsonTreeNode,
    JsonValueKind, KanbanBoard, KanbanCard, KanbanColumn, KanbanPriority, KpiStatCard, ListItemRow,
    LogEntry, LogLevel, LogStreamViewer, MAX_ACCORDION_SECTIONS, MAX_ACCORDION_TEXT_BYTES,
    MAX_ALERT_TEXT_BYTES, MAX_ASSURANCE_CARD_EXT_BYTES, MAX_BENTO_CARDS, MAX_BENTO_TEXT_BYTES,
    MAX_CHART_BARS, MAX_CHART_LABEL_BYTES, MAX_COMMAND_BAR_ITEMS, MAX_COMMAND_LABEL_BYTES,
    MAX_COMPARE_ROWS, MAX_COMPARE_TEXT_BYTES, MAX_CTA_BADGES, MAX_CTA_TEXT_BYTES,
    MAX_DIALOG_TEXT_BYTES, MAX_DRAWER_LINES, MAX_DRAWER_TEXT_BYTES, MAX_DROP_EXTENSIONS,
    MAX_DROP_FILES, MAX_DROP_NAME_BYTES, MAX_EMPTY_STATE_TEXT_BYTES, MAX_INSPECTOR_ROWS,
    MAX_INSPECTOR_TEXT_BYTES, MAX_JSON_DEPTH, MAX_JSON_NODES, MAX_JSON_TEXT_BYTES,
    MAX_KANBAN_CARDS, MAX_KANBAN_COLUMNS, MAX_KANBAN_TEXT_BYTES, MAX_KIT_CHAT_BYTES,
    MAX_KIT_CHAT_ITEMS, MAX_KIT_CHROME_BYTES, MAX_KIT_MENU_ITEMS, MAX_KIT_NAV_BYTES,
    MAX_KIT_NAV_ITEMS, MAX_LOG_ENTRIES, MAX_LOG_MESSAGE_BYTES, MAX_MARKDOWN_LINE_BYTES,
    MAX_MARKDOWN_LINES, MAX_MENU_ITEMS, MAX_MENU_TEXT_BYTES, MAX_NOTIFICATION_TEXT_BYTES,
    MAX_NOTIFICATIONS, MAX_PANEL_LINE_BYTES, MAX_PANEL_LINES, MAX_PIPELINE_STAGES,
    MAX_SEARCH_PLACEHOLDER_BYTES, MAX_SEARCH_QUERY_BYTES, MAX_SHORTCUT_ENTRIES,
    MAX_SHORTCUT_TEXT_BYTES, MAX_SPLIT_TABS, MAX_STAGE_TEXT_BYTES, MAX_STAT_SAMPLES,
    MAX_STAT_TEXT_BYTES, MAX_STATUS_SEGMENTS, MAX_TAB_LABEL_BYTES, MAX_TAB_PANELS,
    MAX_TABLE_CELL_BYTES, MAX_TABLE_COLUMNS, MAX_TABLE_ROWS, MAX_TAINT_ORIGIN_LABEL_BYTES,
    MAX_TERMINAL_LINE_BYTES, MAX_TERMINAL_LINES, MAX_TIMELINE_EVENTS, MAX_TIMELINE_TEXT_BYTES,
    MAX_TOAST_BYTES, MAX_TOASTS, MAX_TOOLTIP_BYTES, MAX_TRANSFER_ITEMS, MAX_TRANSFER_LABEL_BYTES,
    MAX_TREE_DEPTH, MAX_TREE_LABEL_BYTES, MAX_TREE_NODES, MAX_WIZARD_STEPS, MAX_WIZARD_TEXT_BYTES,
    MIN_ASSURANCE_BANNER_APCA_LC_Q16, MIN_ASSURANCE_BODY_APCA_LC_Q16, MarkdownBlockKind,
    MarkdownLine, MarkdownViewer, MenuBar, MenuItem, MenuItemKind, MessageScroller, MetricBarChart,
    NavigationMenu, NotificationCenter, NotificationEntry, OverlayPopover, PipelineFlowDiagram,
    PipelineStage, PropertyEntry, PropertyInspector, QuestionnaireForm, SearchFilterBar,
    ShortcutEntry, ShortcutHelpSheet, SortOrder, SplitTabLayout, SplitTabStrip, StatusSegment,
    StatusToastBar, StepperWizard, TabItem, TabPanelContainer, TabPanelPage, TableColumn, TableRow,
    TerminalLine, TerminalLineKind, TerminalPane, ThemeCvdPicker, TimelineEvent, TimelineFeed,
    ToastItem, ToastSeverity, TooltipPopover, TracePanel, TransferItem, TransferList, TransferSide,
    TreeNode, TreeView, WizardOrientation, WizardStep, WizardStepStatus, format_assurance_banner,
    format_size_bytes, parse_markdown_lines,
};
pub use controls::{
    ActionItem, ActionList, ActionListOrientation, AspectRatioBox, AvatarBadge, BadgeTone,
    BreadcrumbSegment, BreadcrumbTrail, ButtonBar, CalendarDate, CalendarGrid, ChipGroup, ChipItem,
    CollapsibleSection, ColorSwatch, ColorSwatchPicker, Combobox, CopyableCodeChip,
    DEFAULT_SPLITTER_STEP_BP, DirectionScope, DualRangeSlider, FieldLabel, FormField, GaugeMetric,
    GaugeTone, GaugeZone, HotkeyRecorder, InputGroup, KbdChord, KeyBinding, LinkButton,
    LinkTargetKind, MAX_ACTION_LABEL_BYTES, MAX_ACTION_LIST_ITEMS, MAX_AVATAR_NAME_BYTES,
    MAX_AVATAR_ROLE_BYTES, MAX_BREADCRUMB_LABEL_BYTES, MAX_BREADCRUMB_SEGMENTS,
    MAX_CALENDAR_LABEL_BYTES, MAX_CALENDAR_YEAR, MAX_CHIP_LABEL_BYTES, MAX_CHIPS,
    MAX_COLLAPSIBLE_LINES, MAX_COLLAPSIBLE_TEXT_BYTES, MAX_COLOR_SWATCHES, MAX_COMBOBOX_OPTIONS,
    MAX_COMBOBOX_QUERY_BYTES, MAX_COPY_LABEL_BYTES, MAX_COPY_VALUE_BYTES,
    MAX_DUAL_SLIDER_LABEL_BYTES, MAX_DUAL_SLIDER_UNIT_BYTES, MAX_GAUGE_METRICS,
    MAX_GAUGE_TEXT_BYTES, MAX_HOTKEY_LABEL_BYTES, MAX_KIT_ATOM_BYTES, MAX_KIT_FORM_BYTES,
    MAX_LINK_HREF_BYTES, MAX_LINK_LABEL_BYTES, MAX_METER_LABEL_BYTES, MAX_METER_UNIT_BYTES,
    MAX_NATIVE_SELECT_OPTIONS, MAX_PAGINATION_LABEL_BYTES, MAX_PAGINATION_PAGES, MAX_PIN_CELLS,
    MAX_PIN_LABEL_BYTES, MAX_PROGRESS_BPS, MAX_PROGRESS_LABEL_BYTES, MAX_RADIO_LABEL_BYTES,
    MAX_RADIO_OPTIONS, MAX_RATING_LABEL_BYTES, MAX_RATING_STARS, MAX_SEGMENT_LABEL_BYTES,
    MAX_SEGMENTS, MAX_SELECT_LABEL_BYTES, MAX_SELECT_OPTIONS, MAX_SKELETON_LABEL_BYTES,
    MAX_SKELETON_ROWS, MAX_SLIDER_LABEL_BYTES, MAX_SLIDER_UNIT_BYTES, MAX_SPARKLINE_SAMPLES,
    MAX_SPLITTER_LABEL_BYTES, MAX_SPLITTER_STEP_BP, MAX_STEPPER_LABEL_BYTES,
    MAX_STEPPER_UNIT_BYTES, MAX_SWATCH_COLUMNS, MAX_SWATCH_LABEL_BYTES, MAX_TAG_BYTES,
    MAX_TAG_ITEMS, MAX_TAG_LABEL_BYTES, MAX_TEXT_AREA_LINE_BYTES, MAX_TEXT_AREA_LINES,
    MAX_TEXT_AREA_TOTAL_BYTES, MAX_TEXT_FIELD_BYTES, MAX_TEXT_FIELD_META_BYTES,
    MAX_TIME_LABEL_BYTES, MAX_TOGGLE_LABEL_BYTES, MIN_CALENDAR_YEAR, MIN_PIN_CELLS,
    MIN_SPLITTER_STEP_BP, MeterGauge, NativeSelect, NumericStepper, PaginationBar, PinCodeInput,
    PresenceStatus, ProgressMeter, RadialGaugeStrip, RadioGroup, RadioOption, RadioOrientation,
    RangeSlider, RangeThumb, RatingControl, SegmentItem, SegmentedControl, SelectControl,
    SeparatorRule, SkeletonPlaceholder, SkeletonVariant, SliderThumb, SpinnerIndicator,
    SplitDivider, StatusBadge, TagInput, TextArea, TextDirection, TextField, TextFieldValidation,
    TimeFieldSegment, TimeInput, TimeValue, ToggleControl, ToggleKind, TypeBlock, TypeRole,
    days_in_month, is_leap_year, validate_safe_href, weekday_sun0,
};
pub use diff::{
    DiffFileSection, DiffHunkRisk, DiffLine, DiffLineKind, DiffSummary, UnifiedDiffWidget,
    classify_hunk_risk, diff_row_bg,
};
pub use editor::{CaretPos, CodeEditorWidget, EditorPaintStats};
pub use fidelity::{FidelityControlWidget, fidelity_tier_tag};
pub use palette::{CommandPaletteWidget, PaletteItem, ScoredMatch, fuzzy_score};
pub use plan::{PlanChecklistWidget, PlanStepItem, PlanStepKind};
pub use primitives::viewport;
pub use primitives::{
    BAND2_RESERVED_CLIPS, BAND2_RESERVED_OPS, DRAG_DEADZONE_PX, EscOutcome, EscPrecedence,
    FocusModality, FocusScope, HitEntry, HitMap, MAX_GLYPH_BUF_BYTES, MAX_HIT_ENTRIES,
    MAX_PREEDIT_CLAUSES, MAX_SELECTED_ITEMS, MAX_SHAPED_RUNS, MAX_VIEWPORT_LINES,
    MIN_THUMB_HEIGHT_PX, MODAL_COOLDOWN_MS, ModalConfirmInput, PaintContext, PointerCapture,
    PreeditState, RenderContext, RovingFocus, SCROLLBAR_WIDTH_PX, SelectionModel, SplitRatioKernel,
    SurfaceMetrics, SurfaceProfile, TextEditOutcome, TextEditPrimitive, VirtualViewport,
    WidgetAction, focus_ring_visible, synthetic_aria_child_id, widget_key_from_sbc,
};
pub use safety::{
    APCA_BODY_FLOOR_LC, APCA_SAFETY_BANNER_FLOOR_LC, APPROVAL_ESC_MICRO_HINT,
    ASSURANCE_CARD_EXT_TAG, AssuranceBannerModel, AssuranceTone, SafetyCapsuleCard,
    TV_OVERSCAN_PERCENT, TileWallboardWidget, risk_tier_tag,
};
pub use shadcn_map::{SHADCN_PARITY_MAP, ShadcnParityEntry, catalog_id_for_shadcn};
pub use thread::{
    CANONICAL_WIDGET_DEFAULTS, ChangeProvenance, DensityProfile, PillPaddingMetrics,
    ThemePolarityMode, ThreadCard, ThreadCardKind, ThreadTimelineWidget, WidgetDefaults,
};
pub use usage::{AmbientUsageBadge, UsageSnapshot, format_ambient_usage_badge};

/// Reports whether `ch` is an invisible format, BiDi, or Unicode Tag char that widgets drop.
///
/// Delegates to [`pn_core::is_unsafe_ui_char`] (`INV-GUI-02`) and excludes C0/C1 controls, so
/// callers can map a control to a space instead of a drop.
pub(crate) fn is_disallowed_invisible(ch: char) -> bool {
    !ch.is_control() && is_unsafe_ui_char(ch)
}

const MAX_INLINE_TEXT_BYTES: usize = 1_024;
const MAX_INLINE_RAW_SCAN_BYTES: usize = MAX_INLINE_TEXT_BYTES * 4;

fn truncate_utf8_prefix(raw: &str, max_bytes: usize) -> &str {
    if raw.len() <= max_bytes {
        return raw;
    }
    let mut end = max_bytes;
    while !raw.is_char_boundary(end) {
        end -= 1;
    }
    &raw[..end]
}

/// Removes every char matched by [`pn_core::is_unsafe_ui_char`] from an accessibility label,
/// bounds raw scan and output to [`MAX_A11Y_LABEL_BYTES`], and scrubs `K-INV-12` secrets.
pub(crate) fn sanitize_a11y_label(raw: &str) -> String {
    sanitize_bounded_ui_text(raw, MAX_A11Y_LABEL_BYTES)
}

pub(crate) fn sanitize_inline_text(raw: &str) -> String {
    let bounded = truncate_utf8_prefix(raw, MAX_INLINE_RAW_SCAN_BYTES);
    let mut normalized = String::with_capacity(bounded.len().min(MAX_INLINE_TEXT_BYTES));
    for ch in bounded.chars() {
        if matches!(ch, '\n' | '\r' | '\t') {
            normalized.push(' ');
        } else {
            normalized.push(ch);
        }
    }
    sanitize_bounded_ui_text(&normalized, MAX_INLINE_TEXT_BYTES)
}

pub(crate) fn clamp_i64_to_i32(v: i64) -> i32 {
    v.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

pub(crate) fn clamp_u32_to_i32(v: u32) -> i32 {
    i32::try_from(v).unwrap_or(i32::MAX)
}

#[cfg(test)]
mod tests {
    use pn_core::{is_unsafe_ui_char, strip_unsafe_ui_chars};

    use super::{is_disallowed_invisible, sanitize_a11y_label, sanitize_inline_text};

    /// `INV-GUI-02` / `DEG-SAFE-TEXT`: widget paths and `pn-core` reject the same scalars.
    #[test]
    fn shared_predicate_covers_deprecated_format_controls_over_all_chars() {
        for cp in 0u32..=0x10_FFFF {
            let Some(ch) = char::from_u32(cp) else {
                continue;
            };
            assert_eq!(
                ch.is_control() || is_disallowed_invisible(ch),
                is_unsafe_ui_char(ch),
                "predicate mismatch at U+{cp:04X}"
            );
        }
    }

    #[test]
    fn a11y_and_inline_sanitizers_strip_deprecated_format_controls() {
        let raw = "A\u{206A}B\u{206B}\u{206C}\u{206D}\u{206E}\u{206F}C\tD";
        assert_eq!(sanitize_a11y_label(raw), "ABCD");
        assert_eq!(sanitize_a11y_label(raw), strip_unsafe_ui_chars(raw));
        assert_eq!(sanitize_inline_text(raw), "ABC D");
    }

    #[test]
    fn m34_a11y_and_inline_sanitizers_bound_scans_and_block_split_secrets() {
        let mut huge = concat!(
            "sk-\u{200B}m34leak12345 ",
            "pass\u{200C}word=m34hunter2 ",
            "Bea\u{202E}rer m34tok9876 ",
            "Authorization: m34auth99\nnext_ok ",
            "\x1b[31m\u{0600}\u{1BCA0}\u{1D173}\u{E0041}"
        )
        .to_owned();
        huge.push_str(&"x".repeat(128 * 1024));

        let label = sanitize_a11y_label(&huge);
        assert!(label.len() <= super::MAX_A11Y_LABEL_BYTES);
        assert!(!label.chars().any(is_unsafe_ui_char));
        for leak in ["m34leak12345", "m34hunter2", "m34tok9876", "m34auth99"] {
            assert!(!label.contains(leak), "leaked {leak} in label: {label}");
        }

        let inline = sanitize_inline_text(&huge);
        assert!(inline.len() <= super::MAX_INLINE_TEXT_BYTES);
        assert!(!inline.chars().any(is_unsafe_ui_char));
        for leak in ["m34leak12345", "m34hunter2", "m34tok9876", "m34auth99"] {
            assert!(!inline.contains(leak), "leaked {leak} in inline: {inline}");
        }

        let clean_ml = sanitize_inline_text("Authorization: m34auth99\nnext_ok");
        assert_eq!(clean_ml, "Authorization: [REDACTED:secret]");
    }

    #[test]
    fn m38_sanitize_inline_text_blocks_ansi_csi_hyphen_colon_semicolon_and_pem_bypasses() {
        assert_eq!(sanitize_inline_text("Read\nconfig\x1b[31m"), "Read config");
        for (label, raw, leaks) in [
            (
                "ANSI CSI sk-",
                "sk-\x1b[31mm38sec123456",
                &["m38sec123456"][..],
            ),
            (
                "CSI hyphen sk-ant",
                "sk\x1b[-ant-m38ant789",
                &["m38ant789"][..],
            ),
            (
                "CSI colon SRX-SECRET",
                "SRX-SECRET\x1b[:m38col001",
                &["m38col001"][..],
            ),
            (
                "bare CSI split ghp",
                "gh\x1b[p_m38csi456",
                &["m38csi456"][..],
            ),
            (
                "C1 CSI split ghp",
                "gh\u{009B}p_m38c1789",
                &["m38c1789"][..],
            ),
            (
                "inner semicolon ghp",
                "ghp_abcd\x1b[31;1mm38semi1",
                &["m38semi1"][..],
            ),
            (
                "inner semicolon Bearer",
                "Bearer \x1b[31;1mm38semi2",
                &["m38semi2"][..],
            ),
            (
                "unterminated CSI prefix",
                "\x1b[31;ghp_m38tail1",
                &["m38tail1"][..],
            ),
            (
                "CSI before PEM",
                "\x1b[-----BEGIN PRIVATE KEY-----\nMIIE_m38pem\n-----END PRIVATE KEY-----",
                &["MIIE_m38pem", "PRIVATE KEY"][..],
            ),
        ] {
            let clean = sanitize_inline_text(raw);
            assert!(!clean.chars().any(is_unsafe_ui_char), "{label}: {clean:?}");
            assert!(!clean.contains("[31m"), "{label}: leaked CSI in {clean:?}");
            for leak in leaks {
                assert!(
                    !clean.contains(leak),
                    "{label}: leaked {leak:?} in {clean:?}"
                );
            }
            assert!(
                clean.contains("[REDACTED:secret]"),
                "{label}: missing redaction marker in {clean:?}"
            );
        }
    }
}
