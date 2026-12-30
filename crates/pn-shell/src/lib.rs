//! Integrated pure-Rust Prangri workbench shell and 23-gate verification suite.

#![forbid(unsafe_code)]

#[cfg(feature = "native")]
pub mod assurance_liveness;
#[cfg(feature = "native")]
pub mod gates;
pub mod m3b_chrome;
#[cfg(feature = "native")]
pub mod ref_catalog;
#[cfg(feature = "native")]
pub mod replay;
#[cfg(feature = "native")]
pub mod showcase;
#[cfg(feature = "native")]
pub mod snapshot;
pub mod web_host;
pub mod workbench;

#[cfg(feature = "native")]
pub use assurance_liveness::{
    AssuranceFixtureKind, AssuranceFixtureVerdict, AssuranceLivenessError, AssuranceLivenessReport,
    evaluate_liveness_pair, run_assurance_liveness_suite,
};
#[cfg(feature = "native")]
pub use gates::{GateResult, GateSuiteReport, morph_probe_json, run_all_gates, write_json_escaped};
pub use m3b_chrome::{
    M3B_ALERT_BANNER_ID, M3B_AVATAR_BADGE_ID, M3B_BREADCRUMB_ID, M3B_COMMAND_BAR_ID,
    M3B_COMPARE_MATRIX_ID, M3B_CONTEXT_MENU_ID, M3B_COPY_CHIP_ID, M3B_DRAWER_SHEET_ID,
    M3B_FILE_DROP_ZONE_ID, M3B_GAUGE_STRIP_ID, M3B_HOTKEY_RECORDER_ID, M3B_JSON_INSPECTOR_ID,
    M3B_KANBAN_BOARD_ID, M3B_KPI_CARD_ID, M3B_LINK_BUTTON_ID, M3B_LOG_STREAM_ID,
    M3B_MARKDOWN_VIEWER_ID, M3B_METER_GAUGE_ID, M3B_METRIC_CHART_ID, M3B_NOTIFICATIONS_ID,
    M3B_PIPELINE_FLOW_ID, M3B_PROGRESS_ID, M3B_SEARCH_BAR_ID, M3B_SELECT_ID, M3B_SHORTCUT_SHEET_ID,
    M3B_SPLIT_DIVIDER_ID, M3B_STATUS_ID, M3B_TAB_PANEL_ID, M3B_TERMINAL_PANE_ID,
    M3B_THEME_PICKER_ID, M3B_TIMELINE_FEED_ID, M3B_TOGGLE_ID, M3B_TOOLTIP_ID, M3B_TREE_ID,
    WorkbenchM3bChrome,
};
pub use pn_seam::{
    AirgapBadgeState, AirgapViewModel, DTN_TELEMETRY_WIRE_BYTES, DtnSpoolHudView, DtnTransportMode,
    ProximityPostureView, ProximityViewModel, RadioAdvisory,
};
#[cfg(feature = "native")]
pub use replay::{
    DEFAULT_MAX_REPLAY_EVENTS, DEFAULT_MAX_REPLAY_FILE_BYTES, REPLAY_SCHEMA_VERSION, ReplayError,
    ReplayEvent, ReplayFixture, ReplayOutput, parse_replay_fixture, run_replay_json,
};
#[cfg(feature = "native")]
pub use showcase::{
    SHOWCASE_GOLDEN_HASHES, SURFACE_PRESET_GOLDEN_HASHES, SURFACE_PRESETS, ShowcaseReport,
    ShowcaseSceneResult, SurfacePreset, SurfacePresetResult, render_surface_preset, run_showcase,
    run_surface_presets,
};
#[cfg(feature = "native")]
pub use snapshot::{
    DEFAULT_MAX_SNAPSHOT_BYTES, DEFAULT_MAX_SNAPSHOT_OPS, SNAPSHOT_SCHEMA_VERSION, SnapshotCaps,
    dump_workbench_state_json,
};
pub use web_host::{WebShellFrame, WebShellSession};
pub use workbench::{
    CANVAS_TURN0_HINT_TEXT, MAX_WORKBENCH_PANE_TEXT_BYTES, PrangriWorkbench, SettleReport,
    WorkbenchClickResult, WorkbenchError, WorkbenchFrameReport, render_dtn_spool_hud_from_view,
};
