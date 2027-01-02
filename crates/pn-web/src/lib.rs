//! Zero-`wgpu`, zero-`naga` pure-Rust Prangri web surface adapter, `Canvas2D` fallback,
//! DOM IME/ARIA/search bridge, and `VER-SURF-67` CSP security guards.

#![forbid(unsafe_code)]

pub mod canvas2d;
pub mod components;
pub mod dom;
pub mod host;
pub mod security;
pub mod wgsl;
pub mod wire;

pub use canvas2d::{
    Canvas2dBackend, Canvas2dOp, MAX_CANVAS_GLYPH_BUF_BYTES, MAX_CANVAS_HEIGHT, MAX_CANVAS_WIDTH,
    MAX_SHAPED_RUN_BYTES, MAX_SHAPED_RUNS, MAX_SHAPED_RUNS_TOTAL_BYTES,
};
pub use components::{
    EdStageTab, NX_COMPONENTS_CSS, NX_INTERACTIVE_CSS, NxAccordionItem, NxBadge, NxBentoCard,
    NxCompare, NxCompareRow, NxFlow, NxFlowNode, NxGauge, NxIslandCta, NxPopover, NxStep,
    NxStepper, NxTone, render_accordion, render_appearance_popover, render_bento, render_compare,
    render_ed_stage, render_editorial_header_controls, render_editorial_state_inputs, render_flow,
    render_gauges, render_island_cta, render_kit_alert_dialog, render_kit_aspect,
    render_kit_attachment, render_kit_badge, render_kit_bubble, render_kit_card,
    render_kit_carousel, render_kit_code, render_kit_date, render_kit_direction,
    render_kit_dropdown, render_kit_field, render_kit_hover_card, render_kit_input_group,
    render_kit_item, render_kit_kbd, render_kit_label, render_kit_marker, render_kit_menubar,
    render_kit_message, render_kit_native_select, render_kit_nav_menu, render_kit_popover,
    render_kit_questionnaire, render_kit_scroller, render_kit_separator, render_kit_sidebar,
    render_kit_spinner, render_kit_trace, render_kit_type, render_mobile_appearance_controls,
    render_popover, render_stepper,
};
pub use dom::{
    AriaLiveAnnouncement, AriaShadowNode, AriaShadowPatch, CaretOverlayRect, ImeTextareaState,
    MAX_ARIA_ANNOUNCEMENT_CHARS, MAX_ARIA_MIRROR_NODES, MAX_ARIA_PATCH_OPS,
    MAX_VIRTUALIZED_FIND_MATCHES, SearchMatch, WebDomBridge, aria_role_attr, ime_grid_class,
    virtualized_find,
};
pub use host::{WebFrameOutput, WebHostError, WebSessionState, WebSurfaceHost};
pub use security::{
    BrowserCapabilities, CameraGuard, DOCUMENT_COEP, DOCUMENT_COOP, DOCUMENT_CSP, DOCUMENT_XFO,
    DTN_TELEMETRY_WIRE_BYTES, IME_GRID_CSS_COLS, IME_GRID_CSS_ROWS, MAX_ACTIVE_CAMERA_TRACKS,
    MAX_RELAY_ALLOWLIST_ORIGINS, MAX_RELAY_ORIGIN_BYTES, MAX_RELAY_URL_BYTES,
    MAX_TV_SOAK_RSS_SLOPE_BYTES, MAX_WEB_BUNDLE_GZIP_BYTES, OPTICAL_FRONTIER_HEADER_BYTES,
    OPTICAL_FRONTIER_MAX_BASE45_CHARS, OPTICAL_FRONTIER_MAX_BINARY_BYTES,
    OPTICAL_FRONTIER_MAX_FRAME_BYTES, OPTICAL_FRONTIER_MAX_FRAMES,
    OPTICAL_FRONTIER_MAX_PAYLOAD_BASE45_CHARS, OPTICAL_FRONTIER_QR_PREFIX, OpticalQrFrameCollector,
    PAIRING_TICKET_MAX_TTL_SECS, STATIC_ARIA_MIRROR_CSS, TV_SOAK_MIN_HOURS, WebBundleMetrics,
    WebErrorCode, check_tv_soak_slope, check_w5_bundle_budget, decode_optical_frontier_qr_frame,
    document_headers, encode_optical_frontier_qr_frames, render_dtn_spool_hud_from_wire_html,
    render_dtn_spool_hud_html, render_optical_frontier_card_html, validate_no_inline_style_attr,
    validate_optical_frontier_qr_frame, validate_origin_isolation, validate_pairing_ticket,
    validate_relay_dial, worker_csp,
};
pub use wgsl::{
    ASCII_GLYPH_ROM_BYTES, FONT_ATLAS_COLS, FONT_ATLAS_HEIGHT_PX, FONT_ATLAS_ROWS,
    FONT_ATLAS_WIDTH_PX, GLYPH_GRID_WGSL, GLYPH_INSTANCE_BYTES, GlyphInstance, MAX_WGSL_BYTES,
    build_ascii_rom_1bit, encode_instance_bytes, pack_glyph_instances, unpack_ascii_atlas_r8unorm,
    validate_wgsl_static_contract,
};
pub use wire::{
    MAX_STUDIO_CMD_BYTES, MAX_WIRE_CLIP_DEPTH, WIRE_HEADER_BYTES, WIRE_MAGIC, WIRE_VERSION,
    WireError, WireHeader, encode_wire_v1, validate_wire_v1,
};
