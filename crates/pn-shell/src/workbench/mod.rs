//! Integrated pure-Rust [`PrangriWorkbench`] uniting `pn-core`, `pn-layout`, `pn-platform`, `pn-render`, `pn-sbc`, and `pn-seam`.

mod accessors;
mod fidelity;
mod frame;
mod input;
mod intents;
mod m3b;
mod modals;
mod optical;
mod optical_sheet;
mod paint;
mod panes;
mod posture;
#[cfg(test)]
mod tests;
mod types;

pub use optical_sheet::OpticalFrontierSheet;
pub use posture::render_dtn_spool_hud_from_view;
pub use types::{
    LaneBDecision, LaneBQuarantineView, SettleReport, WorkbenchClickResult, WorkbenchError,
    WorkbenchFrameReport,
};

use pn_core::{
    A11yCoalescer, A11yCommit, AriaMirrorBuilder, AriaMirrorSnapshot, ChromePosture, EffectIntent,
    FidelityAdapterKind, FidelityBackdropMode, FidelityHostSnapshot, FidelityPolicyKernel,
    FidelityProbeHealthMap, FidelityProfile, GpuBackend, HostCapabilitySnapshot, MorphPolicyEngine,
    MorphSliderState, OverlayDispatcher, Rect, RefreshRate, RingTelemetrySink, SrxDisplayList,
    TierRange, sentinel::BootSentinelState, shader_pack::ShaderPackManifestView,
};
use pn_platform::{GpuRecoveryController, KeybindingResolver, PackedViewportReader};
use pn_render::optical::{OffscreenPool, RenderGraphPlan};
use pn_render::{FramePacer, PacingMode, SoftwareCompositor, WebGpuFailoverMachine};
use pn_sbc::{PaneId, RiskTier, SbcThemeId, WorkspaceKind, theme_swatches};
pub use pn_seam::{
    AirgapBadgeState, AirgapReceiptPrompt, AirgapViewModel, DTN_TELEMETRY_WIRE_BYTES,
    DtnSpoolHudView, DtnTransportMode, FrameArena, IntentQueue, PaneEpochArena,
    ProximityPairingSheet, ProximityViewModel, RadioAdvisory, RenderGuard, SeamError, UiIntent,
    sanitize_lane_b_text,
};
use pn_widgets::{AmbientUsageBadge, FocusScope, HitMap, PointerCapture};

use crate::m3b_chrome::WorkbenchM3bChrome;

const HEADER_HEIGHT_PX: u32 = 16;
const FRAME_ARENA_BYTES: usize = 64 * 1024;

/// Maximum UTF-8 byte length retained per workbench pane text buffer (`64 KiB`).
pub const MAX_WORKBENCH_PANE_TEXT_BYTES: usize = 65_536;

fn truncate_utf8_prefix(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}
const COMMAND_PALETTE_OVERLAY_ID: u64 = 100;
const FIDELITY_POPOVER_OVERLAY_ID: u64 = 101;
const AIRGAP_RECEIPT_MODAL_ID: u64 = 201;
const PROXIMITY_PAIRING_MODAL_ID: u64 = 202;
const LANE_B_QUARANTINE_MODAL_ID: u64 = 203;
const OPTICAL_FRONTIER_MODAL_ID: u64 = 204;
const AMBIENT_USAGE_BADGE_A11Y_ID: u64 = 900;
const CANVAS_TURN0_HINT_WIDGET_ID: u64 = 901;

/// Concise ASD-STE100 turn-0 discoverability hint chip rendered inside resting `Canvas` mode.
#[cfg(target_os = "macos")]
pub const CANVAS_TURN0_HINT_TEXT: &str = "Cmd+Shift+P Palette | Alt+S Status | Esc Hide";
/// Concise ASD-STE100 turn-0 discoverability hint chip rendered inside resting `Canvas` mode.
#[cfg(not(target_os = "macos"))]
pub const CANVAS_TURN0_HINT_TEXT: &str = "Ctrl+Shift+P Palette | Alt+S Status | Esc Hide";

/// Complete headless workbench coordinating layout, input, overlays, arenas, and rendering.
#[derive(Clone, Debug)]
pub struct PrangriWorkbench {
    compositor: SoftwareCompositor,
    pacer: FramePacer,
    failover: WebGpuFailoverMachine,
    overlays: OverlayDispatcher,
    a11y: A11yCoalescer,
    telemetry: RingTelemetrySink,
    keymap: KeybindingResolver,
    recovery: GpuRecoveryController,
    viewport_reader: PackedViewportReader,
    intents: IntentQueue,
    pending_input_ms: u64,
    frame_arena: FrameArena,
    pane_epochs: PaneEpochArena,
    render_guard: RenderGuard,
    width: u32,
    height: u32,
    theme: SbcThemeId,
    cvd_safe: bool,
    risk_tier: RiskTier,
    workspace: WorkspaceKind,
    focused: PaneId,
    airgap_view: AirgapViewModel,
    proximity_view: ProximityViewModel,
    dtn_spool_hud: DtnSpoolHudView,
    lane_b_quarantine: Option<LaneBQuarantineView>,
    optical_frontier: Option<OpticalFrontierSheet>,
    optical_qr_camera: pn_web::CameraGuard,
    optical_qr_collector: pn_web::OpticalQrFrameCollector,
    pane_text: [String; 4],
    dirty_panes: [bool; 4],
    chrome_dirty: bool,
    overlay_dirty: bool,
    left_rail_open: bool,
    chrome_posture: ChromePosture,
    chrome_posture_user_set: bool,
    status_bar_peek_open: bool,
    canvas_hint_dismissed: bool,
    chrome_reduced_motion: bool,
    chrome_accesskit_active: bool,
    chrome_repo_override_rejected: bool,
    safety_esc_hint_visible: bool,
    last_a11y_commit: Option<A11yCommit>,
    last_display_ops: Vec<pn_core::TaggedOp>,
    usage_badge: Option<AmbientUsageBadge>,
    m3b_chrome: Option<WorkbenchM3bChrome>,
    morph_engine: MorphPolicyEngine,
    morph_slider: MorphSliderState,
    morph_snapshot: HostCapabilitySnapshot,
    last_morph_intent: EffectIntent,
    fidelity_kernel: FidelityPolicyKernel,
    fidelity_popover_open: bool,
    graphics_config: pn_core::graphics::GraphicsConfig,
    graphics_refresh_hz: u16,
    graphics_is_fullscreen: bool,
    graphics_host_min_opacity: Option<pn_core::Bps>,
    effective_graphics: pn_core::graphics::EffectiveGraphicsState,
    boot_sentinel: BootSentinelState,
    boot_sentinel_initialized: bool,
    offscreen_pool: OffscreenPool,
    render_graph_request: fidelity::RenderGraphRequest,
    host_render_graph: RenderGraphPlan,
    sealed_render_graph: RenderGraphPlan,
    fixed_swapchain_bytes: u64,
    active_shader_manifest: Option<ShaderPackManifestView>,
    hit_map: HitMap,
    pointer_capture: PointerCapture,
    focus_scope: FocusScope,
    last_aria_snapshot: AriaMirrorSnapshot,
    display_list: SrxDisplayList,
    glyph_buf: String,
    shaped_runs: Vec<(u64, String)>,
    damage_buf: Vec<Rect>,
    aria_builder: AriaMirrorBuilder,
    header_badge_buf: String,
    overlay_order_indices: Vec<usize>,
}

fn theme_index(theme: SbcThemeId) -> u8 {
    pn_sbc::ALL_THEMES
        .iter()
        .position(|&t| t == theme)
        .unwrap_or(0) as u8
}

fn kernel_snapshot_for_theme(theme: SbcThemeId, surface_range: TierRange) -> FidelityHostSnapshot {
    FidelityHostSnapshot {
        surface_range,
        refresh_rate: RefreshRate::default(),
        adapter_kind: FidelityAdapterKind::HardwareDiscrete,
        probe_health: FidelityProbeHealthMap::all_ok(),
        backdrop_mode: FidelityBackdropMode::Auto,
        theme_index: theme_index(theme),
        high_contrast: theme.is_high_contrast(),
        true_black_oled: theme == SbcThemeId::ShunyaDark,
        ..FidelityHostSnapshot::default()
    }
}

impl PrangriWorkbench {
    /// Initializes a workbench with non-overlapping pane layout and one observer per pane.
    pub fn new(
        width: u32,
        height: u32,
        theme: SbcThemeId,
        workspace: WorkspaceKind,
        risk_tier: RiskTier,
        cvd_safe: bool,
    ) -> Result<Self, WorkbenchError> {
        let swatches = theme_swatches(theme);
        let compositor = SoftwareCompositor::new(width, height, swatches.bg_canvas)?;
        let mut pane_epochs = PaneEpochArena::new(workspace);
        for pane in [PaneId::Rail, PaneId::Editor, PaneId::Diff, PaneId::Terminal] {
            let _ = pane_epochs.register_observer(pane);
        }
        let mut morph_engine = MorphPolicyEngine::new(TierRange::new(
            FidelityProfile::Flat,
            FidelityProfile::Optical,
        ));
        let morph_slider = MorphSliderState::default();
        let morph_snapshot = HostCapabilitySnapshot {
            high_contrast: theme.is_high_contrast(),
            true_black_oled: theme == SbcThemeId::ShunyaDark,
            ..HostCapabilitySnapshot::default()
        };
        let last_morph_intent = morph_engine.evaluate(&morph_snapshot, &morph_slider, &[], 0);
        let fidelity_kernel =
            FidelityPolicyKernel::new(kernel_snapshot_for_theme(theme, TierRange::DESKTOP_HW), 0);
        let graphics_config = pn_core::graphics::GraphicsConfig::default();
        let graphics_refresh_hz = 60;
        let graphics_is_fullscreen = false;
        let graphics_host_min_opacity = None;
        let effective_graphics = pn_core::graphics::resolve_effective_graphics(
            graphics_config,
            pn_core::graphics::SurfaceBackdropCap::OpaqueOnly,
            graphics_refresh_hz,
            graphics_is_fullscreen,
            theme.is_high_contrast(),
            theme == SbcThemeId::ShunyaDark,
            graphics_host_min_opacity,
        );
        let fixed_swapchain_bytes = u64::from(width)
            .saturating_mul(u64::from(height))
            .saturating_mul(4);
        let mut wb = Self {
            compositor,
            pacer: FramePacer::new(PacingMode::Interactive120Hz),
            failover: WebGpuFailoverMachine::new(),
            overlays: OverlayDispatcher::new(),
            a11y: A11yCoalescer::new(),
            telemetry: RingTelemetrySink::default(),
            keymap: KeybindingResolver::with_defaults(),
            recovery: GpuRecoveryController::new("workbench", GpuBackend::Vulkan),
            viewport_reader: PackedViewportReader::new(),
            intents: IntentQueue::new(),
            pending_input_ms: 0,
            frame_arena: FrameArena::new(FRAME_ARENA_BYTES),
            pane_epochs,
            render_guard: RenderGuard::new(),
            width,
            height,
            theme,
            cvd_safe,
            risk_tier,
            workspace,
            focused: PaneId::Editor,
            airgap_view: AirgapViewModel::from_posture(
                AirgapBadgeState::AirgapLocal,
                RadioAdvisory::Partial,
            ),
            proximity_view: ProximityViewModel::disabled(),
            dtn_spool_hud: DtnSpoolHudView::disabled(),
            lane_b_quarantine: None,
            optical_frontier: None,
            optical_qr_camera: pn_web::CameraGuard::new(),
            optical_qr_collector: pn_web::OpticalQrFrameCollector::new(),
            pane_text: [String::new(), String::new(), String::new(), String::new()],
            dirty_panes: [true, true, true, true],
            chrome_dirty: true,
            overlay_dirty: false,
            left_rail_open: workspace == WorkspaceKind::IdeFull,
            chrome_posture: ChromePosture::Canvas,
            chrome_posture_user_set: false,
            status_bar_peek_open: false,
            canvas_hint_dismissed: false,
            chrome_reduced_motion: false,
            chrome_accesskit_active: false,
            chrome_repo_override_rejected: false,
            safety_esc_hint_visible: false,
            last_a11y_commit: None,
            last_display_ops: Vec::new(),
            usage_badge: None,
            m3b_chrome: None,
            morph_engine,
            morph_slider,
            morph_snapshot,
            last_morph_intent,
            fidelity_kernel,
            fidelity_popover_open: false,
            graphics_config,
            graphics_refresh_hz,
            graphics_is_fullscreen,
            graphics_host_min_opacity,
            effective_graphics,
            boot_sentinel: BootSentinelState::default(),
            boot_sentinel_initialized: false,
            offscreen_pool: OffscreenPool::new(),
            render_graph_request: fidelity::RenderGraphRequest::default(),
            host_render_graph: RenderGraphPlan::build(false, graphics_refresh_hz, false, false),
            sealed_render_graph: RenderGraphPlan::build(true, graphics_refresh_hz, false, false),
            fixed_swapchain_bytes,
            active_shader_manifest: None,
            hit_map: HitMap::new(),
            pointer_capture: PointerCapture::new(),
            focus_scope: FocusScope::new(),
            last_aria_snapshot: AriaMirrorSnapshot::default(),
            display_list: SrxDisplayList::new(),
            glyph_buf: String::new(),
            shaped_runs: Vec::new(),
            damage_buf: Vec::new(),
            aria_builder: AriaMirrorBuilder::new(),
            header_badge_buf: String::new(),
            overlay_order_indices: Vec::new(),
        };
        wb.sync_focus_scope();
        Ok(wb)
    }
}
