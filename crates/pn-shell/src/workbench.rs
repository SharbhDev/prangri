//! Integrated pure-Rust [`PrangriWorkbench`] uniting `pn-core`, `pn-layout`, `pn-platform`, `pn-render`, `pn-sbc`, and `pn-seam`.

use core::fmt;

use pn_core::{
    A11yCoalescer, A11yCommit, A11yRole, AriaMirrorBuilder, AriaMirrorSnapshot,
    DEFAULT_REFRESH_MHZ, DirtyReason, DisplayListError, DisplayOp, EffectIntent,
    FidelityAdapterKind, FidelityBackdropMode, FidelityControlState, FidelityEffectIntent,
    FidelityHostSnapshot, FidelityMode, FidelityPolicyKernel, FidelityPressureEvent,
    FidelityProbeHealthMap, FidelityProfile, GpuBackend, HostCapabilitySnapshot, MorphPolicyEngine,
    MorphSliderState, OverlayClickOutcome, OverlayDispatcher, OverlayEntry, OverlayError,
    OverlayLayer, Rect, RefreshRate, RenderBackend, RenderBand, RenderError, RingTelemetrySink,
    SafetyDecision, SafetyModalMeta, SrxDisplayList, TierRange, UiTelemetryEvent, UiTelemetrySink,
    WidgetEvent, WidgetId, scrub_k_inv_12,
};
use pn_layout::{FlexDirection, split_pane_rects_pair};
use pn_platform::{
    ClipboardPayload, GpuRecoveryController, KeyAction, KeyChord, KeyContext, KeybindingResolver,
    PackedViewportReader, QuarantineError, SanitizedClipboard, quarantine_clipboard,
};
use pn_render::{FramePacer, PacingMode, SoftwareCompositor, WebGpuFailoverMachine};
use pn_sbc::{
    GLYPH_HEIGHT, GLYPH_WIDTH, KeyEvent, PaneId, RiskTier, SbcThemeId, WorkspaceKind,
    build_theme_palette, sbc_safety_badge, theme_swatches,
};
pub use pn_seam::{
    AirgapBadgeState, AirgapReceiptPrompt, AirgapViewModel, DTN_TELEMETRY_WIRE_BYTES,
    DtnSpoolHudView, DtnTransportMode, FrameArena, IntentQueue, PaneEpochArena,
    ProximityPairingSheet, ProximityViewModel, RadioAdvisory, RenderGuard, SeamError, UiIntent,
    sanitize_lane_b_text,
};
use pn_widgets::{
    AmbientUsageBadge, DensityProfile, EscOutcome, EscPrecedence, FidelityControlWidget,
    FocusScope, HitMap, ModalConfirmInput, PaintContext, PointerCapture, RenderContext,
    SafetyCapsuleCard, SurfaceProfile, UsageSnapshot, WidgetAction,
};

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

/// Verified optical Base45 QR `SyncFrontier` summary sheet (`ADR-0017`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpticalFrontierSheet {
    pub workspace_id: String,
    pub repo_head_short: String,
    pub frame_count: u8,
    pub signature_verified: bool,
    pub airgap_enforced: bool,
}

fn is_windows_reserved_stem(id: &str) -> bool {
    let stem = id.split('.').next().unwrap_or(id).to_ascii_uppercase();
    matches!(
        stem.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

impl OpticalFrontierSheet {
    /// Maximum number of Base45 QR frames accepted for one `SyncFrontier` sheet.
    pub const MAX_FRAME_COUNT: u8 = 8;

    fn is_safe_workspace_byte(b: u8) -> bool {
        b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b':')
    }

    /// Validates fail-closed identifiers, short hex head, and frame count bounds.
    pub fn validate(&self) -> Result<(), &'static str> {
        let ws = self.workspace_id.as_str();
        if ws.is_empty()
            || ws.len() > 64
            || ws == "."
            || ws == ".."
            || ws.starts_with('-')
            || ws.starts_with('.')
            || ws.ends_with('.')
            || ws.contains("..")
            || is_windows_reserved_stem(ws)
        {
            return Err("workspace_id must be 1..=64 safe ASCII bytes");
        }
        if !ws.bytes().all(Self::is_safe_workspace_byte) {
            return Err("workspace_id contains invalid characters");
        }
        let head = self.repo_head_short.as_str();
        if !(4..=64).contains(&head.len())
            || !head.bytes().all(|b| b.is_ascii_hexdigit())
            || !head.bytes().any(|b| b != b'0')
        {
            return Err("repo_head_short must be 4..=64 ASCII hex characters");
        }
        if self.frame_count == 0 || self.frame_count > Self::MAX_FRAME_COUNT {
            return Err("frame_count must be within 1..=8");
        }
        Ok(())
    }

    fn parse_quoted_toml_str(raw: &str) -> Result<&str, &'static str> {
        let inner = raw
            .strip_prefix('"')
            .and_then(|s| s.strip_suffix('"'))
            .ok_or("expected double-quoted TOML string")?;
        if inner.contains('"') || inner.contains('\\') {
            return Err("invalid characters inside quoted TOML string");
        }
        Ok(inner)
    }

    /// Parses strict `SyncFrontierWaterline` TOML bytes into a validated [`OpticalFrontierSheet`].
    ///
    /// Never sets `signature_verified` from `signature_hex`; callers pass verified status explicitly.
    pub fn from_waterline_toml(
        toml_bytes: &[u8],
        frame_count: u8,
        signature_verified: bool,
        airgap_enforced: bool,
    ) -> Result<Self, &'static str> {
        if toml_bytes.is_empty() || toml_bytes.len() > 24 * 1024 {
            return Err("waterline TOML size out of bounds");
        }
        let text = core::str::from_utf8(toml_bytes).map_err(|_| "waterline TOML is not UTF-8")?;
        if text
            .chars()
            .any(|ch| pn_core::is_unsafe_ui_char(ch) && !matches!(ch, '\n' | '\r' | '\t'))
        {
            return Err("waterline TOML contains unsafe control or invisible characters");
        }
        let mut version: Option<u8> = None;
        let mut workspace_id: Option<String> = None;
        let mut repo_head_oid_hex: Option<String> = None;
        let mut crdt_frontier_blake3_hex: Option<String> = None;
        let mut created_unix_secs: Option<u64> = None;
        let mut signature_hex: Option<String> = None;

        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let (key_raw, val_raw) = trimmed
                .split_once('=')
                .ok_or("malformed SyncFrontier waterline TOML line")?;
            let key = key_raw.trim();
            let val = val_raw.trim();
            match key {
                "version" => {
                    if version.is_some() {
                        return Err("duplicate version field");
                    }
                    if val.is_empty()
                        || (val.len() > 1 && val.starts_with('0'))
                        || !val.bytes().all(|b| b.is_ascii_digit())
                    {
                        return Err("invalid waterline version");
                    }
                    let v: u8 = val.parse().map_err(|_| "invalid waterline version")?;
                    if v != 1 {
                        return Err("unsupported SyncFrontier waterline version");
                    }
                    version = Some(v);
                }
                "workspace_id" => {
                    if workspace_id.is_some() {
                        return Err("duplicate workspace_id field");
                    }
                    let s = Self::parse_quoted_toml_str(val)?;
                    if s.is_empty()
                        || s.len() > 64
                        || s == "."
                        || s == ".."
                        || s.starts_with('-')
                        || s.starts_with('.')
                        || s.ends_with('.')
                        || s.contains("..")
                        || is_windows_reserved_stem(s)
                        || !s.bytes().all(Self::is_safe_workspace_byte)
                    {
                        return Err("invalid workspace_id");
                    }
                    workspace_id = Some(s.to_owned());
                }
                "repo_head_oid_hex" => {
                    if repo_head_oid_hex.is_some() {
                        return Err("duplicate repo_head_oid_hex field");
                    }
                    let s = Self::parse_quoted_toml_str(val)?;
                    if (s.len() != 40 && s.len() != 64)
                        || !s.bytes().all(|b| b.is_ascii_hexdigit())
                        || !s.bytes().any(|b| b != b'0')
                    {
                        return Err("invalid repo_head_oid_hex");
                    }
                    repo_head_oid_hex = Some(s.to_owned());
                }
                "crdt_frontier_blake3_hex" => {
                    if crdt_frontier_blake3_hex.is_some() {
                        return Err("duplicate crdt_frontier_blake3_hex field");
                    }
                    let s = Self::parse_quoted_toml_str(val)?;
                    if s.len() != 64
                        || !s.bytes().all(|b| b.is_ascii_hexdigit())
                        || !s.bytes().any(|b| b != b'0')
                    {
                        return Err("invalid crdt_frontier_blake3_hex");
                    }
                    crdt_frontier_blake3_hex = Some(s.to_owned());
                }
                "created_unix_secs" => {
                    if created_unix_secs.is_some() {
                        return Err("duplicate created_unix_secs field");
                    }
                    if val.is_empty()
                        || (val.len() > 1 && val.starts_with('0'))
                        || !val.bytes().all(|b| b.is_ascii_digit())
                    {
                        return Err("invalid created_unix_secs");
                    }
                    let ts: u64 = val.parse().map_err(|_| "invalid created_unix_secs")?;
                    if ts == 0 {
                        return Err("created_unix_secs must be positive");
                    }
                    created_unix_secs = Some(ts);
                }
                "signature_hex" => {
                    if signature_hex.is_some() {
                        return Err("duplicate signature_hex field");
                    }
                    let s = Self::parse_quoted_toml_str(val)?;
                    if (s.len() != 128 && s.len() != 6_810)
                        || !s.bytes().all(|b| b.is_ascii_hexdigit())
                        || !s.bytes().any(|b| b != b'0')
                    {
                        return Err("invalid signature_hex");
                    }
                    signature_hex = Some(s.to_owned());
                }
                _ => return Err("unknown SyncFrontier waterline field"),
            }
        }

        if version != Some(1) {
            return Err("missing SyncFrontier waterline version");
        }
        let ws = workspace_id.ok_or("missing workspace_id")?;
        let head = repo_head_oid_hex.ok_or("missing repo_head_oid_hex")?;
        let _ = crdt_frontier_blake3_hex.ok_or("missing crdt_frontier_blake3_hex")?;
        let _ = created_unix_secs.ok_or("missing created_unix_secs")?;
        if signature_verified && signature_hex.is_none() {
            return Err("missing signature_hex for verified waterline");
        }

        let sheet = Self {
            workspace_id: ws,
            repo_head_short: head[..12].to_owned(),
            frame_count,
            signature_verified,
            airgap_enforced,
        };
        sheet.validate()?;
        Ok(sheet)
    }
}

/// Operator decision on a quarantined Lane B diff review.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaneBDecision {
    Approved,
    Rejected,
}

/// Active Lane B diff quarantine state isolated behind `OverlayLayer::SafetyModal`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaneBQuarantineView {
    pub bundle_id: String,
    pub raw_bytes_stripped: bool,
    pub active: bool,
}

/// Unified error type emitted by [`PrangriWorkbench`] operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkbenchError {
    Render(RenderError),
    DisplayList(DisplayListError),
    Overlay(OverlayError),
    Seam(SeamError),
    Quarantine(QuarantineError),
    InvalidReceipt(&'static str),
    FailedToSettle { max_ticks: u32 },
}

/// Summary returned by [`PrangriWorkbench::settle_with`] and [`PrangriWorkbench::settle`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SettleReport {
    pub ticks_executed: u32,
    pub final_now_us: u64,
}

impl From<RenderError> for WorkbenchError {
    fn from(err: RenderError) -> Self {
        Self::Render(err)
    }
}

impl From<DisplayListError> for WorkbenchError {
    fn from(err: DisplayListError) -> Self {
        Self::DisplayList(err)
    }
}

impl From<OverlayError> for WorkbenchError {
    fn from(err: OverlayError) -> Self {
        Self::Overlay(err)
    }
}

impl From<SeamError> for WorkbenchError {
    fn from(err: SeamError) -> Self {
        Self::Seam(err)
    }
}

impl From<QuarantineError> for WorkbenchError {
    fn from(err: QuarantineError) -> Self {
        Self::Quarantine(err)
    }
}

impl fmt::Display for WorkbenchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Render(err) => err.fmt(f),
            Self::DisplayList(err) => err.fmt(f),
            Self::Overlay(err) => err.fmt(f),
            Self::Seam(err) => err.fmt(f),
            Self::Quarantine(err) => err.fmt(f),
            Self::InvalidReceipt(msg) => f.write_str(msg),
            Self::FailedToSettle { max_ticks } => {
                write!(f, "workbench failed to settle within {max_ticks} ticks")
            }
        }
    }
}

impl core::error::Error for WorkbenchError {}

/// Outcome of routing a pointer click through Band 2 overlays and Band 1 panes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkbenchClickResult {
    /// Click landed inside an active overlay card and stopped propagation.
    OverlayCard { id: u64, layer: OverlayLayer },
    /// Click landed on the scrim of a dismissible focus-trapping overlay and dismissed it.
    OverlayScrimDismissed { id: u64, layer: OverlayLayer },
    /// Click landed on the scrim of a sealed `SafetyModal`; modal and panes stayed unchanged.
    SafetyModalScrimAbsorbed { id: u64 },
    /// Click passed through overlays and focused a visible pane.
    PaneFocused(PaneId),
    /// Click passed through overlays without hitting a visible pane.
    ChromeOrOutside,
}

/// Telemetry emitted after one [`PrangriWorkbench::step_frame`] invocation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkbenchFrameReport {
    pub painted: bool,
    pub ops_submitted: usize,
    pub dirty_panes: u32,
    pub untouched_panes: u32,
    pub buffer_rev: u64,
    pub active_observers: usize,
    pub frame_arena_used_after_reset: usize,
    pub idle_timers: u32,
    pub webview_occluded: bool,
}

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

    /// Borrows the per-frame [`HitMap`] populated during [`Self::step_frame`].
    #[must_use]
    pub const fn hit_map(&self) -> &HitMap {
        &self.hit_map
    }

    /// Borrows the [`PointerCapture`] dead-zone and modal-cooldown state machine.
    #[must_use]
    pub const fn pointer_capture(&self) -> &PointerCapture {
        &self.pointer_capture
    }

    /// Mutably borrows the [`PointerCapture`] state machine.
    pub fn pointer_capture_mut(&mut self) -> &mut PointerCapture {
        &mut self.pointer_capture
    }

    /// Borrows the retained pane [`FocusScope`].
    #[must_use]
    pub const fn focus_scope(&self) -> &FocusScope {
        &self.focus_scope
    }

    /// Borrows the latest pull-only [`AriaMirrorSnapshot`].
    #[must_use]
    pub const fn last_aria_snapshot(&self) -> &AriaMirrorSnapshot {
        &self.last_aria_snapshot
    }

    /// Checks whether a `SafetyModal` confirm input clears the lazy `300 ms` cooldown.
    pub fn allow_modal_confirm(&mut self, input: ModalConfirmInput, now_ms: u64) -> bool {
        self.pointer_capture.allow_modal_confirm(input, now_ms)
    }

    fn sync_focus_scope(&mut self) {
        let mut widgets = Vec::with_capacity(4);
        for pane in [PaneId::Rail, PaneId::Editor, PaneId::Diff, PaneId::Terminal] {
            if self.pane_rect(pane).is_some() {
                widgets.push(WidgetId(pane as u64 + 1));
            }
        }
        self.focus_scope.set_widgets(widgets);
        let _ = self.focus_scope.focus(WidgetId(self.focused as u64 + 1));
    }

    /// Returns the active [`FidelityControlState`] from the allocation-free kernel.
    #[must_use]
    pub fn fidelity_state(&self) -> FidelityControlState {
        self.fidelity_kernel.state()
    }

    /// Returns the resolved [`FidelityEffectIntent`] from the allocation-free kernel.
    #[must_use]
    pub fn fidelity_effect_intent(&self) -> FidelityEffectIntent {
        self.fidelity_kernel.effect_intent()
    }

    /// Sets the requested [`FidelityMode`] (`Auto` or `Pinned(tier)`) and marks overlays dirty.
    pub fn set_fidelity_mode(&mut self, mode: FidelityMode, now_ms: u64) -> FidelityControlState {
        let state = self.fidelity_kernel.set_mode(mode, now_ms);
        self.chrome_dirty = true;
        self.overlay_dirty = true;
        state
    }

    /// Applies an external pressure update, scrubbing `note` via `scrub_k_inv_12` before telemetry.
    pub fn apply_external_pressure(
        &mut self,
        event: FidelityPressureEvent,
        note: &str,
        now_ms: u64,
    ) -> FidelityControlState {
        let state = self.fidelity_kernel.apply_external_pressure(event, now_ms);
        self.telemetry.record(UiTelemetryEvent {
            backend: GpuBackend::Cpu,
            adapter_name: "fidelity-pressure".to_owned(),
            is_software_fallback: event.software_fallback,
            device_lost_events: 0,
            web_gpu_fallback_reason: None,
            frame_p99_us: state.ewma_p95_us.min(u64::from(u32::MAX)) as u32,
            untouched_pane_repaints: 0,
            timestamp_ms: now_ms,
            is_startup: false,
            note: scrub_k_inv_12(note),
        });
        self.chrome_dirty = true;
        self.overlay_dirty = true;
        state
    }

    /// Switches the workbench theme and synchronizes OLED/high-contrast fidelity clamps.
    pub fn set_theme(&mut self, theme: SbcThemeId, now_ms: u64) {
        self.theme = theme;
        self.morph_snapshot.high_contrast = theme.is_high_contrast();
        self.morph_snapshot.true_black_oled = theme == SbcThemeId::ShunyaDark;
        self.last_morph_intent =
            self.morph_engine
                .evaluate(&self.morph_snapshot, &self.morph_slider, &[], now_ms);
        let snap = kernel_snapshot_for_theme(theme, TierRange::DESKTOP_HW);
        let _ = self.fidelity_kernel.update_snapshot(snap, now_ms);
        self.telemetry.record_dirty_source(DirtyReason::Theme, 0);
        self.chrome_dirty = true;
        self.overlay_dirty = true;
    }

    /// Opens the accessible fidelity slider popover inside `OverlayLayer::ContextMenu`.
    pub fn open_fidelity_popover(&mut self, bounds: Rect) -> Result<(), OverlayError> {
        let _ = self.overlays.dismiss(FIDELITY_POPOVER_OVERLAY_ID);
        self.overlays.push(OverlayEntry {
            id: FIDELITY_POPOVER_OVERLAY_ID,
            layer: OverlayLayer::ContextMenu,
            title: "Visual Fidelity".to_owned(),
            bounds,
            traps_focus: false,
        })?;
        self.fidelity_popover_open = true;
        self.telemetry
            .record_dirty_source(DirtyReason::Overlay, FIDELITY_POPOVER_OVERLAY_ID);
        self.overlay_dirty = true;
        Ok(())
    }

    /// Closes the fidelity slider popover if open.
    pub fn close_fidelity_popover(&mut self) -> bool {
        let removed = self.overlays.dismiss(FIDELITY_POPOVER_OVERLAY_ID).is_some();
        self.fidelity_popover_open = false;
        if removed {
            self.overlay_dirty = true;
        }
        removed
    }

    /// Returns the active [`FidelityProfile`] evaluated by [`MorphPolicyEngine`].
    #[must_use]
    pub const fn morph_profile(&self) -> FidelityProfile {
        self.morph_engine.active_profile()
    }

    /// Returns the most recently evaluated adaptive fidelity [`EffectIntent`].
    #[must_use]
    pub const fn morph_intent(&self) -> EffectIntent {
        self.last_morph_intent
    }

    /// Updates the Morph Level Slider and synchronizes `FramePacer` to native VRR.
    pub fn set_morph_level(&mut self, auto: bool, level_pct: u8, now_ms: u64) -> EffectIntent {
        let clamped_pct = level_pct.min(100);
        if self.morph_slider.auto != auto || self.morph_slider.level_pct != clamped_pct {
            self.morph_slider.auto = auto;
            self.morph_slider.level_pct = clamped_pct;
            self.morph_slider.preferred_profile = None;
            self.morph_engine.reset_backoff();
        }
        let intent =
            self.morph_engine
                .evaluate(&self.morph_snapshot, &self.morph_slider, &[], now_ms);
        self.morph_slider.active_profile = intent.profile;
        self.last_morph_intent = intent;
        let refresh_mhz = if self.morph_snapshot.display_refresh_mhz == 0 {
            DEFAULT_REFRESH_MHZ
        } else {
            self.morph_snapshot.display_refresh_mhz
        };
        self.pacer
            .set_mode(PacingMode::InteractiveNative { refresh_mhz });
        self.chrome_dirty = true;
        intent
    }

    /// Updates the host capability snapshot and synchronizes `FramePacer` to native VRR.
    pub fn update_morph_snapshot(
        &mut self,
        snapshot: HostCapabilitySnapshot,
        now_ms: u64,
    ) -> EffectIntent {
        self.morph_snapshot = snapshot;
        self.morph_engine.reset_backoff();
        let intent =
            self.morph_engine
                .evaluate(&self.morph_snapshot, &self.morph_slider, &[], now_ms);
        self.morph_slider.active_profile = intent.profile;
        self.last_morph_intent = intent;
        let refresh_mhz = if self.morph_snapshot.display_refresh_mhz == 0 {
            DEFAULT_REFRESH_MHZ
        } else {
            self.morph_snapshot.display_refresh_mhz
        };
        self.pacer
            .set_mode(PacingMode::InteractiveNative { refresh_mhz });
        self.chrome_dirty = true;
        intent
    }

    /// Returns the workbench surface width in pixels.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// Returns the workbench surface height in pixels.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// Borrows the display-list operations from the most recently painted frame.
    #[must_use]
    pub fn last_display_ops(&self) -> &[pn_core::TaggedOp] {
        &self.last_display_ops
    }

    /// Reports whether an airgap export receipt modal payload is currently retained.
    #[must_use]
    pub const fn airgap_pending_receipt_active(&self) -> bool {
        self.airgap_view.pending_receipt.is_some()
    }

    /// Reports whether a proximity pairing sheet modal payload is currently retained.
    #[must_use]
    pub const fn proximity_pairing_active(&self) -> bool {
        self.proximity_view.pairing_sheet.is_some()
    }

    /// Reports whether the left explorer rail is open in `IdeFull` mode.
    #[must_use]
    pub const fn left_rail_open(&self) -> bool {
        self.left_rail_open
    }

    /// Reports whether the `SafetyModal` `Escape`-blocked micro-hint is visible.
    #[must_use]
    pub const fn is_safety_esc_hint_visible(&self) -> bool {
        self.safety_esc_hint_visible
    }

    /// Returns the most recent [`A11yCommit`] emitted by workbench actions.
    #[must_use]
    pub const fn last_a11y_commit(&self) -> Option<&A11yCommit> {
        self.last_a11y_commit.as_ref()
    }

    fn record_security_event(&mut self, timestamp_ms: u64, note: impl Into<String>) {
        self.telemetry.record(UiTelemetryEvent {
            backend: GpuBackend::Cpu,
            adapter_name: "workbench".to_owned(),
            is_software_fallback: false,
            device_lost_events: 0,
            web_gpu_fallback_reason: None,
            frame_p99_us: 0,
            untouched_pane_repaints: 0,
            timestamp_ms,
            is_startup: false,
            note: note.into(),
        });
    }

    const fn risk_tier_from_code(code: u8) -> RiskTier {
        match code {
            0 => RiskTier::Low,
            1 => RiskTier::Medium,
            2 => RiskTier::High,
            _ => RiskTier::Blocked,
        }
    }

    #[must_use]
    pub const fn compositor(&self) -> &SoftwareCompositor {
        &self.compositor
    }

    pub fn compositor_mut(&mut self) -> &mut SoftwareCompositor {
        &mut self.compositor
    }

    /// Updates the frame pacer mode and purges optical scratch buffers and QR state on `Dormant0Hz`.
    pub fn set_pacing_mode(&mut self, mode: PacingMode) -> u64 {
        self.pacer.set_mode(mode);
        if mode == PacingMode::Dormant0Hz {
            let _ = self.dismiss_optical_frontier_modal();
        }
        self.compositor.on_pacing_mode_change(mode)
    }

    #[must_use]
    pub const fn pacer(&self) -> &FramePacer {
        &self.pacer
    }

    pub fn pacer_mut(&mut self) -> &mut FramePacer {
        &mut self.pacer
    }

    #[must_use]
    pub const fn failover(&self) -> &WebGpuFailoverMachine {
        &self.failover
    }

    #[must_use]
    pub const fn overlays(&self) -> &OverlayDispatcher {
        &self.overlays
    }

    #[must_use]
    pub const fn a11y(&self) -> &A11yCoalescer {
        &self.a11y
    }

    #[must_use]
    pub const fn telemetry(&self) -> &RingTelemetrySink {
        &self.telemetry
    }

    #[must_use]
    pub const fn recovery(&self) -> &GpuRecoveryController {
        &self.recovery
    }

    #[must_use]
    pub const fn viewport_reader(&self) -> &PackedViewportReader {
        &self.viewport_reader
    }

    #[must_use]
    pub const fn intents(&self) -> &IntentQueue {
        &self.intents
    }

    #[must_use]
    pub const fn render_guard(&self) -> &RenderGuard {
        &self.render_guard
    }

    #[must_use]
    pub const fn pane_epochs(&self) -> &PaneEpochArena {
        &self.pane_epochs
    }

    #[must_use]
    pub const fn focused(&self) -> PaneId {
        self.focused
    }

    #[must_use]
    pub const fn workspace(&self) -> WorkspaceKind {
        self.workspace
    }

    #[must_use]
    pub const fn theme(&self) -> SbcThemeId {
        self.theme
    }

    /// Borrows the optional ambient header usage badge.
    #[must_use]
    pub const fn usage_badge(&self) -> Option<&AmbientUsageBadge> {
        self.usage_badge.as_ref()
    }

    /// Updates the ambient token, spend, and circuit-breaker header badge.
    pub fn set_usage_snapshot(&mut self, snapshot: UsageSnapshot) {
        if let Some(badge) = &mut self.usage_badge {
            badge.update(snapshot);
        } else {
            self.usage_badge = Some(AmbientUsageBadge::new(
                AMBIENT_USAGE_BADGE_A11Y_ID,
                snapshot,
            ));
        }
        self.chrome_dirty = true;
    }

    #[must_use]
    pub const fn airgap_view(&self) -> &AirgapViewModel {
        &self.airgap_view
    }

    #[must_use]
    pub const fn proximity_view(&self) -> &ProximityViewModel {
        &self.proximity_view
    }

    fn dismiss_proximity_pairing_modal_fail_closed(&mut self) {
        if self
            .overlays
            .resolve_safety_modal(PROXIMITY_PAIRING_MODAL_ID, SafetyDecision::Deny)
            .is_some()
        {
            if !self.overlays.has_active_unminimized_safety_modal() {
                self.pointer_capture.on_safety_modal_closed();
            }
            self.safety_esc_hint_visible = false;
            self.overlay_dirty = true;
            self.dirty_panes = [true, true, true, true];
            self.telemetry
                .record_dirty_source(DirtyReason::Overlay, PROXIMITY_PAIRING_MODAL_ID);
        }
    }

    fn sanitize_single_line_badge(raw: &str) -> String {
        sanitize_lane_b_text(raw)
            .chars()
            .filter(|c| !matches!(c, '\n' | '\r' | '\t'))
            .collect()
    }

    /// Updates air-gap posture and enforces fail-closed proximity shutdown on `AirgapLocal`.
    pub fn set_airgap_view(&mut self, mut view: AirgapViewModel) {
        view.badge_label = Self::sanitize_single_line_badge(&view.badge_label);
        if view
            .pending_receipt
            .as_ref()
            .is_some_and(|r| r.validate().is_err())
        {
            view.pending_receipt = None;
        }
        self.airgap_view = view;
        let is_airgap = self.airgap_view.egress_state == AirgapBadgeState::AirgapLocal;
        if let Some(ref mut sheet) = self.optical_frontier {
            sheet.airgap_enforced = is_airgap;
        }
        if is_airgap {
            self.proximity_view = ProximityViewModel::for_airgap_override();
            self.dtn_spool_hud = DtnSpoolHudView::disabled();
            self.dismiss_proximity_pairing_modal_fail_closed();
        }
        self.chrome_dirty = true;
    }

    /// Updates proximity posture, refusing activation while `AirgapLocal` is active.
    pub fn set_proximity_view(&mut self, mut view: ProximityViewModel) {
        if self.airgap_view.egress_state == AirgapBadgeState::AirgapLocal {
            self.proximity_view = ProximityViewModel::for_airgap_override();
        } else if view.radio_active && !view.is_active_valid() {
            self.proximity_view = ProximityViewModel::disabled();
        } else {
            view.badge_label = Self::sanitize_single_line_badge(&view.badge_label);
            if !view.radio_active
                || view
                    .pairing_sheet
                    .as_ref()
                    .is_some_and(|s| s.validate().is_err())
            {
                view.pairing_sheet = None;
            }
            self.proximity_view = view;
        }
        if !self.proximity_view.is_active_valid() {
            self.dtn_spool_hud = DtnSpoolHudView::disabled();
            self.dismiss_proximity_pairing_modal_fail_closed();
        }
        self.chrome_dirty = true;
    }

    /// Returns the active DTN carrier spool HUD snapshot.
    #[must_use]
    pub const fn dtn_spool_hud(&self) -> DtnSpoolHudView {
        self.dtn_spool_hud
    }

    /// Updates the DTN carrier spool HUD, failing closed under `AirgapLocal` or inactive radio.
    pub fn set_dtn_spool_hud(&mut self, mut hud: DtnSpoolHudView) {
        if self.airgap_view.egress_state == AirgapBadgeState::AirgapLocal
            || !self.proximity_view.is_active_valid()
            || hud.transport == DtnTransportMode::Disabled
        {
            self.dtn_spool_hud = DtnSpoolHudView::disabled();
        } else if let Some(min_queued) = hud.control_bundles.checked_add(hud.bulk_bundles) {
            hud.queued_bundles = hud.queued_bundles.max(min_queued);
            self.dtn_spool_hud = hud;
        } else {
            self.dtn_spool_hud = DtnSpoolHudView::disabled();
        }
        self.chrome_dirty = true;
    }

    /// Decodes a 17-byte `shulni` binary DTN telemetry frame into the spool HUD, failing closed.
    pub fn ingest_dtn_telemetry_wire(
        &mut self,
        raw: &[u8],
    ) -> Result<DtnSpoolHudView, WorkbenchError> {
        let decoded = DtnSpoolHudView::from_binary_wire(raw).map_err(|msg| {
            self.dtn_spool_hud = DtnSpoolHudView::disabled();
            self.chrome_dirty = true;
            WorkbenchError::InvalidReceipt(msg)
        })?;
        self.set_dtn_spool_hud(decoded);
        Ok(self.dtn_spool_hud)
    }

    /// Encodes the active DTN carrier spool HUD snapshot into 17 little-endian bytes.
    pub fn dtn_spool_hud_binary_wire(
        &self,
    ) -> Result<[u8; DTN_TELEMETRY_WIRE_BYTES], WorkbenchError> {
        self.dtn_spool_hud
            .to_binary_wire()
            .map_err(WorkbenchError::InvalidReceipt)
    }

    /// Formats a compact DTN spool HUD badge when proximity radio is active.
    #[must_use]
    pub fn dtn_spool_hud_summary(&self) -> Option<String> {
        if self.airgap_view.egress_state == AirgapBadgeState::AirgapLocal
            || !self.proximity_view.is_active_valid()
        {
            return None;
        }
        self.dtn_spool_hud.summary_badge()
    }

    /// Renders the active web DTN spool HUD badge for this workbench, failing closed under `AirgapLocal`.
    #[must_use]
    pub fn render_web_dtn_spool_hud_html(&self) -> String {
        render_dtn_spool_hud_from_view(
            self.airgap_view.egress_state,
            &self.proximity_view,
            &self.dtn_spool_hud,
        )
    }

    /// Decodes a 17-byte binary DTN telemetry frame and renders strict CSP zero-JS HUD HTML.
    ///
    /// Fails closed on malformed bytes (resetting the spool HUD) and returns `""` under
    /// `AirgapLocal` or inactive proximity radio.
    pub fn ingest_dtn_telemetry_wire_html(&mut self, raw: &[u8]) -> Result<String, WorkbenchError> {
        let _ = self.ingest_dtn_telemetry_wire(raw)?;
        Ok(self.render_web_dtn_spool_hud_html())
    }

    /// Returns active posture badge labels without allowing `AIRGAP:LOCAL` and `BLE:ACTIVE` together.
    #[must_use]
    pub fn posture_badges(&self) -> Vec<&str> {
        let mut badges = Vec::with_capacity(2);
        if !self.airgap_view.badge_label.is_empty() {
            badges.push(self.airgap_view.badge_label.as_str());
        }
        if self.airgap_view.egress_state != AirgapBadgeState::AirgapLocal
            && self.proximity_view.is_active_valid()
            && !self.proximity_view.badge_label.is_empty()
        {
            badges.push(self.proximity_view.badge_label.as_str());
        }
        badges
    }

    /// Presents a `SafetyModal`-isolated offline export receipt confirmation sheet (`ADR-0007`).
    pub fn open_airgap_receipt_modal(
        &mut self,
        prompt: AirgapReceiptPrompt,
    ) -> Result<(), WorkbenchError> {
        prompt.validate().map_err(WorkbenchError::InvalidReceipt)?;
        let w = (self.width * 2 / 3).max(16);
        let h = (self.height / 2).max(16);
        let x = ((self.width.saturating_sub(w)) / 2) as i32;
        let y = ((self.height.saturating_sub(h)) / 2) as i32;
        let summary = sanitize_lane_b_text(&format!(
            "Receipt {} (expires {}s)",
            prompt.receipt_id, prompt.expires_in_secs
        ));
        let _ = self
            .overlays
            .resolve_safety_modal(AIRGAP_RECEIPT_MODAL_ID, SafetyDecision::Deny);
        self.overlays.push_safety_modal(
            OverlayEntry {
                id: AIRGAP_RECEIPT_MODAL_ID,
                layer: OverlayLayer::SafetyModal,
                title: "Airgap Export Receipt".to_owned(),
                bounds: Rect::new(x, y, w, h),
                traps_focus: true,
            },
            SafetyModalMeta {
                summary,
                risk_tier_code: RiskTier::High as u8,
                cvd_safe: self.cvd_safe,
            },
        )?;
        let _ = self.pointer_capture.on_safety_modal_mounted(0);
        self.telemetry
            .record_dirty_source(DirtyReason::Overlay, AIRGAP_RECEIPT_MODAL_ID);
        self.airgap_view.pending_receipt = Some(prompt);
        self.safety_esc_hint_visible = false;
        self.overlay_dirty = true;
        self.chrome_dirty = true;
        Ok(())
    }

    /// Presents a `SafetyModal`-isolated foreground manual proximity pairing sheet (`ADR-0007`).
    ///
    /// Fails closed (`Ok(false)`) under `AirgapLocal` or when `foreground_manual_only` is `false`.
    pub fn open_proximity_pairing_modal(
        &mut self,
        sheet: ProximityPairingSheet,
    ) -> Result<bool, WorkbenchError> {
        if self.airgap_view.egress_state == AirgapBadgeState::AirgapLocal
            || sheet.validate().is_err()
        {
            return Ok(false);
        }
        let w = (self.width * 2 / 3).max(16);
        let h = (self.height / 2).max(16);
        let x = ((self.width.saturating_sub(w)) / 2) as i32;
        let y = ((self.height.saturating_sub(h)) / 2) as i32;
        let summary = sanitize_lane_b_text(&format!(
            "Peer {} (TTL {}s)",
            sheet.peer_short_fingerprint, sheet.session_ttl_secs
        ));
        let _ = self
            .overlays
            .resolve_safety_modal(PROXIMITY_PAIRING_MODAL_ID, SafetyDecision::Deny);
        self.overlays.push_safety_modal(
            OverlayEntry {
                id: PROXIMITY_PAIRING_MODAL_ID,
                layer: OverlayLayer::SafetyModal,
                title: "Proximity Pairing".to_owned(),
                bounds: Rect::new(x, y, w, h),
                traps_focus: true,
            },
            SafetyModalMeta {
                summary,
                risk_tier_code: RiskTier::Medium as u8,
                cvd_safe: self.cvd_safe,
            },
        )?;
        let _ = self.pointer_capture.on_safety_modal_mounted(0);
        self.telemetry
            .record_dirty_source(DirtyReason::Overlay, PROXIMITY_PAIRING_MODAL_ID);
        self.proximity_view.pairing_sheet = Some(sheet);
        self.safety_esc_hint_visible = false;
        self.overlay_dirty = true;
        self.chrome_dirty = true;
        Ok(true)
    }

    /// Returns mandatory proximity disclosures only while active outside `AirgapLocal`.
    #[must_use]
    pub fn proximity_disclosure_lines(&self) -> Vec<String> {
        if self.airgap_view.egress_state == AirgapBadgeState::AirgapLocal
            || !self.proximity_view.is_active_valid()
        {
            return Vec::new();
        }
        let mut lines = vec![
            sanitize_lane_b_text(&self.proximity_view.hostname_exposure_warning),
            sanitize_lane_b_text(&self.proximity_view.controller_power_disclosure),
            sanitize_lane_b_text(&format!(
                "TTL remaining: {}s",
                self.proximity_view.ttl_remaining_secs
            )),
            sanitize_lane_b_text(&format!(
                "Fallback: {}",
                self.proximity_view.oversize_fallback_hint
            )),
        ];
        if let Some(hud) = self.dtn_spool_hud_summary() {
            lines.push(sanitize_lane_b_text(&hud));
        }
        lines
    }

    /// Writes active posture badges into `out` without allocating when `out` has capacity.
    fn write_header_badge_text_into(&self, out: &mut String) {
        out.clear();
        if !self.airgap_view.badge_label.is_empty() {
            out.push('[');
            out.push_str(&self.airgap_view.badge_label);
            out.push(']');
        }
        if self.airgap_view.egress_state != AirgapBadgeState::AirgapLocal
            && self.proximity_view.is_active_valid()
            && !self.proximity_view.badge_label.is_empty()
        {
            if !out.is_empty() {
                out.push(' ');
            }
            out.push('[');
            out.push_str(&self.proximity_view.badge_label);
            out.push(']');
        }
        if let Some(hud) = self.dtn_spool_hud_summary() {
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(&hud);
        }
        if let Some(sheet) = self
            .optical_frontier
            .as_ref()
            .filter(|s| s.validate().is_ok())
        {
            use std::fmt::Write as _;
            if !out.is_empty() {
                out.push(' ');
            }
            let sig = if sheet.signature_verified {
                "SIG:VERIFIED"
            } else {
                "SIG:UNVERIFIED"
            };
            let airgap = if sheet.airgap_enforced { " AIRGAP" } else { "" };
            let _ = write!(
                out,
                "[QR:{}/{} {sig}{airgap}] {} @ {}",
                sheet.frame_count, sheet.frame_count, sheet.workspace_id, sheet.repo_head_short
            );
        }
    }

    /// Formats active posture badges as bracketed header labels separated by a single space.
    #[must_use]
    pub fn header_badge_text(&self) -> String {
        let mut text = String::new();
        self.write_header_badge_text_into(&mut text);
        text
    }

    /// Opens a sanitized Lane B diff inside `PaneId::Diff` behind a `SafetyModal` isolation barrier.
    ///
    /// Returns `Ok(true)` when ANSI, BiDi, or control hazards were stripped from `raw_diff`.
    pub fn open_lane_b_quarantine_diff(
        &mut self,
        bundle_id: impl Into<String>,
        raw_diff: &str,
        now_ms: u64,
    ) -> Result<bool, WorkbenchError> {
        let sanitized = sanitize_lane_b_text(raw_diff);
        let raw_bytes_stripped = sanitized != raw_diff;
        let bundle_id_raw = bundle_id.into();
        let cleaned_id_full = sanitize_lane_b_text(&bundle_id_raw);
        let cleaned_single_line: String = cleaned_id_full
            .chars()
            .filter(|c| !c.is_control())
            .collect();
        if raw_bytes_stripped || cleaned_single_line != bundle_id_raw {
            self.telemetry.record_sanitized_payload();
        }
        let cleaned_id: String = cleaned_single_line.trim().chars().take(64).collect();
        let bundle_id = if cleaned_id.is_empty() {
            "unknown-bundle".to_owned()
        } else {
            cleaned_id
        };
        let w = (self.width * 2 / 3).max(16);
        let h = (self.height / 2).max(16);
        let x = ((self.width.saturating_sub(w)) / 2) as i32;
        let y = ((self.height.saturating_sub(h)) / 2) as i32;
        let _ = self
            .overlays
            .resolve_safety_modal(LANE_B_QUARANTINE_MODAL_ID, SafetyDecision::Deny);
        let alert = if raw_bytes_stripped {
            format!("Lane B diff quarantined ({bundle_id}, hazards stripped)")
        } else {
            format!("Lane B diff quarantined ({bundle_id})")
        };
        self.overlays.push_safety_modal(
            OverlayEntry {
                id: LANE_B_QUARANTINE_MODAL_ID,
                layer: OverlayLayer::SafetyModal,
                title: "Lane B Quarantine Diff".to_owned(),
                bounds: Rect::new(x, y, w, h),
                traps_focus: true,
            },
            SafetyModalMeta {
                summary: alert.clone(),
                risk_tier_code: RiskTier::High as u8,
                cvd_safe: self.cvd_safe,
            },
        )?;
        let _ = self.pointer_capture.on_safety_modal_mounted(now_ms);
        self.telemetry
            .record_dirty_source(DirtyReason::Overlay, LANE_B_QUARANTINE_MODAL_ID);
        self.set_pane_text(PaneId::Diff, sanitized);
        self.focused = PaneId::Diff;
        self.sync_focus_scope();
        self.lane_b_quarantine = Some(LaneBQuarantineView {
            bundle_id,
            raw_bytes_stripped,
            active: true,
        });
        self.safety_esc_hint_visible = false;
        self.overlay_dirty = true;
        self.chrome_dirty = true;
        self.last_a11y_commit = Some(self.a11y.push_input_update(
            LANE_B_QUARANTINE_MODAL_ID,
            A11yRole::SafetyBanner,
            "Lane B Quarantine".to_owned(),
            alert,
            now_ms,
        ));
        Ok(raw_bytes_stripped)
    }

    /// Returns the active Lane B diff quarantine state, if any.
    #[must_use]
    pub fn lane_b_quarantine_view(&self) -> Option<&LaneBQuarantineView> {
        self.lane_b_quarantine.as_ref()
    }

    /// Presents a `SafetyModal`-isolated optical `SyncFrontier` QR summary sheet (`ADR-0017`).
    ///
    /// Fails closed (`Ok(false)`) when identifiers are empty or `frame_count` is outside `1..=8`.
    pub fn open_optical_frontier_modal(
        &mut self,
        mut sheet: OpticalFrontierSheet,
        now_ms: u64,
    ) -> Result<bool, WorkbenchError> {
        if sheet.validate().is_err() {
            return Ok(false);
        }
        sheet.airgap_enforced = self.airgap_view.egress_state == AirgapBadgeState::AirgapLocal;
        let w = (self.width * 2 / 3).max(16);
        let h = (self.height / 2).max(16);
        let x = ((self.width.saturating_sub(w)) / 2) as i32;
        let y = ((self.height.saturating_sub(h)) / 2) as i32;
        let _ = self
            .overlays
            .resolve_safety_modal(OPTICAL_FRONTIER_MODAL_ID, SafetyDecision::Deny);
        let summary = sanitize_lane_b_text(&format!(
            "Optical SyncFrontier {} @ {} ({} frame(s), verified={})",
            sheet.workspace_id, sheet.repo_head_short, sheet.frame_count, sheet.signature_verified
        ));
        self.overlays.push_safety_modal(
            OverlayEntry {
                id: OPTICAL_FRONTIER_MODAL_ID,
                layer: OverlayLayer::SafetyModal,
                title: "Optical SyncFrontier QR".to_owned(),
                bounds: Rect::new(x, y, w, h),
                traps_focus: true,
            },
            SafetyModalMeta {
                summary: summary.clone(),
                risk_tier_code: RiskTier::Medium as u8,
                cvd_safe: self.cvd_safe,
            },
        )?;
        let _ = self.pointer_capture.on_safety_modal_mounted(now_ms);
        self.telemetry
            .record_dirty_source(DirtyReason::Overlay, OPTICAL_FRONTIER_MODAL_ID);
        self.optical_frontier = Some(sheet);
        self.safety_esc_hint_visible = false;
        self.overlay_dirty = true;
        self.chrome_dirty = true;
        self.last_a11y_commit = Some(self.a11y.push_input_update(
            OPTICAL_FRONTIER_MODAL_ID,
            A11yRole::ModalDialog,
            "Optical SyncFrontier QR".to_owned(),
            summary,
            now_ms,
        ));
        Ok(true)
    }

    /// Returns the active optical `SyncFrontier` QR summary sheet, if any.
    #[must_use]
    pub fn optical_frontier_sheet(&self) -> Option<&OpticalFrontierSheet> {
        self.optical_frontier.as_ref()
    }

    /// Requests a camera track for optical Base45 QR scanning (requires explicit click and permission).
    pub fn begin_optical_qr_camera_scan(
        &mut self,
        track_id: u64,
        user_clicked: bool,
        permission_granted: bool,
    ) -> Result<(), pn_web::WebErrorCode> {
        self.optical_qr_camera
            .request_track(track_id, user_clicked, permission_granted)
    }

    /// Validates and buffers one scanned optical QR frame, always stopping active camera tracks.
    pub fn ingest_optical_qr_frame(
        &mut self,
        frame: &str,
    ) -> Result<(u8, u8, bool), pn_web::WebErrorCode> {
        let progress = self
            .optical_qr_collector
            .ingest_scanned_frame(&mut self.optical_qr_camera, frame)?;
        self.overlay_dirty = true;
        self.chrome_dirty = true;
        Ok(progress)
    }

    /// Drains all collected optical QR frames in canonical `1..=total` order.
    pub fn take_completed_optical_qr_frames(
        &mut self,
    ) -> Result<Vec<String>, pn_web::WebErrorCode> {
        self.optical_qr_collector.take_ordered_frames()
    }

    /// Stops any lingering camera track and drains reassembled RFC 9285 Base45 optical QR bytes.
    pub fn take_completed_optical_qr_bytes(&mut self) -> Result<Vec<u8>, pn_web::WebErrorCode> {
        let _ = self.optical_qr_camera.stop_all_tracks();
        self.optical_qr_collector.take_reassembled_bytes()
    }

    /// Reassembles collected Base45 QR frames, parses `SyncFrontierWaterline` TOML, and opens `SafetyModal`.
    pub fn complete_optical_qr_into_modal(
        &mut self,
        signature_verified: bool,
        now_ms: u64,
    ) -> Result<bool, WorkbenchError> {
        let _ = self.optical_qr_camera.stop_all_tracks();
        let Some(frame_count) = self.optical_qr_collector.expected_total() else {
            return Err(WorkbenchError::InvalidReceipt(
                "no optical QR scan in progress",
            ));
        };
        let bytes = self
            .take_completed_optical_qr_bytes()
            .map_err(|_| WorkbenchError::InvalidReceipt("incomplete or invalid optical QR scan"))?;
        let airgap_enforced = self.airgap_view.egress_state == AirgapBadgeState::AirgapLocal;
        let sheet = OpticalFrontierSheet::from_waterline_toml(
            &bytes,
            frame_count,
            signature_verified,
            airgap_enforced,
        )
        .map_err(WorkbenchError::InvalidReceipt)?;
        self.open_optical_frontier_modal(sheet, now_ms)
    }

    /// Renders the active optical `SyncFrontier` sheet as strict CSP zero-JS HTML.
    #[must_use]
    pub fn render_optical_frontier_modal_html(&self) -> Option<String> {
        let sheet = self.optical_frontier.as_ref()?;
        pn_web::render_optical_frontier_card_html(
            &sheet.workspace_id,
            &sheet.repo_head_short,
            sheet.frame_count,
            sheet.signature_verified,
            sheet.airgap_enforced,
        )
        .ok()
    }

    /// Formats a sanitized optical `SyncFrontier` summary badge matching `srx-kit`.
    #[must_use]
    pub fn optical_frontier_badge(&self) -> Option<String> {
        let sheet = self.optical_frontier.as_ref()?;
        sheet.validate().ok()?;
        let sig = if sheet.signature_verified {
            "SIG:VERIFIED"
        } else {
            "SIG:UNVERIFIED"
        };
        let airgap = if sheet.airgap_enforced { " AIRGAP" } else { "" };
        Some(format!(
            "[QR:{}/{} {sig}{airgap}] {} @ {}",
            sheet.frame_count, sheet.frame_count, sheet.workspace_id, sheet.repo_head_short
        ))
    }

    /// Validates `SyncFrontierWaterline` TOML bytes before emitting `1..=8` Base45 QR frames.
    pub fn encode_optical_waterline_qr_frames(
        toml_bytes: &[u8],
    ) -> Result<Vec<String>, WorkbenchError> {
        let _ = OpticalFrontierSheet::from_waterline_toml(toml_bytes, 1, false, true)
            .map_err(WorkbenchError::InvalidReceipt)?;
        pn_web::encode_optical_frontier_qr_frames(toml_bytes).map_err(|_| {
            WorkbenchError::InvalidReceipt("optical QR waterline payload out of bounds")
        })
    }

    /// Stops all active QR camera tracks, clears buffered optical QR frames, and marks chrome/overlay dirty when scan state was active.
    pub fn abort_optical_qr_scan(&mut self) {
        let had_active_tracks = self.optical_qr_camera.active_track_count() > 0;
        let had_partial_frames = self.optical_qr_collector.received_count() > 0;
        let _ = self.optical_qr_camera.stop_all_tracks();
        self.optical_qr_collector.reset();
        if had_active_tracks || had_partial_frames {
            self.overlay_dirty = true;
            self.chrome_dirty = true;
            self.dirty_panes = [true, true, true, true];
            self.telemetry
                .record_dirty_source(DirtyReason::Overlay, OPTICAL_FRONTIER_MODAL_ID);
        }
    }

    /// Returns `(received_count, expected_total, is_complete)` for the optical QR scan collector.
    #[must_use]
    pub fn optical_qr_progress(&self) -> (u8, Option<u8>, bool) {
        (
            self.optical_qr_collector.received_count(),
            self.optical_qr_collector.expected_total(),
            self.optical_qr_collector.is_complete(),
        )
    }

    /// Returns the number of currently active optical QR camera tracks.
    #[must_use]
    pub fn optical_qr_active_camera_tracks(&self) -> usize {
        self.optical_qr_camera.active_track_count()
    }

    /// Resolves a `SafetyModal` by ID with explicit `Allow` or `Deny`, clearing backing state.
    pub fn resolve_safety_modal(
        &mut self,
        id: u64,
        decision: SafetyDecision,
    ) -> Option<OverlayEntry> {
        let (entry, resolved_decision) = self.overlays.resolve_safety_modal(id, decision)?;
        match id {
            LANE_B_QUARANTINE_MODAL_ID => {
                let _ = self.lane_b_quarantine.take();
                if resolved_decision == SafetyDecision::Deny {
                    self.set_pane_text(PaneId::Diff, "[Lane B diff rejected]");
                } else {
                    self.dirty_panes[PaneId::Diff as usize] = true;
                }
            }
            OPTICAL_FRONTIER_MODAL_ID => {
                self.abort_optical_qr_scan();
                let _ = self.optical_frontier.take();
            }
            AIRGAP_RECEIPT_MODAL_ID => {
                let _ = self.airgap_view.pending_receipt.take();
            }
            PROXIMITY_PAIRING_MODAL_ID => {
                let _ = self.proximity_view.pairing_sheet.take();
            }
            _ => {}
        }
        if !self.overlays.has_active_unminimized_safety_modal() {
            self.pointer_capture.on_safety_modal_closed();
        }
        self.safety_esc_hint_visible = false;
        self.overlay_dirty = true;
        self.chrome_dirty = true;
        self.dirty_panes = [true, true, true, true];
        self.telemetry.record_dirty_source(DirtyReason::Overlay, id);
        Some(entry)
    }

    /// Resolves the highest-priority active `SafetyModal` with explicit `Allow` or `Deny`.
    pub fn resolve_active_safety_modal(
        &mut self,
        decision: SafetyDecision,
    ) -> Option<OverlayEntry> {
        let id = self
            .overlays
            .top()
            .filter(|e| e.layer == OverlayLayer::SafetyModal)
            .map(|e| e.id)?;
        self.resolve_safety_modal(id, decision)
    }

    /// Re-opens the most recently minimized `SafetyModal` (Command Palette action).
    pub fn reopen_minimized_safety_modal(&mut self) -> Option<u64> {
        let id = self.overlays.restore_minimized_safety_modal()?;
        self.safety_esc_hint_visible = false;
        self.overlay_dirty = true;
        self.chrome_dirty = true;
        self.dirty_panes = [true, true, true, true];
        Some(id)
    }

    /// Dismisses the active optical `SyncFrontier` QR sheet, aborts any camera scan, and clears `SafetyModal`.
    pub fn dismiss_optical_frontier_modal(&mut self) -> Option<OpticalFrontierSheet> {
        self.abort_optical_qr_scan();
        let prev = self.optical_frontier.take()?;
        let _ = self
            .overlays
            .resolve_safety_modal(OPTICAL_FRONTIER_MODAL_ID, SafetyDecision::Deny);
        if !self.overlays.has_active_unminimized_safety_modal() {
            self.pointer_capture.on_safety_modal_closed();
        }
        self.safety_esc_hint_visible = false;
        self.overlay_dirty = true;
        self.chrome_dirty = true;
        self.dirty_panes = [true, true, true, true];
        self.telemetry
            .record_dirty_source(DirtyReason::Overlay, OPTICAL_FRONTIER_MODAL_ID);
        Some(prev)
    }

    /// Resolves the active Lane B quarantine review and dismisses its `SafetyModal` barrier.
    pub fn resolve_lane_b_quarantine(&mut self, decision: LaneBDecision) -> Option<String> {
        let view = self.lane_b_quarantine.take()?;
        let safety_decision = match decision {
            LaneBDecision::Approved => SafetyDecision::Allow,
            LaneBDecision::Rejected => SafetyDecision::Deny,
        };
        let _ = self
            .overlays
            .resolve_safety_modal(LANE_B_QUARANTINE_MODAL_ID, safety_decision);
        if decision == LaneBDecision::Rejected {
            self.set_pane_text(PaneId::Diff, "[Lane B diff rejected]");
        } else {
            self.dirty_panes[PaneId::Diff as usize] = true;
        }
        if !self.overlays.has_active_unminimized_safety_modal() {
            self.pointer_capture.on_safety_modal_closed();
        }
        self.safety_esc_hint_visible = false;
        self.overlay_dirty = true;
        self.chrome_dirty = true;
        self.dirty_panes = [true, true, true, true];
        self.telemetry
            .record_dirty_source(DirtyReason::Overlay, LANE_B_QUARANTINE_MODAL_ID);
        Some(view.bundle_id)
    }

    /// Computes non-overlapping pixel geometry for `pane` below the `16 px` header bar.
    #[must_use]
    pub fn pane_rect(&self, pane: PaneId) -> Option<Rect> {
        let body_y = HEADER_HEIGHT_PX.min(self.height);
        let body_h = self.height.saturating_sub(body_y);
        if self.width < 16 || body_h < 16 {
            return None;
        }
        let body = Rect::new(0, body_y as i32, self.width, body_h);
        match self.workspace {
            WorkspaceKind::IdeFull => {
                let (rail, main) = if self.left_rail_open {
                    let [r, m] = split_pane_rects_pair(body, FlexDirection::Row, 0.2, 0.8, 0);
                    (Some(r), m)
                } else {
                    (None, body)
                };
                let [top, term] = split_pane_rects_pair(main, FlexDirection::Column, 0.67, 0.33, 0);
                let [editor, diff] = split_pane_rects_pair(top, FlexDirection::Row, 0.5, 0.5, 0);
                match pane {
                    PaneId::Rail => rail,
                    PaneId::Editor => Some(editor),
                    PaneId::Diff => Some(diff),
                    PaneId::Terminal => Some(term),
                }
            }
            WorkspaceKind::ThreadFirst => {
                let [editor, term] =
                    split_pane_rects_pair(body, FlexDirection::Column, 0.67, 0.33, 0);
                match pane {
                    PaneId::Rail | PaneId::Diff => None,
                    PaneId::Editor => Some(editor),
                    PaneId::Terminal => Some(term),
                }
            }
        }
    }

    /// Replaces the text in `pane` in place (reusing buffer capacity) and marks only that pane dirty.
    pub fn set_pane_text_str(&mut self, pane: PaneId, text: &str) {
        let bounded = truncate_utf8_prefix(text, MAX_WORKBENCH_PANE_TEXT_BYTES);
        let slot = &mut self.pane_text[pane as usize];
        slot.clear();
        slot.push_str(bounded);
        self.dirty_panes[pane as usize] = true;
    }

    /// Replaces the text in `pane` (bounded to [`MAX_WORKBENCH_PANE_TEXT_BYTES`]) and marks only that pane dirty.
    pub fn set_pane_text(&mut self, pane: PaneId, text: impl Into<String>) {
        let mut owned = text.into();
        if owned.len() > MAX_WORKBENCH_PANE_TEXT_BYTES {
            let end = truncate_utf8_prefix(&owned, MAX_WORKBENCH_PANE_TEXT_BYTES).len();
            owned.truncate(end);
        }
        self.pane_text[pane as usize] = owned;
        self.dirty_panes[pane as usize] = true;
    }

    /// Sanitizes untrusted Lane B text before placing it into `pane`.
    pub fn set_pane_text_sanitized(&mut self, pane: PaneId, raw: &str) {
        let sanitized = sanitize_lane_b_text(raw);
        if sanitized != raw {
            self.telemetry.record_sanitized_payload();
        }
        self.set_pane_text(pane, sanitized);
    }

    /// Dispatches a keyboard chord through `KeybindingResolver` with strict `SafetyModal` isolation.
    ///
    /// While an IME preedit is active, this method drops raw `Char` input. The `Editor` pane
    /// text, the a11y commit, and `BufferRev` then stay frozen until commit or cancel.
    pub fn handle_key_chord(&mut self, chord: KeyChord, now_ms: u64) -> Option<KeyAction> {
        let ctx = if self
            .overlays
            .top()
            .is_some_and(|e| e.layer == OverlayLayer::SafetyModal)
        {
            KeyContext::SafetyModal
        } else if self.focused == PaneId::Terminal {
            KeyContext::Terminal
        } else {
            KeyContext::Editor
        };

        if let Some(action) = self.keymap.resolve(ctx, chord) {
            match action {
                KeyAction::MorphWorkspace => {
                    let next = if self.workspace == WorkspaceKind::IdeFull {
                        WorkspaceKind::ThreadFirst
                    } else {
                        WorkspaceKind::IdeFull
                    };
                    if self.intents.push(UiIntent::MorphWorkspace(next)).is_ok() {
                        let _ = self.intents.drain_with(|_| Ok(()));
                    }
                    self.morph_workspace(next);
                }
                KeyAction::OpenCommandPalette => {
                    if self.overlays.top().map(|e| e.id) != Some(COMMAND_PALETTE_OVERLAY_ID) {
                        let w = (self.width / 2).max(16);
                        let h = (self.height / 3).max(16);
                        let x = ((self.width.saturating_sub(w)) / 2) as i32;
                        let y = ((self.height.saturating_sub(h)) / 2) as i32;
                        if let Err(err) = self.overlays.push(OverlayEntry {
                            id: COMMAND_PALETTE_OVERLAY_ID,
                            layer: OverlayLayer::CommandPalette,
                            title: "Command Palette".to_owned(),
                            bounds: Rect::new(x, y, w, h),
                            traps_focus: true,
                        }) {
                            self.telemetry.record_overlay_error();
                            self.record_security_event(
                                now_ms,
                                format!("open command palette failed: {err}"),
                            );
                        } else {
                            self.overlay_dirty = true;
                        }
                    }
                }
                KeyAction::DismissOverlay => {
                    match EscPrecedence::resolve(
                        &mut self.overlays,
                        false,
                        self.render_guard.ime_preedit_active(),
                        false,
                        false,
                    ) {
                        EscOutcome::DismissedOverlay { entry, .. } => {
                            if entry.id == FIDELITY_POPOVER_OVERLAY_ID {
                                self.fidelity_popover_open = false;
                            }
                            self.overlay_dirty = true;
                            self.chrome_dirty = true;
                            self.dirty_panes = [true, true, true, true];
                            self.telemetry
                                .record_dirty_source(DirtyReason::Overlay, entry.id);
                        }
                        EscOutcome::CancelledImePreedit => {
                            self.set_ime_preedit(false);
                            self.telemetry
                                .record_dirty_source(DirtyReason::Input, PaneId::Editor as u64 + 1);
                        }
                        EscOutcome::BlockedBySafetyModal { .. } => {
                            self.safety_esc_hint_visible = true;
                            self.overlay_dirty = true;
                            self.telemetry.record_dirty_source(DirtyReason::Overlay, 0);
                            self.telemetry.record_safety_modal_esc_block();
                            self.record_security_event(now_ms, "safety modal Escape blocked");
                        }
                        EscOutcome::ClosedTransientPopover
                        | EscOutcome::ClearedFilterOrSelection
                        | EscOutcome::Unhandled => {}
                    }
                }
                KeyAction::MinimizeSafetyModal => {
                    if self.overlays.toggle_minimize_top_safety_modal().is_some() {
                        if !self.overlays.has_active_unminimized_safety_modal() {
                            self.pointer_capture.on_safety_modal_closed();
                        }
                        self.safety_esc_hint_visible = false;
                        self.overlay_dirty = true;
                        self.chrome_dirty = true;
                        self.dirty_panes = [true, true, true, true];
                        self.telemetry.record_dirty_source(DirtyReason::Overlay, 0);
                    }
                }
                KeyAction::ConfirmSafetyModal => {
                    let _ = self.resolve_active_safety_modal(SafetyDecision::Allow);
                }
                KeyAction::FocusNext => {
                    self.cycle_focus(true);
                    if self.intents.push(UiIntent::FocusPane(self.focused)).is_ok() {
                        let _ = self.intents.drain_with(|_| Ok(()));
                    }
                }
                KeyAction::FocusPrev => {
                    self.cycle_focus(false);
                    if self.intents.push(UiIntent::FocusPane(self.focused)).is_ok() {
                        let _ = self.intents.drain_with(|_| Ok(()));
                    }
                }
                KeyAction::ToggleRail => {
                    self.left_rail_open = !self.left_rail_open;
                    if self.pane_rect(self.focused).is_none() {
                        self.focused = PaneId::Editor;
                    }
                    self.chrome_dirty = true;
                    self.dirty_panes = [true, true, true, true];
                }
            }
            return Some(action);
        }

        if ctx != KeyContext::SafetyModal
            && !chord.ctrl
            && !chord.alt
            && !chord.meta
            && let KeyEvent::Char(ch) = chord.key
        {
            if self.render_guard.ime_preedit_active() {
                return None;
            }
            if pn_core::is_unsafe_ui_char(ch) {
                self.telemetry.record_sanitized_payload();
                return None;
            }
            if self.pane_text[PaneId::Editor as usize]
                .len()
                .saturating_add(ch.len_utf8())
                > MAX_WORKBENCH_PANE_TEXT_BYTES
            {
                return None;
            }
            if self
                .intents
                .push(UiIntent::InsertChar {
                    pane: PaneId::Editor,
                    col: 0,
                    row: 0,
                    ch,
                })
                .is_ok()
            {
                let _ = self.intents.drain_with(|_| Ok(()));
            }
            self.pane_text[PaneId::Editor as usize].push(ch);
            self.dirty_panes[PaneId::Editor as usize] = true;
            self.render_guard.record_edit();
            self.last_a11y_commit = Some(self.a11y.push_input_update(
                PaneId::Editor as u64 + 1,
                A11yRole::TextInput,
                "Editor".to_owned(),
                self.pane_text[PaneId::Editor as usize].clone(),
                now_ms,
            ));
        }
        None
    }

    /// Quarantines untrusted clipboard data (`INV-GUI-02`) before appending text to `Editor`.
    pub fn handle_clipboard(
        &mut self,
        payload: ClipboardPayload,
        now_ms: u64,
    ) -> Result<bool, WorkbenchError> {
        if self.lane_b_quarantine.as_ref().is_some_and(|q| q.active)
            || self.overlays.contains_layer(OverlayLayer::SafetyModal)
        {
            return Ok(false);
        }
        let sanitized = quarantine_clipboard(payload)?;
        if let SanitizedClipboard::Text(text) = sanitized {
            let remaining = MAX_WORKBENCH_PANE_TEXT_BYTES
                .saturating_sub(self.pane_text[PaneId::Editor as usize].len());
            if remaining == 0 && !text.is_empty() {
                return Ok(false);
            }
            let bounded = truncate_utf8_prefix(&text, remaining);
            self.pane_text[PaneId::Editor as usize].push_str(bounded);
            self.dirty_panes[PaneId::Editor as usize] = true;
            self.render_guard.record_edit();
            self.last_a11y_commit = Some(self.a11y.push_input_update(
                PaneId::Editor as u64 + 1,
                A11yRole::TextInput,
                "Editor".to_owned(),
                self.pane_text[PaneId::Editor as usize].clone(),
                now_ms,
            ));
            return Ok(true);
        }
        Ok(false)
    }

    /// Attaches or clears the optional `M3B` chrome bundle and marks chrome dirty.
    pub fn set_m3b_chrome(&mut self, chrome: Option<WorkbenchM3bChrome>) {
        self.m3b_chrome = chrome;
        self.chrome_dirty = true;
    }

    /// Borrows the attached `M3B` chrome bundle, if any.
    #[must_use]
    pub const fn m3b_chrome(&self) -> Option<&WorkbenchM3bChrome> {
        self.m3b_chrome.as_ref()
    }

    /// Mutably borrows the attached `M3B` chrome bundle and marks chrome dirty.
    pub fn m3b_chrome_mut(&mut self) -> Option<&mut WorkbenchM3bChrome> {
        if self.m3b_chrome.is_some() {
            self.chrome_dirty = true;
        }
        self.m3b_chrome.as_mut()
    }

    /// Returns the earliest `M3B` toast expiry deadline in ms, or `None` when idle (`0 Hz`).
    #[must_use]
    pub fn next_m3b_deadline_ms(&self) -> Option<u64> {
        self.m3b_chrome
            .as_ref()
            .and_then(WorkbenchM3bChrome::next_deadline_ms)
    }

    /// Prunes expired `M3B` toasts at monotonic `now_ms`, marking chrome dirty if any expired.
    pub fn prune_m3b_toasts(&mut self, now_ms: u64) -> bool {
        let pruned = self
            .m3b_chrome
            .as_mut()
            .is_some_and(|chrome| chrome.prune_expired(now_ms));
        if pruned {
            self.chrome_dirty = true;
        }
        pruned
    }

    /// Dispatches a normalized [`WidgetEvent`] into attached `M3B` chrome and syncs theme/CVD.
    pub fn dispatch_m3b_event(&mut self, event: &WidgetEvent, now_ms: u64) -> WidgetAction {
        let Some(chrome) = &mut self.m3b_chrome else {
            return WidgetAction::None;
        };
        let action = chrome.handle_event(event);
        let next_theme = chrome.theme_picker.selected_theme();
        let next_cvd = chrome.theme_picker.cvd_safe();
        if next_theme != self.theme {
            self.set_theme(next_theme, now_ms);
        }
        if next_cvd != self.cvd_safe {
            self.cvd_safe = next_cvd;
            self.chrome_dirty = true;
        }
        if action != WidgetAction::None {
            self.chrome_dirty = true;
        }
        action
    }

    /// Pushes an overlay entry with boundary title sanitization and marks the overlay band dirty.
    pub fn open_overlay(&mut self, mut entry: OverlayEntry) -> Result<(), WorkbenchError> {
        let cleaned = sanitize_lane_b_text(&entry.title);
        if cleaned != entry.title {
            self.telemetry.record_sanitized_payload();
            entry.title = cleaned;
        }
        let id = entry.id;
        let is_safety = entry.layer == OverlayLayer::SafetyModal;
        if let Err(err) = self.overlays.push(entry) {
            self.telemetry.record_overlay_error();
            return Err(err.into());
        }
        if is_safety {
            let _ = self.pointer_capture.on_safety_modal_mounted(0);
            if let Some(chrome) = &mut self.m3b_chrome {
                chrome.close_popups();
                self.chrome_dirty = true;
            }
        }
        self.telemetry.record_dirty_source(DirtyReason::Overlay, id);
        self.overlay_dirty = true;
        Ok(())
    }

    /// Toggles IME preedit state, freezing `BufferRev` until commit.
    pub fn set_ime_preedit(&mut self, active: bool) {
        if active {
            self.render_guard.begin_ime_preedit();
        } else {
            self.render_guard.commit_ime_preedit();
        }
        self.overlay_dirty = true;
    }

    /// Switches workspace mode while swap-reclaiming all pane observers cleanly (`VER-SURF-26`).
    pub fn morph_workspace(&mut self, next: WorkspaceKind) {
        self.workspace = next;
        let _ = self.pane_epochs.morph_workspace(next);
        for pane in [PaneId::Rail, PaneId::Editor, PaneId::Diff, PaneId::Terminal] {
            if self.pane_rect(pane).is_some() {
                let _ = self.pane_epochs.register_observer(pane);
            }
        }
        if self.pane_rect(self.focused).is_none() {
            self.focused = PaneId::Editor;
        }
        self.sync_focus_scope();
        self.telemetry.record_dirty_source(DirtyReason::Resize, 0);
        self.chrome_dirty = true;
        self.overlay_dirty = true;
        self.dirty_panes = [true, true, true, true];
    }

    /// Renders only dirty bands and panes through `SrxDisplayList`, resetting `FrameArena` to `0`.
    /// Reports whether any chrome, overlay, or pane flag currently requests a repaint.
    #[must_use]
    pub fn is_dirty(&self) -> bool {
        self.chrome_dirty || self.overlay_dirty || self.dirty_panes.iter().any(|&d| d)
    }

    /// Advances hostless frames with `on_tick` until two consecutive clean `0 Hz` idle ticks occur.
    pub fn settle_with<F>(
        &mut self,
        start_us: u64,
        max_ticks: u32,
        mut on_tick: F,
    ) -> Result<SettleReport, WorkbenchError>
    where
        F: FnMut(&mut Self, u32),
    {
        if max_ticks == 0 {
            return Err(WorkbenchError::FailedToSettle { max_ticks });
        }
        let mut now_us = start_us;
        let mut clean_streak = 0u32;
        for tick in 0..max_ticks {
            let report = self.step_frame(now_us)?;
            on_tick(self, tick);
            let any_dirty = self.is_dirty();
            let clean = !report.painted
                && report.ops_submitted == 0
                && !any_dirty
                && self.pacer.next_deadline_us(now_us, any_dirty).is_none();
            if clean {
                clean_streak = clean_streak.saturating_add(1);
                if clean_streak >= 2 {
                    return Ok(SettleReport {
                        ticks_executed: tick.saturating_add(1),
                        final_now_us: now_us,
                    });
                }
            } else {
                clean_streak = 0;
            }
            now_us = now_us.saturating_add(self.pacer.interval_us().unwrap_or(8_333));
        }
        Err(WorkbenchError::FailedToSettle { max_ticks })
    }

    /// Advances hostless frames until two consecutive clean `0 Hz` idle ticks occur.
    pub fn settle(
        &mut self,
        start_us: u64,
        max_ticks: u32,
    ) -> Result<SettleReport, WorkbenchError> {
        self.settle_with(start_us, max_ticks, |_, _| {})
    }

    pub fn step_frame(&mut self, now_us: u64) -> Result<WorkbenchFrameReport, WorkbenchError> {
        let any_dirty = self.is_dirty();
        if self.pacer.next_deadline_us(now_us, any_dirty).is_none() {
            self.render_guard.record_frame(0);
            self.frame_arena.reset();
            return Ok(WorkbenchFrameReport {
                painted: false,
                ops_submitted: 0,
                dirty_panes: 0,
                untouched_panes: 0,
                buffer_rev: self.render_guard.buffer_rev(),
                active_observers: self.pane_epochs.active_observer_count(),
                frame_arena_used_after_reset: self.frame_arena.used(),
                idle_timers: self.pacer.idle_timers(),
                webview_occluded: self.overlays.is_webview_occluded(),
            });
        }

        let _ = self.frame_arena.alloc_bytes(&now_us.to_le_bytes())?;
        let frame_res = self.paint_dirty_frame(now_us);
        self.frame_arena.reset();
        let mut report = frame_res?;
        report.frame_arena_used_after_reset = self.frame_arena.used();
        Ok(report)
    }

    fn paint_dirty_frame(&mut self, now_us: u64) -> Result<WorkbenchFrameReport, WorkbenchError> {
        let swatches = theme_swatches(self.theme);
        let palette = build_theme_palette(self.theme);
        let badge = sbc_safety_badge(self.risk_tier as u32, self.cvd_safe);

        if self.chrome_dirty {
            let mut badge_buf = core::mem::take(&mut self.header_badge_buf);
            self.write_header_badge_text_into(&mut badge_buf);
            self.header_badge_buf = badge_buf;
        }
        let pane_rects = [
            self.pane_rect(PaneId::Rail),
            self.pane_rect(PaneId::Editor),
            self.pane_rect(PaneId::Diff),
            self.pane_rect(PaneId::Terminal),
        ];

        let Self {
            compositor,
            pacer,
            overlays,
            pane_epochs,
            render_guard,
            width,
            height,
            theme,
            cvd_safe,
            risk_tier,
            workspace,
            proximity_view,
            pane_text,
            dirty_panes,
            chrome_dirty,
            overlay_dirty,
            safety_esc_hint_visible,
            last_display_ops,
            usage_badge,
            m3b_chrome,
            fidelity_kernel,
            hit_map,
            last_aria_snapshot,
            display_list,
            glyph_buf,
            shaped_runs,
            damage_buf,
            aria_builder,
            header_badge_buf,
            overlay_order_indices,
            ..
        } = self;

        hit_map.clear();
        display_list.clear();
        glyph_buf.clear();
        shaped_runs.clear();
        aria_builder.clear();
        aria_builder.set_safety_modal_active(overlays.has_active_unminimized_safety_modal());
        let render = RenderContext::new(*theme, SurfaceProfile::Desktop, *cvd_safe, now_us / 1_000);
        damage_buf.clear();
        let mut visible_count = 0u32;
        let mut repainted_panes = 0u32;

        let hdr_h = HEADER_HEIGHT_PX.min(*height);
        let badge_chars = if *chrome_dirty {
            header_badge_buf.chars().count() as u32
        } else {
            0
        };
        let badge_text_w = badge_chars.saturating_mul(GLYPH_WIDTH as u32);
        let pill_w = badge_text_w.saturating_add(4);
        let pill_h = (GLYPH_HEIGHT as u32).saturating_add(2);
        let badge_pill = if *chrome_dirty
            && !header_badge_buf.is_empty()
            && pill_w.saturating_add(4) <= *width
            && hdr_h >= pill_h
        {
            let pill_x = width.saturating_sub(pill_w.saturating_add(2)) as i32;
            let pill_y = hdr_h.saturating_sub(pill_h) / 2;
            let pill_bg = if proximity_view.radio_active {
                swatches.accent
            } else {
                palette.get(badge.border_lut_idx).unwrap_or(swatches.border)
            };
            Some((
                Rect::new(pill_x, pill_y as i32, pill_w, pill_h),
                Rect::new(
                    pill_x.saturating_add(2),
                    (pill_y as i32).saturating_add(1),
                    badge_text_w,
                    GLYPH_HEIGHT as u32,
                ),
                pill_bg,
            ))
        } else {
            None
        };

        let webview_occluded = overlays.is_webview_occluded();
        {
            let mut ctx = PaintContext::new(
                display_list,
                glyph_buf,
                shaped_runs,
                hit_map,
                Some(aria_builder),
                &render,
            );
            if *chrome_dirty {
                let full = Rect::new(0, 0, *width, *height);
                ctx.push_chrome_op(DisplayOp::FillRect {
                    rect: full,
                    color_argb: swatches.bg_canvas,
                    radius_px: 0,
                    border_width_px: 0,
                    border_argb: 0,
                })?;
                let hdr_bg = palette
                    .get(badge.bg_lut_idx)
                    .unwrap_or(swatches.bg_recessed);
                let hdr_border = palette.get(badge.border_lut_idx).unwrap_or(swatches.border);
                let hdr_rect = Rect::new(0, 0, *width, hdr_h);
                ctx.push_chrome_op(DisplayOp::FillRect {
                    rect: hdr_rect,
                    color_argb: hdr_bg,
                    radius_px: 0,
                    border_width_px: 0,
                    border_argb: 0,
                })?;
                ctx.push_chrome_op(DisplayOp::HairlineRule {
                    x0: 0,
                    y0: hdr_rect.height.saturating_sub(1) as i32,
                    x1: width.saturating_sub(1) as i32,
                    y1: hdr_rect.height.saturating_sub(1) as i32,
                    color_argb: hdr_border,
                })?;
                if let Some((pill_rect, _text_rect, pill_bg)) = badge_pill {
                    ctx.push_chrome_op(DisplayOp::FillRect {
                        rect: pill_rect,
                        color_argb: pill_bg,
                        radius_px: 2,
                        border_width_px: 0,
                        border_argb: 0,
                    })?;
                }
                damage_buf.push(full);
            }

            if let Some((_pill_rect, text_rect, pill_bg)) = badge_pill
                && let Some((glyph_offset, glyph_len)) = ctx.push_glyph_text(header_badge_buf)
            {
                ctx.push_glyph_op(DisplayOp::GlyphSlab {
                    rect: text_rect,
                    cols: badge_chars as u16,
                    rows: 1,
                    cell_w: GLYPH_WIDTH as u16,
                    cell_h: GLYPH_HEIGHT as u16,
                    fg_argb: swatches.fg_primary,
                    bg_argb: pill_bg,
                    glyph_offset,
                    glyph_len,
                })?;
            }
            if *chrome_dirty && let Some(usage) = usage_badge {
                let char_len = usage.label().chars().count().min(u32::MAX as usize) as u32;
                let right_edge = badge_pill
                    .map(|(pill_rect, _, _)| (pill_rect.x as u32).saturating_sub(4))
                    .unwrap_or(*width);
                let badge_w = char_len
                    .saturating_mul(GLYPH_WIDTH as u32)
                    .saturating_add(8)
                    .min(right_edge);
                if badge_w >= 8 {
                    let badge_x = right_edge.saturating_sub(badge_w) as i32;
                    let badge_rect = Rect::new(badge_x, 0, badge_w, hdr_h);
                    usage.paint_with_context(badge_rect, &mut ctx)?;
                }
            }
            for pane in [PaneId::Rail, PaneId::Editor, PaneId::Diff, PaneId::Terminal] {
                let Some(rect) = pane_rects[pane as usize] else {
                    continue;
                };
                visible_count = visible_count.saturating_add(1);
                let _ = ctx.register_hit(WidgetId(pane as u64 + 1), RenderBand::GlyphGrid, rect);
                if !dirty_panes[pane as usize] {
                    continue;
                }
                let text = &pane_text[pane as usize];
                if let Some((glyph_offset, glyph_len)) = ctx.push_glyph_text(text) {
                    let cols = (rect.width / (GLYPH_WIDTH as u32)).max(1) as u16;
                    let rows = (rect.height / (GLYPH_HEIGHT as u32)).max(1) as u16;
                    let bg = if pane == PaneId::Rail {
                        swatches.bg_recessed
                    } else {
                        swatches.bg_canvas
                    };
                    ctx.push_glyph_op(DisplayOp::GlyphSlab {
                        rect,
                        cols,
                        rows,
                        cell_w: GLYPH_WIDTH as u16,
                        cell_h: GLYPH_HEIGHT as u16,
                        fg_argb: swatches.fg_primary,
                        bg_argb: bg,
                        glyph_offset,
                        glyph_len,
                    })?;
                }
                damage_buf.push(rect);
                repainted_panes = repainted_panes.saturating_add(1);
                render_guard.record_pane_repaint(pane);
            }

            if render_guard.ime_preedit_active()
                && let Some(editor_rect) = pane_rects[PaneId::Editor as usize]
            {
                let u_rect = Rect::new(editor_rect.x + 2, editor_rect.y + 18, 24, 2);
                ctx.push_glyph_op(DisplayOp::ImeUnderline {
                    x: u_rect.x,
                    y: u_rect.y,
                    width: u_rect.width,
                    color_argb: swatches.accent,
                    dashed: true,
                })?;
                damage_buf.push(u_rect);
            }

            if *chrome_dirty && let Some(chrome) = m3b_chrome {
                let safety_active = overlays.has_active_unminimized_safety_modal();
                chrome.paint(
                    &mut ctx,
                    *width,
                    *height,
                    hdr_h,
                    pane_rects[PaneId::Rail as usize],
                    safety_active,
                )?;
            }

            if *overlay_dirty || !overlays.is_empty() {
                overlays.write_render_order_indices(overlay_order_indices);
                let token = ctx.begin_band2_pass(overlays)?;
                for &idx in overlay_order_indices.iter() {
                    let Some(entry) = overlays.entry_at(idx) else {
                        continue;
                    };
                    if entry.layer == OverlayLayer::SafetyModal {
                        continue;
                    }
                    if entry.layer == OverlayLayer::EmbeddedWebView && webview_occluded {
                        continue;
                    }
                    if entry.layer == OverlayLayer::ContextMenu
                        && entry.id == FIDELITY_POPOVER_OVERLAY_ID
                    {
                        let widget = FidelityControlWidget::new(
                            FIDELITY_POPOVER_OVERLAY_ID,
                            "Visual Fidelity",
                            fidelity_kernel.state(),
                            DensityProfile::for_workspace(*workspace),
                        );
                        widget.paint_with_context(entry.bounds, &token, &mut ctx)?;
                        damage_buf.push(entry.bounds);
                        continue;
                    }
                    let fill = match entry.layer {
                        OverlayLayer::CommandPalette => swatches.bg_recessed,
                        OverlayLayer::EmbeddedWebView => 0xFF18_2028,
                        _ => swatches.border,
                    };
                    if theme.allows_elevation_shadow() && !ctx.is_safety_sealed() {
                        ctx.push_band2_op(
                            &token,
                            DisplayOp::ShadowRect {
                                rect: entry.bounds,
                                spread_px: 2,
                                blur_px: 4,
                                radius_px: 0,
                                color_argb: 0x6600_0000,
                            },
                        )?;
                    }
                    ctx.push_band2_op(
                        &token,
                        DisplayOp::FillRect {
                            rect: entry.bounds,
                            color_argb: fill,
                            radius_px: 4,
                            border_width_px: 0,
                            border_argb: 0,
                        },
                    )?;
                    let _ = ctx.register_hit(WidgetId(entry.id), RenderBand::Overlay, entry.bounds);
                    damage_buf.push(entry.bounds);
                }
                for &idx in overlay_order_indices.iter() {
                    let Some(entry) = overlays.entry_at(idx) else {
                        continue;
                    };
                    if entry.layer != OverlayLayer::SafetyModal {
                        continue;
                    }
                    let (summary, tier, meta_cvd_safe) = match overlays.safety_meta(entry.id) {
                        Some(meta) => (
                            meta.summary.as_str(),
                            Self::risk_tier_from_code(meta.risk_tier_code),
                            meta.cvd_safe,
                        ),
                        None => ("", *risk_tier, *cvd_safe),
                    };
                    let mut card = SafetyCapsuleCard::new(
                        entry.id,
                        sanitize_lane_b_text(&entry.title),
                        sanitize_lane_b_text(summary),
                        tier,
                        meta_cvd_safe,
                    );
                    if *safety_esc_hint_visible {
                        let _ = card.handle_escape_blocked();
                    }
                    let _ = card.paint_with_context(entry.bounds, &token, &mut ctx)?;
                    damage_buf.push(entry.bounds);
                }
            }
            ctx.finalize()?;
        }
        aria_builder.take_into(last_aria_snapshot);
        compositor.set_glyph_buffer_str(glyph_buf);
        let ops_submitted = display_list.len();
        compositor.submit_frame(display_list, damage_buf)?;
        last_display_ops.clear();
        last_display_ops.extend_from_slice(display_list.ops());
        pacer.record_present(now_us);
        render_guard.record_frame(repainted_panes);
        *chrome_dirty = false;
        *overlay_dirty = false;
        *dirty_panes = [false, false, false, false];

        Ok(WorkbenchFrameReport {
            painted: true,
            ops_submitted,
            dirty_panes: repainted_panes,
            untouched_panes: visible_count.saturating_sub(repainted_panes),
            buffer_rev: render_guard.buffer_rev(),
            active_observers: pane_epochs.active_observer_count(),
            frame_arena_used_after_reset: 0,
            idle_timers: pacer.idle_timers(),
            webview_occluded,
        })
    }

    /// Returns the active [`pn_widgets::DensityProfile`] matching the workspace mode.
    #[must_use]
    pub const fn density_profile(&self) -> pn_widgets::DensityProfile {
        pn_widgets::DensityProfile::for_workspace(self.workspace)
    }

    /// Dismisses the top non-`SafetyModal` overlay on `Esc` (`VER-SURF-27`).
    pub fn handle_escape(&mut self) -> Option<OverlayEntry> {
        let dismissed = self.overlays.pop_protected();
        if dismissed.is_some() {
            self.overlay_dirty = true;
        }
        dismissed
    }

    /// Routes a pointer click through Band 2 overlays before Band 1 pane focus selection.
    pub fn handle_pointer_click(&mut self, x: i32, y: i32) -> WorkbenchClickResult {
        match self.overlays.dispatch_pointer_click(x, y) {
            OverlayClickOutcome::CardClicked { id, layer } => {
                WorkbenchClickResult::OverlayCard { id, layer }
            }
            OverlayClickOutcome::ScrimDismissed { id, layer } => {
                if id == FIDELITY_POPOVER_OVERLAY_ID {
                    self.fidelity_popover_open = false;
                }
                self.overlay_dirty = true;
                self.chrome_dirty = true;
                self.dirty_panes = [true, true, true, true];
                self.telemetry.record_dirty_source(DirtyReason::Overlay, id);
                WorkbenchClickResult::OverlayScrimDismissed { id, layer }
            }
            OverlayClickOutcome::ScrimBlockedSafetyModal { id } => {
                WorkbenchClickResult::SafetyModalScrimAbsorbed { id }
            }
            OverlayClickOutcome::PassThrough => {
                for pane in [PaneId::Rail, PaneId::Editor, PaneId::Diff, PaneId::Terminal] {
                    if self.pane_rect(pane).is_some_and(|r| r.contains(x, y)) {
                        self.focused = pane;
                        self.sync_focus_scope();
                        self.telemetry
                            .record_dirty_source(DirtyReason::Input, pane as u64 + 1);
                        return WorkbenchClickResult::PaneFocused(pane);
                    }
                }
                WorkbenchClickResult::ChromeOrOutside
            }
        }
    }

    /// Exports the rendered workbench surface as binary `P6` PPM bytes.
    #[must_use]
    pub fn encode_ppm(&self) -> Vec<u8> {
        self.compositor.surface().encode_ppm()
    }

    /// Returns the deterministic 64-bit FNV-1a digest of the rendered surface.
    #[must_use]
    pub fn fnv1a64(&self) -> u64 {
        self.compositor.surface().fnv1a64()
    }

    fn cycle_focus(&mut self, forward: bool) {
        let mut visible = Vec::with_capacity(4);
        for pane in [PaneId::Rail, PaneId::Editor, PaneId::Diff, PaneId::Terminal] {
            if self.pane_rect(pane).is_some() {
                visible.push(pane);
            }
        }
        if visible.is_empty() {
            return;
        }
        let pos = visible.iter().position(|&p| p == self.focused).unwrap_or(0);
        let next = if forward {
            (pos + 1) % visible.len()
        } else if pos == 0 {
            visible.len() - 1
        } else {
            pos - 1
        };
        self.focused = visible[next];
        self.sync_focus_scope();
    }
}

/// Renders the DTN spool HUD HTML badge from typed posture and telemetry views.
#[must_use]
pub fn render_dtn_spool_hud_from_view(
    egress: AirgapBadgeState,
    proximity: &ProximityViewModel,
    hud: &DtnSpoolHudView,
) -> String {
    pn_web::render_dtn_spool_hud_html(
        egress == AirgapBadgeState::AirgapLocal,
        proximity.is_active_valid(),
        hud.transport.badge_label(),
        hud.queued_bundles,
        hud.control_bundles,
        hud.bulk_bundles,
        hud.tombstones,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workbench_density_profile_and_protected_escape_follow_wave2_rules() {
        let mut wb = PrangriWorkbench::new(
            640,
            360,
            SbcThemeId::SharbhDark,
            WorkspaceKind::ThreadFirst,
            RiskTier::Low,
            false,
        )
        .unwrap_or_else(|e| panic!("workbench init failed: {e}"));
        assert_eq!(wb.density_profile(), pn_widgets::DensityProfile::Spacious);
        wb.morph_workspace(WorkspaceKind::IdeFull);
        assert_eq!(wb.density_profile(), pn_widgets::DensityProfile::Compact);

        assert!(
            wb.overlays
                .push(OverlayEntry {
                    id: 1,
                    layer: OverlayLayer::CommandPalette,
                    title: "Palette".to_owned(),
                    bounds: Rect::new(20, 20, 200, 120),
                    traps_focus: true,
                })
                .is_ok()
        );
        assert_eq!(wb.handle_escape().map(|e| e.id), Some(1));

        assert!(
            wb.overlays
                .push(OverlayEntry {
                    id: 2,
                    layer: OverlayLayer::SafetyModal,
                    title: "Approval".to_owned(),
                    bounds: Rect::new(40, 40, 220, 120),
                    traps_focus: true,
                })
                .is_ok()
        );
        assert_eq!(wb.handle_escape(), None);
        assert!(wb.overlays.contains_layer(OverlayLayer::SafetyModal));
    }

    #[test]
    fn posture_badges_default_airgap_and_enforce_airgap_override() {
        let mut wb = PrangriWorkbench::new(
            640,
            360,
            SbcThemeId::SharbhDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        )
        .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

        assert_eq!(wb.airgap_view().egress_state, AirgapBadgeState::AirgapLocal);
        assert!(!wb.proximity_view().radio_active);
        assert_eq!(wb.posture_badges(), vec!["AIRGAP:LOCAL"]);
        assert_eq!(wb.header_badge_text(), "[AIRGAP:LOCAL]");

        // Activating proximity while AirgapLocal is set must remain disabled.
        wb.set_proximity_view(ProximityViewModel::active(3_600, None));
        assert!(!wb.proximity_view().radio_active);
        assert_eq!(wb.posture_badges(), vec!["AIRGAP:LOCAL"]);

        assert!(wb.step_frame(0).is_ok());
        let hash_airgap = wb.fnv1a64();

        wb.set_airgap_view(AirgapViewModel::from_posture(
            AirgapBadgeState::LanVpnMesh,
            RadioAdvisory::Partial,
        ));
        wb.set_proximity_view(ProximityViewModel::active(1_800, None));
        assert!(wb.proximity_view().radio_active);
        assert_eq!(wb.posture_badges(), vec!["LAN:MESH", "BLE:ACTIVE"]);
        assert_eq!(wb.header_badge_text(), "[LAN:MESH] [BLE:ACTIVE]");

        assert!(wb.step_frame(20_000).is_ok());
        assert_ne!(wb.fnv1a64(), hash_airgap);

        // Returning to AirgapLocal must force proximity back to disabled.
        wb.set_airgap_view(AirgapViewModel::from_posture(
            AirgapBadgeState::AirgapLocal,
            RadioAdvisory::Clear,
        ));
        assert!(!wb.proximity_view().radio_active);
        assert_eq!(wb.posture_badges(), vec!["AIRGAP:LOCAL"]);
        assert_eq!(wb.header_badge_text(), "[AIRGAP:LOCAL]");
    }

    #[test]
    fn set_pane_text_sanitized_strips_lane_b_hazards() {
        let mut wb = PrangriWorkbench::new(
            640,
            360,
            SbcThemeId::SharbhDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        )
        .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

        wb.set_pane_text_sanitized(PaneId::Diff, "\x1b[31m+added\x1b[0m\u{202E}ok\x00");
        assert_eq!(wb.pane_text[PaneId::Diff as usize], "+addedok");
        assert!(wb.step_frame(0).is_ok());
    }

    #[test]
    fn safety_modal_isolates_receipt_and_proximity_pairing_sheets() {
        let mut wb = PrangriWorkbench::new(
            640,
            360,
            SbcThemeId::SharbhDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        )
        .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

        // Invalid receipts fail closed without pushing a SafetyModal or mutating pending_receipt.
        let base_receipt = AirgapReceiptPrompt {
            receipt_id: "rcpt-pn-1".to_owned(),
            issuer_key_id: "org-key-1".to_owned(),
            org_mdm_authorized: true,
            expires_in_secs: 600,
        };
        for bad in [
            AirgapReceiptPrompt {
                receipt_id: "   ".to_owned(),
                ..base_receipt.clone()
            },
            AirgapReceiptPrompt {
                issuer_key_id: "key\x1b[31m".to_owned(),
                ..base_receipt.clone()
            },
            AirgapReceiptPrompt {
                expires_in_secs: 0,
                ..base_receipt.clone()
            },
            AirgapReceiptPrompt {
                expires_in_secs: AirgapReceiptPrompt::MAX_EXPIRES_IN_SECS + 1,
                ..base_receipt.clone()
            },
        ] {
            assert!(matches!(
                wb.open_airgap_receipt_modal(bad),
                Err(WorkbenchError::InvalidReceipt(_))
            ));
            assert!(!wb.overlays.contains_layer(OverlayLayer::SafetyModal));
            assert!(wb.airgap_view().pending_receipt.is_none());
        }

        // Receipt sheet traps focus under SafetyModal and resists Esc dismissal.
        let receipt = base_receipt;
        assert!(wb.open_airgap_receipt_modal(receipt.clone()).is_ok());
        assert_eq!(wb.airgap_view().pending_receipt, Some(receipt));
        assert!(wb.overlays.contains_layer(OverlayLayer::SafetyModal));
        assert_eq!(wb.handle_escape(), None);
        assert_eq!(wb.overlays.pop(), None);
        assert!(
            wb.resolve_safety_modal(AIRGAP_RECEIPT_MODAL_ID, SafetyDecision::Allow)
                .is_some()
        );

        // Pairing sheet fails closed under AirgapLocal and without foreground_manual_only.
        let sheet = ProximityPairingSheet {
            peer_short_fingerprint: "ab12cd34".to_owned(),
            session_ttl_secs: 14_400,
            foreground_manual_only: true,
        };
        assert_eq!(wb.open_proximity_pairing_modal(sheet.clone()), Ok(false));
        assert!(wb.proximity_disclosure_lines().is_empty());

        wb.set_airgap_view(AirgapViewModel::from_posture(
            AirgapBadgeState::LanVpnMesh,
            RadioAdvisory::Partial,
        ));
        let non_manual = ProximityPairingSheet {
            foreground_manual_only: false,
            ..sheet.clone()
        };
        assert_eq!(wb.open_proximity_pairing_modal(non_manual), Ok(false));
        let bad_ttl = ProximityPairingSheet {
            session_ttl_secs: 0,
            ..sheet.clone()
        };
        assert_eq!(wb.open_proximity_pairing_modal(bad_ttl), Ok(false));
        let empty_fp = ProximityPairingSheet {
            peer_short_fingerprint: "   ".to_owned(),
            ..sheet.clone()
        };
        assert_eq!(wb.open_proximity_pairing_modal(empty_fp), Ok(false));
        assert_eq!(wb.open_proximity_pairing_modal(sheet.clone()), Ok(true));
        assert_eq!(wb.proximity_view().pairing_sheet, Some(sheet));
        assert_eq!(wb.handle_escape(), None);

        wb.set_proximity_view(ProximityViewModel::active(900, None));
        let lines = wb.proximity_disclosure_lines();
        assert_eq!(lines.len(), 4);
        assert!(lines[0].contains("0x2A00"));
        assert!(lines[1].contains("Bluetooth controller"));
        assert!(lines[2].contains("900s"));
        assert!(lines[3].contains("srx bundle export --change <id>"));
    }

    #[test]
    fn lane_b_quarantine_strips_hazards_blocks_clipboard_and_resolves() {
        let mut wb = PrangriWorkbench::new(
            640,
            360,
            SbcThemeId::SharbhDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        )
        .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

        let raw = "\x1b[31m+fn safe()\x1b[0m\u{202E}ok\x00";
        assert_eq!(
            wb.open_lane_b_quarantine_diff("\x1b[31mbundle-42\u{202E}", raw, 10),
            Ok(true)
        );
        assert_eq!(wb.pane_text[PaneId::Diff as usize], "+fn safe()ok");
        assert!(wb.overlays.contains_layer(OverlayLayer::SafetyModal));
        assert_eq!(wb.handle_escape(), None);
        assert_eq!(
            wb.lane_b_quarantine_view(),
            Some(&LaneBQuarantineView {
                bundle_id: "bundle-42".to_owned(),
                raw_bytes_stripped: true,
                active: true,
            })
        );

        // Clipboard paste into Editor is blocked while Lane B quarantine is active.
        assert_eq!(
            wb.handle_clipboard(ClipboardPayload::PlainText(b"blocked".to_vec()), 20),
            Ok(false)
        );
        assert!(wb.pane_text[PaneId::Editor as usize].is_empty());

        // Approve keeps sanitized diff visible and lifts the barrier.
        assert_eq!(
            wb.resolve_lane_b_quarantine(LaneBDecision::Approved),
            Some("bundle-42".to_owned())
        );
        assert!(wb.lane_b_quarantine_view().is_none());
        assert!(!wb.overlays.contains_layer(OverlayLayer::SafetyModal));
        assert_eq!(wb.pane_text[PaneId::Diff as usize], "+fn safe()ok");
        assert_eq!(
            wb.handle_clipboard(ClipboardPayload::PlainText(b"allowed".to_vec()), 30),
            Ok(true)
        );
    }

    #[test]
    fn lane_b_quarantine_diff_strips_newlines_and_tabs_from_bundle_id() {
        let mut wb = PrangriWorkbench::new(
            640,
            480,
            SbcThemeId::ShunyaDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        )
        .unwrap_or_else(|e| panic!("workbench init failed: {e}"));
        assert_eq!(
            wb.open_lane_b_quarantine_diff("bnd-1\nFAKE ALERT\t2\r", "+ok", 10),
            Ok(false)
        );
        let view = wb
            .lane_b_quarantine_view()
            .unwrap_or_else(|| panic!("expected active Lane B quarantine view"));
        assert_eq!(view.bundle_id, "bnd-1FAKE ALERT2");
        assert!(!view.bundle_id.contains(['\n', '\r', '\t']));
        let modal_summary = wb
            .overlays
            .safety_meta(LANE_B_QUARANTINE_MODAL_ID)
            .map(|m| m.summary.as_str())
            .unwrap_or("");
        assert!(!modal_summary.contains(['\n', '\r', '\t']));
        if let Some(a11y) = wb.last_a11y_commit.as_ref() {
            assert!(!a11y.text.contains(['\n', '\r', '\t']));
        }

        // Reject replaces Diff text with explicit marker.
        assert_eq!(
            wb.open_lane_b_quarantine_diff("bundle-43", "+clean", 40),
            Ok(false)
        );
        assert_eq!(
            wb.resolve_lane_b_quarantine(LaneBDecision::Rejected),
            Some("bundle-43".to_owned())
        );
        assert_eq!(
            wb.pane_text[PaneId::Diff as usize],
            "[Lane B diff rejected]"
        );
    }

    #[test]
    fn optical_frontier_modal_validates_bounds_and_enforces_airgap() {
        let mut wb = PrangriWorkbench::new(
            640,
            360,
            SbcThemeId::SharbhDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        )
        .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

        let base = OpticalFrontierSheet {
            workspace_id: "sharbh-main".to_owned(),
            repo_head_short: "e2bd4ded".to_owned(),
            frame_count: 3,
            signature_verified: true,
            airgap_enforced: false,
        };
        assert_eq!(
            wb.open_optical_frontier_modal(
                OpticalFrontierSheet {
                    frame_count: 0,
                    ..base.clone()
                },
                1
            ),
            Ok(false)
        );
        assert_eq!(
            wb.open_optical_frontier_modal(
                OpticalFrontierSheet {
                    frame_count: 9,
                    ..base.clone()
                },
                2
            ),
            Ok(false)
        );
        assert_eq!(
            wb.open_optical_frontier_modal(
                OpticalFrontierSheet {
                    workspace_id: "   ".to_owned(),
                    ..base.clone()
                },
                3
            ),
            Ok(false)
        );
        assert_eq!(
            wb.open_optical_frontier_modal(
                OpticalFrontierSheet {
                    workspace_id: "ws\x1b[31m".to_owned(),
                    ..base.clone()
                },
                3
            ),
            Ok(false)
        );
        assert_eq!(
            wb.open_optical_frontier_modal(
                OpticalFrontierSheet {
                    workspace_id: "a".repeat(65),
                    ..base.clone()
                },
                3
            ),
            Ok(false)
        );
        assert_eq!(
            wb.open_optical_frontier_modal(
                OpticalFrontierSheet {
                    repo_head_short: "xyz1".to_owned(),
                    ..base.clone()
                },
                3
            ),
            Ok(false)
        );
        assert_eq!(
            wb.open_optical_frontier_modal(
                OpticalFrontierSheet {
                    repo_head_short: "abc".to_owned(),
                    ..base.clone()
                },
                3
            ),
            Ok(false)
        );
        assert_eq!(wb.open_optical_frontier_modal(base, 4), Ok(true));
        assert!(wb.overlays.contains_layer(OverlayLayer::SafetyModal));
        assert_eq!(wb.handle_escape(), None);
        assert_eq!(
            wb.optical_frontier_sheet().map(|s| s.airgap_enforced),
            Some(true)
        );
        let dismissed = wb.dismiss_optical_frontier_modal();
        assert_eq!(dismissed.map(|s| s.frame_count), Some(3));
        assert!(wb.optical_frontier_sheet().is_none());
        assert!(!wb.overlays.contains_layer(OverlayLayer::SafetyModal));
    }

    #[test]
    fn workbench_optical_qr_scan_flow_tears_down_camera_and_collects_frames() {
        let mut wb = PrangriWorkbench::new(
            640,
            360,
            SbcThemeId::SharbhDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        )
        .unwrap_or_else(|e| panic!("new workbench failed: {e}"));
        let f1 = "SRX-FRONTIER-V1:1/2:BB8";
        let f2 = "SRX-FRONTIER-V1:2/2:%69 VD92EX0";

        // Unclicked or denied camera requests fail closed with zero active tracks.
        assert_eq!(
            wb.begin_optical_qr_camera_scan(1, false, true),
            Err(pn_web::WebErrorCode::CameraAccessAborted)
        );
        assert_eq!(
            wb.begin_optical_qr_camera_scan(1, true, false),
            Err(pn_web::WebErrorCode::CameraAccessAborted)
        );
        assert_eq!(wb.optical_qr_active_camera_tracks(), 0);

        // Out-of-order 2-frame scan stops camera track on every frame and invalid frame.
        assert_eq!(wb.begin_optical_qr_camera_scan(10, true, true), Ok(()));
        assert_eq!(wb.optical_qr_active_camera_tracks(), 1);
        assert_eq!(wb.ingest_optical_qr_frame(f2), Ok((1, 2, false)));
        assert_eq!(wb.optical_qr_active_camera_tracks(), 0);
        assert_eq!(wb.optical_qr_progress(), (1, Some(2), false));

        assert_eq!(wb.begin_optical_qr_camera_scan(11, true, true), Ok(()));
        assert_eq!(
            wb.ingest_optical_qr_frame("SRX-FRONTIER-V1:1/2:ZZZ"),
            Err(pn_web::WebErrorCode::CameraAccessAborted)
        );
        assert_eq!(wb.optical_qr_active_camera_tracks(), 0);
        assert_eq!(wb.optical_qr_progress(), (1, Some(2), false));

        assert_eq!(wb.begin_optical_qr_camera_scan(12, true, true), Ok(()));
        assert_eq!(wb.ingest_optical_qr_frame(f1), Ok((2, 2, true)));
        assert_eq!(wb.optical_qr_active_camera_tracks(), 0);
        assert_eq!(
            wb.take_completed_optical_qr_frames(),
            Ok(vec![f1.to_owned(), f2.to_owned()])
        );
        assert_eq!(wb.optical_qr_progress(), (0, None, false));

        // Dismissing the modal stops any dangling track and clears partial scan progress.
        assert_eq!(wb.begin_optical_qr_camera_scan(13, true, true), Ok(()));
        assert_eq!(wb.ingest_optical_qr_frame(f1), Ok((1, 2, false)));
        assert_eq!(wb.begin_optical_qr_camera_scan(14, true, true), Ok(()));
        assert_eq!(wb.optical_qr_active_camera_tracks(), 1);
        assert_eq!(wb.dismiss_optical_frontier_modal(), None);
        assert_eq!(wb.optical_qr_active_camera_tracks(), 0);
        assert_eq!(wb.optical_qr_progress(), (0, None, false));

        // Out-of-order frames reassemble exact binary bytes with zero active tracks.
        assert_eq!(wb.begin_optical_qr_camera_scan(15, true, true), Ok(()));
        assert_eq!(wb.ingest_optical_qr_frame(f2), Ok((1, 2, false)));
        assert_eq!(wb.begin_optical_qr_camera_scan(16, true, true), Ok(()));
        assert_eq!(wb.ingest_optical_qr_frame(f1), Ok((2, 2, true)));
        assert_eq!(wb.begin_optical_qr_camera_scan(17, true, true), Ok(()));
        assert_eq!(
            wb.take_completed_optical_qr_bytes(),
            Ok(b"ABHello!!".to_vec())
        );
        assert_eq!(wb.optical_qr_active_camera_tracks(), 0);
        assert_eq!(wb.optical_qr_progress(), (0, None, false));
    }

    #[test]
    fn workbench_completes_optical_qr_waterline_toml_into_safety_modal() {
        fn encode_base45_test(input: &[u8]) -> String {
            const ALPHABET: &[u8; 45] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";
            let mut out = String::with_capacity(input.len() * 3 / 2 + 2);
            let mut i = 0usize;
            while i + 2 <= input.len() {
                let mut val = (u32::from(input[i]) << 8) | u32::from(input[i + 1]);
                let c = val % 45;
                val /= 45;
                let d = val % 45;
                let e = val / 45;
                out.push(ALPHABET[c as usize] as char);
                out.push(ALPHABET[d as usize] as char);
                out.push(ALPHABET[e as usize] as char);
                i += 2;
            }
            if i < input.len() {
                let val = u32::from(input[i]);
                let c = val % 45;
                let d = val / 45;
                out.push(ALPHABET[c as usize] as char);
                out.push(ALPHABET[d as usize] as char);
            }
            out
        }

        let head = "0123456789abcdef0123456789abcdef01234567";
        let blake = "ab".repeat(32);
        let sig = "cd".repeat(64);
        let toml = format!(
            "version = 1\nworkspace_id = \"ws-airgap-19\"\nrepo_head_oid_hex = \"{head}\"\ncrdt_frontier_blake3_hex = \"{blake}\"\ncreated_unix_secs = 1700000000\nsignature_hex = \"{sig}\"\n"
        );
        let mid = toml.len() / 2;
        let f1 = format!(
            "SRX-FRONTIER-V1:1/2:{}",
            encode_base45_test(&toml.as_bytes()[..mid])
        );
        let f2 = format!(
            "SRX-FRONTIER-V1:2/2:{}",
            encode_base45_test(&toml.as_bytes()[mid..])
        );

        let mut wb = PrangriWorkbench::new(
            640,
            360,
            SbcThemeId::SharbhDark,
            WorkspaceKind::IdeFull,
            RiskTier::High,
            true,
        )
        .unwrap_or_else(|e| panic!("new workbench failed: {e}"));

        // No scan in progress fails closed.
        assert!(matches!(
            wb.complete_optical_qr_into_modal(true, 10),
            Err(WorkbenchError::InvalidReceipt(_))
        ));

        // Out-of-order frames parse into validated OpticalFrontierSheet inside SafetyModal.
        assert_eq!(wb.begin_optical_qr_camera_scan(1, true, true), Ok(()));
        assert_eq!(wb.ingest_optical_qr_frame(&f2), Ok((1, 2, false)));
        assert!(matches!(
            wb.complete_optical_qr_into_modal(true, 20),
            Err(WorkbenchError::InvalidReceipt(_))
        ));
        assert_eq!(wb.begin_optical_qr_camera_scan(2, true, true), Ok(()));
        assert_eq!(wb.ingest_optical_qr_frame(&f1), Ok((2, 2, true)));
        assert_eq!(wb.begin_optical_qr_camera_scan(3, true, true), Ok(()));
        assert_eq!(wb.complete_optical_qr_into_modal(true, 100), Ok(true));
        assert!(wb.overlays.contains_layer(OverlayLayer::SafetyModal));
        assert_eq!(wb.optical_qr_active_camera_tracks(), 0);
        assert_eq!(wb.optical_qr_progress(), (0, None, false));
        assert_eq!(
            wb.optical_frontier_sheet(),
            Some(&OpticalFrontierSheet {
                workspace_id: "ws-airgap-19".to_owned(),
                repo_head_short: "0123456789ab".to_owned(),
                frame_count: 2,
                signature_verified: true,
                airgap_enforced: true,
            })
        );

        // Strict TOML parser rejects bad version, duplicate key, bad OID, unknown key, and bad UTF-8.
        let bad_ver = toml.replacen("version = 1", "version = 2", 1);
        let dup_ws = format!("{toml}\nworkspace_id = \"ws-dup\"\n");
        let bad_oid = toml.replacen(head, "deadbeef", 1);
        let unknown = format!("{toml}\nextra_key = \"nope\"\n");
        for bad in [
            bad_ver.as_bytes(),
            dup_ws.as_bytes(),
            bad_oid.as_bytes(),
            unknown.as_bytes(),
            &[0xFF, 0xFE],
        ] {
            assert!(OpticalFrontierSheet::from_waterline_toml(bad, 1, false, true).is_err());
            assert!(PrangriWorkbench::encode_optical_waterline_qr_frames(bad).is_err());
        }

        // Encoder emits valid frames that round-trip back into SafetyModal.
        let encoded = PrangriWorkbench::encode_optical_waterline_qr_frames(toml.as_bytes())
            .unwrap_or_else(|e| panic!("encode waterline failed: {e}"));
        assert_eq!(encoded.len(), 1);
        assert_eq!(wb.begin_optical_qr_camera_scan(4, true, true), Ok(()));
        assert_eq!(wb.ingest_optical_qr_frame(&encoded[0]), Ok((1, 1, true)));
        assert_eq!(wb.complete_optical_qr_into_modal(true, 120), Ok(true));
        assert_eq!(
            wb.optical_frontier_sheet().map(|s| s.workspace_id.as_str()),
            Some("ws-airgap-19")
        );

        // G17.5 composite-signed (6,810 hex chars) waterline spans 3 QR V40-L frames,
        // round-trips out of order into a CSP-safe modal HTML card, and clears on Dormant0Hz.
        let g175_toml = format!(
            "version = 1\nworkspace_id = \"ws-airgap-21\"\nrepo_head_oid_hex = \"{head}\"\ncrdt_frontier_blake3_hex = \"{blake}\"\ncreated_unix_secs = 1735689600\nsignature_hex = \"{}\"\n",
            "c".repeat(6_810)
        );
        let mut g175_frames =
            PrangriWorkbench::encode_optical_waterline_qr_frames(g175_toml.as_bytes())
                .unwrap_or_else(|e| panic!("encode G17.5 waterline failed: {e}"));
        assert_eq!(g175_frames.len(), 3);
        for frame in &g175_frames {
            assert!(frame.len() <= pn_web::OPTICAL_FRONTIER_MAX_BASE45_CHARS);
        }
        g175_frames.reverse();
        wb.abort_optical_qr_scan();
        assert_eq!(wb.begin_optical_qr_camera_scan(5, true, true), Ok(()));
        for (i, frame) in g175_frames.iter().enumerate() {
            let expected_done = i + 1 == g175_frames.len();
            assert_eq!(
                wb.ingest_optical_qr_frame(frame),
                Ok(((i + 1) as u8, 3, expected_done))
            );
        }
        assert_eq!(wb.complete_optical_qr_into_modal(true, 150), Ok(true));
        let Some(card_html) = wb.render_optical_frontier_modal_html() else {
            panic!("expected rendered optical frontier modal HTML");
        };
        assert!(pn_web::validate_no_inline_style_attr(&card_html));
        assert!(card_html.contains("ws-airgap-21"));
        assert!(card_html.contains("data-frames=\"3\""));
        assert!(card_html.contains("SIG:VERIFIED"));
        assert_eq!(
            wb.optical_frontier_badge().as_deref(),
            Some("[QR:3/3 SIG:VERIFIED AIRGAP] ws-airgap-21 @ 0123456789ab")
        );
        assert_eq!(
            wb.header_badge_text(),
            "[AIRGAP:LOCAL] [QR:3/3 SIG:VERIFIED AIRGAP] ws-airgap-21 @ 0123456789ab"
        );
        wb.set_pacing_mode(PacingMode::Dormant0Hz);
        assert!(wb.render_optical_frontier_modal_html().is_none());
        assert!(wb.optical_frontier_badge().is_none());
        assert_eq!(wb.header_badge_text(), "[AIRGAP:LOCAL]");

        // Verify dismiss_optical_frontier_modal also clears header badge text.
        let single_sheet = OpticalFrontierSheet::from_waterline_toml(
            format!(
                "version = 1\nworkspace_id = \"ws-airgap-25\"\nrepo_head_oid_hex = \"{head}\"\ncrdt_frontier_blake3_hex = \"{blake}\"\ncreated_unix_secs = 1735689600\nsignature_hex = \"{}\"\n",
                "d".repeat(128)
            )
            .as_bytes(),
            1,
            true,
            true,
        )
        .unwrap_or_else(|e| panic!("build single sheet failed: {e}"));
        wb.set_pacing_mode(PacingMode::Interactive120Hz);
        assert_eq!(wb.open_optical_frontier_modal(single_sheet, 200), Ok(true));
        assert_eq!(
            wb.header_badge_text(),
            "[AIRGAP:LOCAL] [QR:1/1 SIG:VERIFIED AIRGAP] ws-airgap-25 @ 0123456789ab"
        );
        wb.dismiss_optical_frontier_modal();
        assert_eq!(wb.header_badge_text(), "[AIRGAP:LOCAL]");
    }

    #[test]
    fn dismiss_optical_and_lane_b_modals_release_pointer_capture_and_repaint_all_panes() {
        let mut wb = PrangriWorkbench::new(
            640,
            360,
            SbcThemeId::PrangriDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            true,
        )
        .unwrap_or_else(|e| panic!("workbench init failed: {e}"));
        let _ = wb.step_frame(0);

        let head = "0123456789abcdef0123456789abcdef01234567";
        let blake = "ab".repeat(32);
        let sheet = OpticalFrontierSheet::from_waterline_toml(
            format!(
                "version = 1\nworkspace_id = \"ws-dismiss-27\"\nrepo_head_oid_hex = \"{head}\"\ncrdt_frontier_blake3_hex = \"{blake}\"\ncreated_unix_secs = 1735689600\n"
            )
            .as_bytes(),
            1,
            false,
            true,
        )
        .unwrap_or_else(|e| panic!("build sheet failed: {e}"));
        assert_eq!(wb.open_optical_frontier_modal(sheet, 100), Ok(true));
        let _ = wb.step_frame(116);
        assert!(
            !wb.pointer_capture
                .allow_modal_confirm(ModalConfirmInput::PointerDown, 120)
        );
        assert!(wb.dismiss_optical_frontier_modal().is_some());
        assert!(
            wb.pointer_capture
                .allow_modal_confirm(ModalConfirmInput::PointerDown, 125)
        );
        let rep = wb
            .step_frame(133)
            .unwrap_or_else(|e| panic!("step_frame after optical dismiss failed: {e}"));
        assert!(rep.painted);
        assert_eq!(rep.dirty_panes, 4);

        assert!(
            wb.open_lane_b_quarantine_diff("bundle-27", "diff --git a/x b/x", 200)
                .is_ok()
        );
        let _ = wb.step_frame(216);
        assert!(
            !wb.pointer_capture
                .allow_modal_confirm(ModalConfirmInput::PointerDown, 220)
        );
        assert_eq!(
            wb.resolve_lane_b_quarantine(LaneBDecision::Rejected)
                .as_deref(),
            Some("bundle-27")
        );
        assert!(
            wb.pointer_capture
                .allow_modal_confirm(ModalConfirmInput::PointerDown, 225)
        );
        let rep2 = wb
            .step_frame(233)
            .unwrap_or_else(|e| panic!("step_frame after lane b dismiss failed: {e}"));
        assert!(rep2.painted);
        assert_eq!(rep2.dirty_panes, 4);
    }

    #[test]
    fn set_airgap_local_dismisses_proximity_modal_and_syncs_optical_airgap_flag() {
        let mut wb = PrangriWorkbench::new(
            640,
            360,
            SbcThemeId::PrangriDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            true,
        )
        .unwrap_or_else(|e| panic!("workbench init failed: {e}"));
        wb.set_airgap_view(AirgapViewModel::from_posture(
            AirgapBadgeState::LanVpnMesh,
            RadioAdvisory::Partial,
        ));
        wb.set_proximity_view(ProximityViewModel::active(900, None));
        let pairing = ProximityPairingSheet {
            peer_short_fingerprint: "ab12cd34".to_owned(),
            session_ttl_secs: 900,
            foreground_manual_only: true,
        };
        assert_eq!(wb.open_proximity_pairing_modal(pairing), Ok(true));
        let _ = wb.step_frame(16);
        assert!(
            !wb.pointer_capture
                .allow_modal_confirm(ModalConfirmInput::PointerDown, 20)
        );

        wb.set_airgap_view(AirgapViewModel::from_posture(
            AirgapBadgeState::AirgapLocal,
            RadioAdvisory::Partial,
        ));
        assert!(wb.proximity_view().pairing_sheet.is_none());
        assert!(!wb.overlays.contains_layer(OverlayLayer::SafetyModal));
        assert!(
            wb.pointer_capture
                .allow_modal_confirm(ModalConfirmInput::PointerDown, 25)
        );
        let rep = wb
            .step_frame(33)
            .unwrap_or_else(|e| panic!("step_frame after airgap override failed: {e}"));
        assert!(rep.painted);
        assert_eq!(rep.dirty_panes, 4);

        // Optical frontier sheet airgap_enforced flag tracks egress posture transitions.
        wb.set_airgap_view(AirgapViewModel::from_posture(
            AirgapBadgeState::LanVpnMesh,
            RadioAdvisory::Partial,
        ));
        let head = "0123456789abcdef0123456789abcdef01234567";
        let blake = "ab".repeat(32);
        let sheet = OpticalFrontierSheet::from_waterline_toml(
            format!(
                "version = 1\nworkspace_id = \"ws-sync-28\"\nrepo_head_oid_hex = \"{head}\"\ncrdt_frontier_blake3_hex = \"{blake}\"\ncreated_unix_secs = 1735689600\n"
            )
            .as_bytes(),
            1,
            false,
            true,
        )
        .unwrap_or_else(|e| panic!("build sheet failed: {e}"));
        assert_eq!(wb.open_optical_frontier_modal(sheet, 100), Ok(true));
        assert_eq!(
            wb.optical_frontier_badge().as_deref(),
            Some("[QR:1/1 SIG:UNVERIFIED] ws-sync-28 @ 0123456789ab")
        );
        wb.set_airgap_view(AirgapViewModel::from_posture(
            AirgapBadgeState::AirgapLocal,
            RadioAdvisory::Partial,
        ));
        assert!(
            wb.optical_frontier_sheet()
                .is_some_and(|s| s.airgap_enforced)
        );
        assert_eq!(
            wb.optical_frontier_badge().as_deref(),
            Some("[QR:1/1 SIG:UNVERIFIED AIRGAP] ws-sync-28 @ 0123456789ab")
        );
        assert_eq!(
            wb.header_badge_text(),
            "[AIRGAP:LOCAL] [QR:1/1 SIG:UNVERIFIED AIRGAP] ws-sync-28 @ 0123456789ab"
        );
        wb.set_airgap_view(AirgapViewModel::from_posture(
            AirgapBadgeState::LanVpnMesh,
            RadioAdvisory::Partial,
        ));
        assert!(
            wb.optical_frontier_sheet()
                .is_some_and(|s| !s.airgap_enforced)
        );
        assert_eq!(
            wb.optical_frontier_badge().as_deref(),
            Some("[QR:1/1 SIG:UNVERIFIED] ws-sync-28 @ 0123456789ab")
        );
    }

    #[test]
    fn waterline_toml_rejects_signed_ints_padded_workspace_invisibles_and_unsigned_verified() {
        let head = "0123456789abcdef0123456789abcdef01234567";
        let blake = "ab".repeat(32);
        let sig = "cd".repeat(64);
        let unsigned_toml = format!(
            "version = 1\nworkspace_id = \"ws-1\"\nrepo_head_oid_hex = \"{head}\"\ncrdt_frontier_blake3_hex = \"{blake}\"\ncreated_unix_secs = 1700000000\n"
        );
        let signed_toml = format!("{unsigned_toml}signature_hex = \"{sig}\"\n");

        // Verified flag without signature_hex must fail closed.
        assert!(
            OpticalFrontierSheet::from_waterline_toml(unsigned_toml.as_bytes(), 1, true, true)
                .is_err()
        );
        assert!(
            OpticalFrontierSheet::from_waterline_toml(unsigned_toml.as_bytes(), 1, false, true)
                .is_ok()
        );

        let plus_ver = signed_toml.replacen("version = 1", "version = +1", 1);
        let leading_zero_ver = signed_toml.replacen("version = 1", "version = 01", 1);
        let plus_ts = signed_toml.replacen(
            "created_unix_secs = 1700000000",
            "created_unix_secs = +1700000000",
            1,
        );
        let leading_zero_ts = signed_toml.replacen(
            "created_unix_secs = 1700000000",
            "created_unix_secs = 01700000000",
            1,
        );
        let padded_ws =
            signed_toml.replacen("workspace_id = \"ws-1\"", "workspace_id = \" ws-1 \"", 1);
        let bidi_ws = format!("{signed_toml}# \u{202E}spoof\n");
        let nul_line = format!("{signed_toml}# \0nul\n");
        let zwsp_line = format!("{signed_toml}# \u{200B}zwsp\n");
        let vs16_line = format!("{signed_toml}# \u{FE0F}vs16\n");
        let filler_line = format!("{signed_toml}# \u{3164}filler\n");
        for bad in [
            plus_ver.as_bytes(),
            leading_zero_ver.as_bytes(),
            plus_ts.as_bytes(),
            leading_zero_ts.as_bytes(),
            padded_ws.as_bytes(),
            bidi_ws.as_bytes(),
            nul_line.as_bytes(),
            zwsp_line.as_bytes(),
            vs16_line.as_bytes(),
            filler_line.as_bytes(),
        ] {
            assert!(
                OpticalFrontierSheet::from_waterline_toml(bad, 1, true, true).is_err(),
                "expected rejection for adversarial waterline TOML"
            );
        }
    }

    #[test]
    fn dtn_spool_hud_fails_closed_under_airgap_and_renders_transport_modes() {
        let mut wb = PrangriWorkbench::new(
            640,
            360,
            SbcThemeId::SharbhDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        )
        .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

        wb.set_dtn_spool_hud(DtnSpoolHudView {
            transport: DtnTransportMode::L2capCoc,
            queued_bundles: 5,
            control_bundles: 2,
            bulk_bundles: 3,
            tombstones: 1,
        });
        assert_eq!(wb.dtn_spool_hud(), DtnSpoolHudView::disabled());
        assert_eq!(wb.dtn_spool_hud_summary(), None);

        wb.set_airgap_view(AirgapViewModel::from_posture(
            AirgapBadgeState::LanVpnMesh,
            RadioAdvisory::Partial,
        ));
        wb.set_proximity_view(ProximityViewModel::active(1_800, None));
        wb.set_dtn_spool_hud(DtnSpoolHudView {
            transport: DtnTransportMode::Gatt,
            queued_bundles: 1,
            control_bundles: 2,
            bulk_bundles: 1,
            tombstones: 4,
        });
        assert_eq!(wb.dtn_spool_hud().queued_bundles, 3);
        assert_eq!(
            wb.dtn_spool_hud_summary().as_deref(),
            Some("[BLE:GATT] q=3 ctrl=2 bulk=1 tomb=4")
        );
        assert_eq!(
            wb.header_badge_text(),
            "[LAN:MESH] [BLE:ACTIVE] [BLE:GATT] q=3 ctrl=2 bulk=1 tomb=4"
        );

        wb.set_dtn_spool_hud(DtnSpoolHudView {
            transport: DtnTransportMode::L2capCoc,
            queued_bundles: 6,
            control_bundles: 1,
            bulk_bundles: 2,
            tombstones: 3,
        });
        assert_eq!(
            wb.dtn_spool_hud_summary().as_deref(),
            Some("[BLE:L2CAP] q=6 ctrl=1 bulk=2 tomb=3")
        );
        assert_eq!(
            wb.header_badge_text(),
            "[LAN:MESH] [BLE:ACTIVE] [BLE:L2CAP] q=6 ctrl=1 bulk=2 tomb=3"
        );

        wb.set_proximity_view(ProximityViewModel::disabled());
        assert_eq!(wb.dtn_spool_hud(), DtnSpoolHudView::disabled());
        assert_eq!(wb.dtn_spool_hud_summary(), None);

        wb.set_proximity_view(ProximityViewModel::active(900, None));
        wb.set_dtn_spool_hud(DtnSpoolHudView {
            transport: DtnTransportMode::L2capCoc,
            queued_bundles: 2,
            control_bundles: 1,
            bulk_bundles: 1,
            tombstones: 0,
        });
        assert!(wb.dtn_spool_hud_summary().is_some());

        wb.set_airgap_view(AirgapViewModel::from_posture(
            AirgapBadgeState::AirgapLocal,
            RadioAdvisory::Clear,
        ));
        assert_eq!(wb.dtn_spool_hud(), DtnSpoolHudView::disabled());
        assert_eq!(wb.dtn_spool_hud_summary(), None);
        assert_eq!(wb.header_badge_text(), "[AIRGAP:LOCAL]");
        assert_eq!(wb.render_web_dtn_spool_hud_html(), "");

        let wire_l2cap: [u8; DTN_TELEMETRY_WIRE_BYTES] =
            [2, 5, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0, 1, 0, 0, 0];
        // Under AirgapLocal, binary wire HUD stays empty fail-closed.
        assert_eq!(
            wb.ingest_dtn_telemetry_wire_html(&wire_l2cap),
            Ok(String::new())
        );
        wb.set_airgap_view(AirgapViewModel::from_posture(
            AirgapBadgeState::LanVpnMesh,
            RadioAdvisory::Clear,
        ));
        wb.set_proximity_view(ProximityViewModel::disabled());
        // With radio inactive, binary wire HUD stays empty fail-closed.
        assert_eq!(
            wb.ingest_dtn_telemetry_wire_html(&wire_l2cap),
            Ok(String::new())
        );
        wb.set_proximity_view(ProximityViewModel::active(900, None));
        let Ok(hud_html) = wb.ingest_dtn_telemetry_wire_html(&wire_l2cap) else {
            panic!("expected valid L2CAP HUD HTML from wire");
        };
        assert!(pn_web::validate_no_inline_style_attr(&hud_html));
        assert_eq!(
            hud_html,
            "<span class=\"pn-dtn-hud\" data-transport=\"L2CAP\">[BLE:L2CAP] q=5 ctrl=2 bulk=3 tomb=1</span>"
        );
        assert!(
            wb.ingest_dtn_telemetry_wire_html(&wire_l2cap[..16])
                .is_err()
        );
        assert_eq!(wb.dtn_spool_hud(), DtnSpoolHudView::disabled());

        // Typed wire parsing and web HUD adapter fail closed under AirgapLocal/disabled radio.
        let active_prox = ProximityViewModel::active(3_600, None);
        let disabled_prox = ProximityViewModel::disabled();
        let l2cap_hud = DtnSpoolHudView::from_wire(Some("l2cap_coc"), 5, 2, 3, 1);
        let invalid_hud = DtnSpoolHudView::from_wire(Some("invalid_rf"), 5, 2, 3, 1);
        assert_eq!(invalid_hud, DtnSpoolHudView::disabled());
        assert_eq!(
            render_dtn_spool_hud_from_view(AirgapBadgeState::AirgapLocal, &active_prox, &l2cap_hud),
            ""
        );
        assert_eq!(
            render_dtn_spool_hud_from_view(
                AirgapBadgeState::LanVpnMesh,
                &disabled_prox,
                &l2cap_hud
            ),
            ""
        );
        assert_eq!(
            render_dtn_spool_hud_from_view(
                AirgapBadgeState::LanVpnMesh,
                &active_prox,
                &invalid_hud
            ),
            ""
        );
        assert_eq!(
            render_dtn_spool_hud_from_view(AirgapBadgeState::LanVpnMesh, &active_prox, &l2cap_hud),
            "<span class=\"pn-dtn-hud\" data-transport=\"L2CAP\">[BLE:L2CAP] q=5 ctrl=2 bulk=3 tomb=1</span>"
        );
        wb.set_airgap_view(AirgapViewModel::from_posture(
            AirgapBadgeState::LanVpnMesh,
            RadioAdvisory::Active,
        ));
        wb.set_proximity_view(active_prox);
        wb.set_dtn_spool_hud(l2cap_hud);
        assert_eq!(
            wb.render_web_dtn_spool_hud_html(),
            "<span class=\"pn-dtn-hud\" data-transport=\"L2CAP\">[BLE:L2CAP] q=5 ctrl=2 bulk=3 tomb=1</span>"
        );
    }

    #[test]
    fn workbench_ingests_binary_dtn_telemetry_wire_and_fails_closed() {
        let mut wb = PrangriWorkbench::new(
            640,
            360,
            SbcThemeId::SharbhDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        )
        .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

        let mut frame = [0u8; DTN_TELEMETRY_WIRE_BYTES];
        frame[0] = 2; // L2CAP CoC
        frame[1..5].copy_from_slice(&5u32.to_le_bytes());
        frame[5..9].copy_from_slice(&2u32.to_le_bytes());
        frame[9..13].copy_from_slice(&3u32.to_le_bytes());
        frame[13..17].copy_from_slice(&1u32.to_le_bytes());

        // Under default AirgapLocal, valid wire fails closed to disabled.
        assert_eq!(
            wb.ingest_dtn_telemetry_wire(&frame),
            Ok(DtnSpoolHudView::disabled())
        );
        assert_eq!(wb.header_badge_text(), "[AIRGAP:LOCAL]");
        assert_eq!(
            wb.dtn_spool_hud_binary_wire(),
            Ok([0u8; DTN_TELEMETRY_WIRE_BYTES])
        );

        // Under LanVpnMesh with disabled radio, valid wire also stays disabled.
        wb.set_airgap_view(AirgapViewModel::from_posture(
            AirgapBadgeState::LanVpnMesh,
            RadioAdvisory::Active,
        ));
        assert_eq!(
            wb.ingest_dtn_telemetry_wire(&frame),
            Ok(DtnSpoolHudView::disabled())
        );

        // Active proximity accepts canonical 17-byte frame and round-trips identically.
        wb.set_proximity_view(ProximityViewModel::active(1_800, None));
        let expected = DtnSpoolHudView {
            transport: DtnTransportMode::L2capCoc,
            queued_bundles: 5,
            control_bundles: 2,
            bulk_bundles: 3,
            tombstones: 1,
        };
        assert_eq!(wb.ingest_dtn_telemetry_wire(&frame), Ok(expected));
        assert!(
            wb.header_badge_text()
                .contains("[BLE:L2CAP] q=5 ctrl=2 bulk=3 tomb=1")
        );
        assert_eq!(
            wb.render_web_dtn_spool_hud_html(),
            "<span class=\"pn-dtn-hud\" data-transport=\"L2CAP\">[BLE:L2CAP] q=5 ctrl=2 bulk=3 tomb=1</span>"
        );
        assert_eq!(wb.dtn_spool_hud_binary_wire(), Ok(frame));

        // Corrupted frames return Err and reset active HUD to disabled (fail-closed).
        let mut bad_mode = frame;
        bad_mode[0] = 9;
        let mut bad_disabled = [0u8; DTN_TELEMETRY_WIRE_BYTES];
        bad_disabled[1..5].copy_from_slice(&1u32.to_le_bytes());
        let mut bad_queued = frame;
        bad_queued[1..5].copy_from_slice(&4u32.to_le_bytes());
        for bad in [
            &frame[..16],
            &bad_mode[..],
            &bad_disabled[..],
            &bad_queued[..],
        ] {
            assert!(wb.ingest_dtn_telemetry_wire(&frame).is_ok());
            assert!(matches!(
                wb.ingest_dtn_telemetry_wire(bad),
                Err(WorkbenchError::InvalidReceipt(_))
            ));
            assert_eq!(wb.dtn_spool_hud(), DtnSpoolHudView::disabled());
        }
    }

    #[test]
    fn phase0_safety_modal_escape_minimize_rail_toggle_and_a11y_roles() {
        let mut wb = PrangriWorkbench::new(
            640,
            360,
            SbcThemeId::ShunyaDark,
            WorkspaceKind::IdeFull,
            RiskTier::High,
            true,
        )
        .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

        // ToggleRail is independent of MorphWorkspace.
        assert!(wb.left_rail_open());
        assert!(wb.pane_rect(PaneId::Rail).is_some());
        assert_eq!(
            wb.handle_key_chord(KeyChord::ctrl(KeyEvent::Char('b')), 1),
            Some(KeyAction::ToggleRail)
        );
        assert!(!wb.left_rail_open());
        assert_eq!(wb.workspace(), WorkspaceKind::IdeFull);
        assert!(wb.pane_rect(PaneId::Rail).is_none());

        // Open Lane B quarantine SafetyModal and verify SafetyBanner A11y role retained.
        assert_eq!(
            wb.open_lane_b_quarantine_diff("bundle-99", "\x1b[31m+patch", 10),
            Ok(true)
        );
        assert_eq!(
            wb.last_a11y_commit().map(|c| c.role),
            Some(A11yRole::SafetyBanner)
        );
        assert_eq!(
            wb.telemetry().security_counters().sanitized_payload_count,
            1
        );

        // Escape cannot dismiss SafetyModal even with a lower-layer Tooltip pushed afterward.
        assert!(
            wb.open_overlay(OverlayEntry {
                id: 777,
                layer: OverlayLayer::Tooltip,
                title: "Hint".to_owned(),
                bounds: Rect::new(10, 10, 100, 30),
                traps_focus: false,
            })
            .is_ok()
        );
        assert_eq!(
            wb.handle_key_chord(KeyChord::plain(KeyEvent::Escape), 20),
            Some(KeyAction::DismissOverlay)
        );
        assert!(wb.overlays.contains_layer(OverlayLayer::SafetyModal));
        assert!(wb.is_safety_esc_hint_visible());
        assert_eq!(
            wb.telemetry().security_counters().safety_modal_esc_blocks,
            1
        );
        assert!(!wb.telemetry().events().is_empty());

        // Alt+A minimizes SafetyModal while keeping quarantine clipboard blocking active.
        assert_eq!(
            wb.handle_key_chord(KeyChord::alt(KeyEvent::Char('a')), 30),
            Some(KeyAction::MinimizeSafetyModal)
        );
        assert!(wb.overlays.has_minimized_safety_modal());
        assert!(!wb.is_safety_esc_hint_visible());
        assert_eq!(
            wb.handle_clipboard(ClipboardPayload::PlainText(b"blocked".to_vec()), 35),
            Ok(false)
        );

        // Reopen restores SafetyModal; Allow resolves backing state so paste succeeds.
        assert_eq!(
            wb.reopen_minimized_safety_modal(),
            Some(LANE_B_QUARANTINE_MODAL_ID)
        );
        assert_eq!(
            wb.handle_key_chord(KeyChord::plain(KeyEvent::Enter), 40),
            Some(KeyAction::ConfirmSafetyModal)
        );
        assert!(wb.lane_b_quarantine_view().is_none());
        assert_eq!(
            wb.handle_clipboard(ClipboardPayload::PlainText(b"ok".to_vec()), 50),
            Ok(true)
        );
        assert!(wb.step_frame(100_000).is_ok());
    }

    #[test]
    fn workbench_morph_level_steps_and_syncs_uncapped_240hz_pacer() {
        let mut wb = PrangriWorkbench::new(
            640,
            400,
            SbcThemeId::SharbhDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        )
        .unwrap_or_else(|e| panic!("init workbench: {e}"));
        let snap = HostCapabilitySnapshot {
            display_refresh_mhz: 240_000,
            gpu_kind: pn_core::GpuAdapterKind::Discrete,
            power_source: pn_core::PowerSource::Ac,
            thermal_state: pn_core::ThermalLevel::Nominal,
            remote_session: pn_core::RemoteKind::Local,
            health: pn_core::ProbeHealthMap::all_live(),
            ..HostCapabilitySnapshot::default()
        };

        let _ = wb.update_morph_snapshot(snap, 0);
        assert_eq!(
            wb.pacer().mode(),
            PacingMode::InteractiveNative {
                refresh_mhz: 240_000
            }
        );
        assert_eq!(wb.pacer().interval_us(), Some(4_166));

        let flat = wb.set_morph_level(false, 0, 1_000);
        assert_eq!(flat.profile, FidelityProfile::Flat);
        assert_eq!(wb.morph_profile(), FidelityProfile::Flat);

        let _ = wb.set_morph_level(false, 50, 2_000);
        let balanced = wb.set_morph_level(false, 50, 7_500);
        assert_eq!(balanced.profile, FidelityProfile::Balanced);

        let _ = wb.set_morph_level(false, 100, 8_000);
        let _ = wb.set_morph_level(false, 100, 14_000);
        let _ = wb.set_morph_level(false, 100, 15_000);
        let optical = wb.set_morph_level(false, 100, 21_000);
        assert_eq!(optical.profile, FidelityProfile::Optical);
        assert_eq!(wb.morph_intent().effect_mix_bps, 10_000);
    }

    #[test]
    fn workbench_pressure_popover_theme_sync_and_sealed_safety() {
        let mut wb = PrangriWorkbench::new(
            640,
            400,
            SbcThemeId::PrangriDark,
            WorkspaceKind::IdeFull,
            RiskTier::High,
            true,
        )
        .unwrap_or_else(|e| panic!("init failed: {e}"));
        let st = wb.apply_external_pressure(
            FidelityPressureEvent {
                host_ceiling: Some(pn_core::HostPolicyCeiling {
                    max_tier: FidelityProfile::F3,
                    domain_id: 1,
                    reason_code: 9,
                }),
                pressure_active: true,
                ..FidelityPressureEvent::default()
            },
            "token=sk-1234567890abcdef1234567890",
            20,
        );
        assert_eq!(st.effective, FidelityProfile::F3);
        assert!(
            st.clamp_mask
                .contains(pn_core::FidelityClampMask::HOST_POLICY)
        );
        assert_eq!(st.oscillation_level, 0);
        assert!(!st.session_latched);
        assert!(
            !wb.telemetry()
                .events()
                .iter()
                .any(|e| e.note.contains("sk-123456"))
        );

        let pinned = wb.set_fidelity_mode(FidelityMode::Pinned(FidelityProfile::F2), 40);
        assert_eq!(pinned.effective, FidelityProfile::F2);
        assert!(wb.open_fidelity_popover(Rect::new(20, 20, 260, 64)).is_ok());
        assert!(wb.overlays().contains_layer(OverlayLayer::ContextMenu));
        assert!(wb.step_frame(50_000).is_ok());
        assert!(wb.close_fidelity_popover());

        wb.set_theme(SbcThemeId::ShunyaDark, 60);
        assert_eq!(
            wb.fidelity_state().backdrop,
            pn_core::EffectiveBackdropPresentation::OpaqueOccluded
        );
        assert!(
            wb.open_overlay(OverlayEntry {
                id: 777,
                layer: OverlayLayer::SafetyModal,
                title: "Approval".to_owned(),
                bounds: Rect::new(40, 40, 320, 120),
                traps_focus: true,
            })
            .is_ok()
        );
        assert!(wb.step_frame(80_000).is_ok());
    }

    #[test]
    fn workbench_dormant_0hz_purges_phase_b_optical_scratch() {
        let Ok(mut wb) = PrangriWorkbench::new(
            64,
            48,
            SbcThemeId::SharbhDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        ) else {
            panic!("workbench init failed");
        };
        wb.compositor_mut().optical_mut().set_phase_b_enabled(true);
        let list = SrxDisplayList::new();
        let intent = pn_core::EffectIntent {
            profile: FidelityProfile::Optical,
            effect_mix_bps: pn_core::EFFECT_MIX_FULL_BPS,
            blur_enabled: true,
            shadow_enabled: true,
            motion_horizon_ms: 280,
            shader_pass: pn_core::ShaderPassId::None,
            color_space: pn_core::DisplayColorSpace::DisplayP3,
        };
        let outcome = wb.compositor_mut().apply_optical_modal_blur(
            &list,
            &intent,
            Rect::new(8, 8, 32, 24),
            0x4010_1824,
            85,
            10,
        );
        assert!(matches!(
            outcome,
            pn_render::OpticalPassOutcome::Executed { .. }
        ));
        assert!(wb.compositor().optical().budget().allocated_bytes() > 0);
        assert!(wb.compositor().optical().scratch_capacity_bytes() > 0);

        let freed = wb.set_pacing_mode(PacingMode::Dormant0Hz);
        assert!(freed > 0);
        assert_eq!(wb.pacer().mode(), PacingMode::Dormant0Hz);
        assert_eq!(wb.compositor().optical().budget().allocated_bytes(), 0);
        assert_eq!(wb.compositor().optical().scratch_capacity_bytes(), 0);
    }

    #[test]
    fn safety_modal_blocks_clipboard_and_hiding_focused_pane_realigns_focus() {
        let mut wb = PrangriWorkbench::new(
            640,
            360,
            SbcThemeId::PrangriDark,
            WorkspaceKind::IdeFull,
            RiskTier::High,
            true,
        )
        .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

        // Focus left rail, then toggle rail closed: focus must realign to visible Editor.
        let rail_rect = wb
            .pane_rect(PaneId::Rail)
            .unwrap_or_else(|| panic!("rail rect expected"));
        assert_eq!(
            wb.handle_pointer_click(rail_rect.x + 2, rail_rect.y + 2),
            WorkbenchClickResult::PaneFocused(PaneId::Rail)
        );
        assert_eq!(wb.focused(), PaneId::Rail);
        assert_eq!(
            wb.handle_key_chord(KeyChord::ctrl(KeyEvent::Char('b')), 1),
            Some(KeyAction::ToggleRail)
        );
        assert_eq!(wb.focused(), PaneId::Editor);

        // Focus Diff, then morph to ThreadFirst: focus must realign to Editor.
        let diff_rect = wb
            .pane_rect(PaneId::Diff)
            .unwrap_or_else(|| panic!("diff rect expected"));
        assert_eq!(
            wb.handle_pointer_click(diff_rect.x + 2, diff_rect.y + 2),
            WorkbenchClickResult::PaneFocused(PaneId::Diff)
        );
        wb.morph_workspace(WorkspaceKind::ThreadFirst);
        assert_eq!(wb.focused(), PaneId::Editor);

        // Any active SafetyModal (not just Lane B quarantine) must block clipboard paste.
        assert!(
            wb.open_overlay(OverlayEntry {
                id: 888,
                layer: OverlayLayer::SafetyModal,
                title: "Export Approval".to_owned(),
                bounds: Rect::new(40, 40, 320, 120),
                traps_focus: true,
            })
            .is_ok()
        );
        assert_eq!(
            wb.handle_clipboard(ClipboardPayload::PlainText(b"blocked".to_vec()), 10),
            Ok(false)
        );
    }

    #[test]
    fn workbench_bounds_pane_text_and_blocks_unsafe_key_chars() {
        let mut wb = PrangriWorkbench::new(
            640,
            360,
            SbcThemeId::PrangriDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        )
        .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

        // Multi-byte UTF-8 truncation preserves scalar boundaries.
        let multibyte = "é".repeat(MAX_WORKBENCH_PANE_TEXT_BYTES);
        wb.set_pane_text(PaneId::Editor, multibyte);
        assert!(wb.pane_text[PaneId::Editor as usize].len() <= MAX_WORKBENCH_PANE_TEXT_BYTES);
        assert_eq!(wb.pane_text[PaneId::Editor as usize].len() % 2, 0);

        // Unsafe key characters are rejected and counted in security telemetry.
        let before_sanitized = wb.telemetry().security_counters().sanitized_payload_count;
        let before_rev = wb.render_guard().buffer_rev();
        for bad in ['\x1b', '\0', '\u{202E}', '\u{E0041}'] {
            assert_eq!(
                wb.handle_key_chord(KeyChord::plain(KeyEvent::Char(bad)), 1),
                None
            );
        }
        assert_eq!(
            wb.telemetry().security_counters().sanitized_payload_count,
            before_sanitized + 4
        );
        assert_eq!(wb.render_guard().buffer_rev(), before_rev);

        // Keystroke and clipboard append fail closed at MAX_WORKBENCH_PANE_TEXT_BYTES.
        wb.set_pane_text(
            PaneId::Editor,
            "a".repeat(MAX_WORKBENCH_PANE_TEXT_BYTES - 1),
        );
        assert_eq!(
            wb.handle_clipboard(ClipboardPayload::PlainText(b"xyz".to_vec()), 2),
            Ok(true)
        );
        assert_eq!(
            wb.pane_text[PaneId::Editor as usize].len(),
            MAX_WORKBENCH_PANE_TEXT_BYTES
        );
        assert_eq!(
            wb.handle_clipboard(ClipboardPayload::PlainText(b"more".to_vec()), 3),
            Ok(false)
        );
        assert_eq!(
            wb.handle_key_chord(KeyChord::plain(KeyEvent::Char('q')), 4),
            None
        );
        assert_eq!(
            wb.pane_text[PaneId::Editor as usize].len(),
            MAX_WORKBENCH_PANE_TEXT_BYTES
        );
    }

    #[test]
    fn handle_key_chord_suppresses_raw_char_while_ime_preedit_is_active() {
        let mut wb = PrangriWorkbench::new(
            640,
            360,
            SbcThemeId::PrangriDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        )
        .unwrap_or_else(|e| panic!("workbench init failed: {e}"));
        wb.set_pane_text(PaneId::Editor, "x");
        wb.set_ime_preedit(true);
        let rev_before = wb.render_guard().buffer_rev();
        assert!(wb.last_a11y_commit().is_none());

        // A raw Char during composition leaves pane text, a11y, and BufferRev untouched.
        assert_eq!(
            wb.handle_key_chord(KeyChord::plain(KeyEvent::Char('a')), 1),
            None
        );
        assert_eq!(wb.pane_text[PaneId::Editor as usize], "x");
        assert!(wb.last_a11y_commit().is_none());
        assert_eq!(wb.render_guard().buffer_rev(), rev_before);
        assert!(wb.render_guard().ime_preedit_active());

        // Commit ends composition and advances BufferRev exactly once.
        wb.set_ime_preedit(false);
        assert!(!wb.render_guard().ime_preedit_active());
        assert_eq!(wb.render_guard().buffer_rev(), rev_before + 1);

        // After commit the same Char lands exactly once and emits one TextInput update.
        assert_eq!(
            wb.handle_key_chord(KeyChord::plain(KeyEvent::Char('a')), 2),
            None
        );
        assert_eq!(wb.pane_text[PaneId::Editor as usize], "xa");
        assert_eq!(wb.render_guard().buffer_rev(), rev_before + 2);
        assert!(matches!(
            wb.last_a11y_commit(),
            Some(c) if c.role == A11yRole::TextInput && c.text == "xa" && c.timestamp_ms == 2
        ));
    }

    #[test]
    fn step_frame_resets_frame_arena_after_paint_and_rejects_undersized_arena() {
        let mut wb = PrangriWorkbench::new(
            640,
            360,
            SbcThemeId::PrangriDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        )
        .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

        wb.frame_arena = FrameArena::new(8);
        let rep = wb
            .step_frame(16_667)
            .unwrap_or_else(|e| panic!("step_frame failed: {e}"));
        assert!(rep.painted);
        assert_eq!(rep.frame_arena_used_after_reset, 0);
        assert_eq!(wb.frame_arena.used(), 0);

        wb.set_pane_text(PaneId::Editor, "dirty");
        wb.frame_arena = FrameArena::new(4);
        assert_eq!(
            wb.step_frame(33_334),
            Err(WorkbenchError::Seam(SeamError::OutOfMemory))
        );
        assert_eq!(wb.frame_arena.used(), 0);
    }

    #[test]
    fn m3a_workbench_wires_paint_context_glyph_grid_ime_hit_map_and_dirty_reason() {
        let Ok(mut wb) = PrangriWorkbench::new(
            640,
            360,
            SbcThemeId::PrangriDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        ) else {
            panic!("workbench init failed");
        };
        wb.set_ime_preedit(true);
        assert!(wb.step_frame(1_000).is_ok());
        assert!(
            wb.last_display_ops()
                .iter()
                .any(|t| t.band == RenderBand::GlyphGrid
                    && matches!(t.op, DisplayOp::ImeUnderline { .. }))
        );
        assert!(!wb.last_display_ops().iter().any(
            |t| t.band == RenderBand::Overlay && matches!(t.op, DisplayOp::ImeUnderline { .. })
        ));
        assert!(!wb.hit_map().is_empty());
        assert_eq!(
            wb.focus_scope().focused(),
            Some(WidgetId(PaneId::Editor as u64 + 1))
        );

        wb.set_theme(SbcThemeId::ShunyaDark, 50);
        assert_eq!(wb.telemetry().last_dirty_reason(), DirtyReason::Theme);

        assert!(
            wb.open_overlay(OverlayEntry {
                id: 999,
                layer: OverlayLayer::SafetyModal,
                title: "Confirm M3A".to_owned(),
                bounds: Rect::new(20, 20, 300, 120),
                traps_focus: true,
            })
            .is_ok()
        );
        assert_eq!(wb.telemetry().last_dirty_reason(), DirtyReason::Overlay);
        assert!(wb.pointer_capture().modal_cooldown_until_ms().is_some());
        assert!(!wb.allow_modal_confirm(ModalConfirmInput::KeyConfirm, 100));
        assert!(wb.allow_modal_confirm(ModalConfirmInput::KeyConfirm, 300));
        assert!(wb.step_frame(20_000).is_ok());
        assert!(wb.last_aria_snapshot().safety_modal_active);
        assert!(!wb.last_aria_snapshot().nodes.is_empty());
    }

    #[test]
    fn settle_enforces_two_clean_ticks_zero_limit_and_oscillating_dirty_rejection() {
        let Ok(mut wb) = PrangriWorkbench::new(
            320,
            240,
            SbcThemeId::PrangriDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        ) else {
            panic!("workbench init");
        };
        assert_eq!(
            wb.settle(0, 0),
            Err(WorkbenchError::FailedToSettle { max_ticks: 0 })
        );
        let settled = wb.settle(0, 6);
        assert!(matches!(settled, Ok(r) if r.ticks_executed == 3 && r.final_now_us == 16_666));

        let err = wb.settle_with(100_000, 6, |w, tick| {
            if tick % 2 == 0 {
                w.chrome_dirty = true;
            }
        });
        assert_eq!(err, Err(WorkbenchError::FailedToSettle { max_ticks: 6 }));
    }

    #[test]
    fn set_proximity_view_disabled_dismisses_pairing_modal_fail_closed() {
        let mut wb = PrangriWorkbench::new(
            640,
            360,
            SbcThemeId::PrangriDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        )
        .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

        wb.set_airgap_view(AirgapViewModel::from_posture(
            AirgapBadgeState::LanVpnMesh,
            RadioAdvisory::Clear,
        ));
        wb.set_proximity_view(ProximityViewModel::active(900, None));
        wb.set_dtn_spool_hud(DtnSpoolHudView {
            transport: DtnTransportMode::L2capCoc,
            queued_bundles: 3,
            control_bundles: 1,
            bulk_bundles: 2,
            tombstones: 0,
        });
        let optical = OpticalFrontierSheet {
            workspace_id: "sharbh-main".to_owned(),
            repo_head_short: "e2bd4ded".to_owned(),
            frame_count: 3,
            signature_verified: true,
            airgap_enforced: false,
        };
        assert_eq!(wb.open_optical_frontier_modal(optical, 1), Ok(true));
        let sheet = ProximityPairingSheet {
            peer_short_fingerprint: "ab12cd34".to_owned(),
            session_ttl_secs: 900,
            foreground_manual_only: true,
        };
        assert_eq!(wb.open_proximity_pairing_modal(sheet.clone()), Ok(true));
        assert!(wb.pointer_capture().modal_cooldown_until_ms().is_some());
        wb.overlay_dirty = false;
        wb.dirty_panes = [false; 4];

        // Disabling radio while optical_frontier_modal is also mounted dismisses only the
        // pairing modal, disables DTN HUD, preserves the zero-RF optical frontier sheet,
        // repaints all panes, and keeps pointer capture held for the optical SafetyModal.
        wb.set_proximity_view(ProximityViewModel::disabled());
        assert!(
            wb.overlays
                .resolve_safety_modal(PROXIMITY_PAIRING_MODAL_ID, SafetyDecision::Deny)
                .is_none()
        );
        assert!(wb.overlays.has_active_unminimized_safety_modal());
        assert!(wb.pointer_capture().modal_cooldown_until_ms().is_some());
        assert!(wb.overlay_dirty);
        assert_eq!(wb.dirty_panes, [true, true, true, true]);
        assert_eq!(wb.dtn_spool_hud(), DtnSpoolHudView::disabled());
        assert!(wb.optical_frontier_sheet().is_some());
        assert_eq!(wb.telemetry().last_dirty_reason(), DirtyReason::Overlay);

        // When PROXIMITY_PAIRING_MODAL_ID is the sole SafetyModal, disabling radio releases
        // pointer capture cleanly.
        assert!(wb.dismiss_optical_frontier_modal().is_some());
        wb.set_proximity_view(ProximityViewModel::active(900, None));
        assert_eq!(wb.open_proximity_pairing_modal(sheet.clone()), Ok(true));
        assert!(wb.pointer_capture().modal_cooldown_until_ms().is_some());
        wb.overlay_dirty = false;
        wb.dirty_panes = [false; 4];
        wb.set_proximity_view(ProximityViewModel::disabled());
        assert!(
            wb.overlays
                .resolve_safety_modal(PROXIMITY_PAIRING_MODAL_ID, SafetyDecision::Deny)
                .is_none()
        );
        assert!(!wb.overlays.has_active_unminimized_safety_modal());
        assert!(wb.pointer_capture().modal_cooldown_until_ms().is_none());
        assert!(wb.overlay_dirty);
        assert_eq!(wb.dirty_panes, [true, true, true, true]);
        assert_eq!(wb.telemetry().last_dirty_reason(), DirtyReason::Overlay);

        // When another SafetyModal (AIRGAP_RECEIPT_MODAL_ID) remains mounted, pointer capture stays held.
        wb.set_proximity_view(ProximityViewModel::active(900, None));
        assert_eq!(wb.open_proximity_pairing_modal(sheet), Ok(true));
        let receipt = AirgapReceiptPrompt {
            receipt_id: "rcpt-pn-2".to_owned(),
            issuer_key_id: "org-key-1".to_owned(),
            org_mdm_authorized: true,
            expires_in_secs: 600,
        };
        assert!(wb.open_airgap_receipt_modal(receipt).is_ok());
        wb.set_proximity_view(ProximityViewModel::disabled());
        assert!(
            wb.overlays
                .resolve_safety_modal(PROXIMITY_PAIRING_MODAL_ID, SafetyDecision::Deny)
                .is_none()
        );
        assert!(wb.overlays.has_active_unminimized_safety_modal());
        assert!(wb.pointer_capture().modal_cooldown_until_ms().is_some());
        assert!(wb.airgap_view().pending_receipt.is_some());
    }

    #[test]
    fn proximity_disclosure_lines_sanitize_hazards_and_include_active_dtn_hud() {
        let mut wb = PrangriWorkbench::new(
            640,
            360,
            SbcThemeId::PrangriDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        )
        .unwrap_or_else(|e| panic!("workbench init failed: {e}"));
        wb.set_airgap_view(AirgapViewModel::from_posture(
            AirgapBadgeState::LanVpnMesh,
            RadioAdvisory::Clear,
        ));
        let mut dirty_prox = ProximityViewModel::active(900, None);
        dirty_prox.hostname_exposure_warning =
            "\x1b[31mBLE 0x2A00\u{202E} exposed\x1b[0m".to_owned();
        dirty_prox.oversize_fallback_hint = "srx bundle\u{202E} export".to_owned();
        wb.set_proximity_view(dirty_prox);
        let lines = wb.proximity_disclosure_lines();
        assert_eq!(lines.len(), 4);
        assert_eq!(lines[0], "BLE 0x2A00 exposed");
        assert_eq!(lines[3], "Fallback: srx bundle export");

        wb.set_dtn_spool_hud(DtnSpoolHudView {
            transport: DtnTransportMode::L2capCoc,
            queued_bundles: 5,
            control_bundles: 2,
            bulk_bundles: 3,
            tombstones: 1,
        });
        let lines_with_hud = wb.proximity_disclosure_lines();
        assert_eq!(lines_with_hud.len(), 5);
        assert_eq!(lines_with_hud[4], "[BLE:L2CAP] q=5 ctrl=2 bulk=3 tomb=1");

        // Direct mutation of airgap_view to AirgapLocal still suppresses BLE badges and disclosures.
        wb.airgap_view =
            AirgapViewModel::from_posture(AirgapBadgeState::AirgapLocal, RadioAdvisory::Clear);
        assert!(wb.proximity_disclosure_lines().is_empty());
        assert!(!wb.posture_badges().contains(&"BLE:ACTIVE"));
        assert!(!wb.header_badge_text().contains("BLE:ACTIVE"));

        wb.set_airgap_view(AirgapViewModel::from_posture(
            AirgapBadgeState::LanVpnMesh,
            RadioAdvisory::Clear,
        ));
        wb.set_proximity_view(ProximityViewModel::disabled());
        assert!(wb.proximity_disclosure_lines().is_empty());
        assert!(!wb.posture_badges().contains(&"BLE:ACTIVE"));
        assert!(!wb.header_badge_text().contains("BLE:ACTIVE"));
    }

    #[test]
    fn reopening_airgap_receipt_or_proximity_pairing_modal_deduplicates_stack() {
        let mut wb = PrangriWorkbench::new(
            640,
            360,
            SbcThemeId::PrangriDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        )
        .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

        let r1 = AirgapReceiptPrompt {
            receipt_id: "rcpt-dup-1".to_owned(),
            issuer_key_id: "org-key-1".to_owned(),
            org_mdm_authorized: true,
            expires_in_secs: 600,
        };
        let r2 = AirgapReceiptPrompt {
            receipt_id: "rcpt-dup-2".to_owned(),
            ..r1.clone()
        };
        assert!(wb.open_airgap_receipt_modal(r1).is_ok());
        assert!(wb.open_airgap_receipt_modal(r2.clone()).is_ok());
        assert_eq!(wb.airgap_view().pending_receipt, Some(r2));
        assert!(
            wb.resolve_safety_modal(AIRGAP_RECEIPT_MODAL_ID, SafetyDecision::Allow)
                .is_some()
        );
        assert!(!wb.overlays.has_active_unminimized_safety_modal());
        assert!(wb.pointer_capture().modal_cooldown_until_ms().is_none());

        wb.set_airgap_view(AirgapViewModel::from_posture(
            AirgapBadgeState::LanVpnMesh,
            RadioAdvisory::Clear,
        ));
        wb.set_proximity_view(ProximityViewModel::active(900, None));
        let p1 = ProximityPairingSheet {
            peer_short_fingerprint: "aa11bb22".to_owned(),
            session_ttl_secs: 900,
            foreground_manual_only: true,
        };
        let p2 = ProximityPairingSheet {
            peer_short_fingerprint: "cc33dd44".to_owned(),
            ..p1.clone()
        };
        assert_eq!(wb.open_proximity_pairing_modal(p1), Ok(true));
        assert_eq!(wb.open_proximity_pairing_modal(p2.clone()), Ok(true));
        assert_eq!(wb.proximity_view().pairing_sheet, Some(p2));
        wb.set_proximity_view(ProximityViewModel::disabled());
        assert!(!wb.overlays.has_active_unminimized_safety_modal());
        assert!(wb.pointer_capture().modal_cooldown_until_ms().is_none());
    }

    #[test]
    fn dormant_0hz_dirties_chrome_only_when_optical_qr_scan_was_active() {
        let mut wb = PrangriWorkbench::new(
            640,
            360,
            SbcThemeId::SharbhDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        )
        .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

        // Idle Dormant0Hz must not dirty overlay or chrome.
        assert!(wb.step_frame(10_000).is_ok());
        assert!(!wb.overlay_dirty && !wb.chrome_dirty);
        let _ = wb.set_pacing_mode(PacingMode::Dormant0Hz);
        assert!(!wb.overlay_dirty && !wb.chrome_dirty);

        // Active camera track + partial QR frame without an open modal must dirty on Dormant0Hz.
        let _ = wb.set_pacing_mode(PacingMode::Interactive120Hz);
        assert_eq!(wb.begin_optical_qr_camera_scan(1, true, true), Ok(()));
        assert_eq!(
            wb.ingest_optical_qr_frame("SRX-FRONTIER-V1:1/2:BB8"),
            Ok((1, 2, false))
        );
        assert_eq!(wb.begin_optical_qr_camera_scan(2, true, true), Ok(()));
        assert!(wb.step_frame(20_000).is_ok());
        assert!(wb.optical_frontier_sheet().is_none());
        assert_eq!(wb.optical_qr_active_camera_tracks(), 1);
        assert_eq!(wb.optical_qr_progress(), (1, Some(2), false));

        let _ = wb.set_pacing_mode(PacingMode::Dormant0Hz);
        assert_eq!(wb.optical_qr_active_camera_tracks(), 0);
        assert_eq!(wb.optical_qr_progress(), (0, None, false));
        assert!(wb.overlay_dirty);
        assert!(wb.chrome_dirty);
        assert_eq!(wb.dirty_panes, [true, true, true, true]);
    }

    #[test]
    fn set_dtn_spool_hud_and_wire_reject_u32_counter_overflow() {
        let mut wb = PrangriWorkbench::new(
            640,
            360,
            SbcThemeId::SharbhDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        )
        .unwrap_or_else(|e| panic!("workbench init failed: {e}"));
        wb.set_airgap_view(AirgapViewModel::from_posture(
            AirgapBadgeState::LanVpnMesh,
            RadioAdvisory::Active,
        ));
        wb.set_proximity_view(ProximityViewModel::active(900, None));
        wb.set_dtn_spool_hud(DtnSpoolHudView {
            transport: DtnTransportMode::Gatt,
            queued_bundles: 5,
            control_bundles: 2,
            bulk_bundles: 3,
            tombstones: 1,
        });
        assert_eq!(
            wb.dtn_spool_hud_summary().as_deref(),
            Some("[BLE:GATT] q=5 ctrl=2 bulk=3 tomb=1")
        );

        wb.set_dtn_spool_hud(DtnSpoolHudView {
            transport: DtnTransportMode::Gatt,
            queued_bundles: u32::MAX,
            control_bundles: u32::MAX,
            bulk_bundles: 1,
            tombstones: 0,
        });
        assert_eq!(wb.dtn_spool_hud(), DtnSpoolHudView::disabled());

        let mut raw = [0u8; DTN_TELEMETRY_WIRE_BYTES];
        raw[0] = 2;
        raw[1..5].copy_from_slice(&u32::MAX.to_le_bytes());
        raw[5..9].copy_from_slice(&u32::MAX.to_le_bytes());
        raw[9..13].copy_from_slice(&1u32.to_le_bytes());
        assert!(wb.ingest_dtn_telemetry_wire(&raw).is_err());
        assert_eq!(wb.dtn_spool_hud(), DtnSpoolHudView::disabled());
    }

    #[test]
    fn optical_frontier_badge_validates_and_rejects_untrimmed_or_invalid_sheet() {
        let mut wb = PrangriWorkbench::new(
            640,
            360,
            SbcThemeId::SharbhDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        )
        .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

        let valid = OpticalFrontierSheet {
            workspace_id: "sharbh-main".to_owned(),
            repo_head_short: "e2bd4ded".to_owned(),
            frame_count: 3,
            signature_verified: true,
            airgap_enforced: true,
        };
        for bad in [
            OpticalFrontierSheet {
                workspace_id: " sharbh-main".to_owned(),
                ..valid.clone()
            },
            OpticalFrontierSheet {
                workspace_id: "sharbh-main\n".to_owned(),
                ..valid.clone()
            },
            OpticalFrontierSheet {
                repo_head_short: " e2bd4ded".to_owned(),
                ..valid.clone()
            },
        ] {
            assert_eq!(wb.open_optical_frontier_modal(bad, 1), Ok(false));
        }

        assert_eq!(wb.open_optical_frontier_modal(valid.clone(), 2), Ok(true));
        assert_eq!(
            wb.optical_frontier_badge().as_deref(),
            Some("[QR:3/3 SIG:VERIFIED AIRGAP] sharbh-main @ e2bd4ded")
        );

        for bad in [
            OpticalFrontierSheet {
                frame_count: 0,
                ..valid.clone()
            },
            OpticalFrontierSheet {
                frame_count: 9,
                ..valid.clone()
            },
            OpticalFrontierSheet {
                repo_head_short: "xyz1".to_owned(),
                ..valid.clone()
            },
            OpticalFrontierSheet {
                workspace_id: " sharbh-main".to_owned(),
                ..valid.clone()
            },
            OpticalFrontierSheet {
                workspace_id: ".".to_owned(),
                ..valid.clone()
            },
            OpticalFrontierSheet {
                workspace_id: "..".to_owned(),
                ..valid.clone()
            },
            OpticalFrontierSheet {
                workspace_id: "a..b".to_owned(),
                ..valid.clone()
            },
            OpticalFrontierSheet {
                workspace_id: "-ws".to_owned(),
                ..valid
            },
        ] {
            wb.optical_frontier = Some(bad);
            assert_eq!(wb.optical_frontier_badge(), None);
        }
    }

    #[test]
    fn set_airgap_and_proximity_views_drop_invalid_sheets_and_sanitize_badges() {
        let mut wb = PrangriWorkbench::new(
            128,
            40,
            SbcThemeId::PrangriDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            true,
        )
        .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

        let mut airgap =
            AirgapViewModel::from_posture(AirgapBadgeState::LanVpnMesh, RadioAdvisory::Partial);
        airgap.badge_label = "\x1b[31mLAN:MESH\u{202E}".to_owned();
        airgap.pending_receipt = Some(AirgapReceiptPrompt {
            receipt_id: "-bad".to_owned(),
            issuer_key_id: "org-key:1".to_owned(),
            org_mdm_authorized: true,
            expires_in_secs: 60,
        });
        wb.set_airgap_view(airgap);
        assert_eq!(wb.airgap_view().badge_label, "LAN:MESH");
        assert!(wb.airgap_view().pending_receipt.is_none());

        let mut bad_manual = ProximityViewModel::active(
            60,
            Some(ProximityPairingSheet {
                peer_short_fingerprint: "ABCD-1234".to_owned(),
                session_ttl_secs: 60,
                foreground_manual_only: false,
            }),
        );
        bad_manual.badge_label = "\x1b[32mBLE:ACTIVE\u{200B}".to_owned();
        wb.set_proximity_view(bad_manual);
        assert_eq!(wb.proximity_view().badge_label, "BLE:ACTIVE");
        assert!(wb.proximity_view().pairing_sheet.is_none());

        wb.set_proximity_view(ProximityViewModel::active(
            60,
            Some(ProximityPairingSheet {
                peer_short_fingerprint: "-leading-dash".to_owned(),
                session_ttl_secs: 60,
                foreground_manual_only: true,
            }),
        ));
        assert!(wb.proximity_view().pairing_sheet.is_none());

        let mut inactive = ProximityViewModel::disabled();
        inactive.pairing_sheet = Some(ProximityPairingSheet {
            peer_short_fingerprint: "ABCD-1234".to_owned(),
            session_ttl_secs: 60,
            foreground_manual_only: true,
        });
        wb.set_proximity_view(inactive);
        assert!(wb.proximity_view().pairing_sheet.is_none());
    }

    #[test]
    fn workbench_fails_closed_on_invalid_active_proximity_and_strips_badge_whitespace() {
        let mut wb = PrangriWorkbench::new(
            128,
            40,
            SbcThemeId::PrangriDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            true,
        )
        .unwrap_or_else(|e| panic!("workbench init failed: {e}"));

        let mut airgap =
            AirgapViewModel::from_posture(AirgapBadgeState::LanVpnMesh, RadioAdvisory::Partial);
        airgap.badge_label = "\x1b[31mLAN\n:\rMESH\t!\u{202E}".to_owned();
        wb.set_airgap_view(airgap);
        assert_eq!(wb.airgap_view().badge_label, "LAN:MESH!");

        let mut active = ProximityViewModel::active(60, None);
        active.badge_label = "BLE\n:\rACTIVE\t!".to_owned();
        wb.set_proximity_view(active);
        assert_eq!(wb.proximity_view().badge_label, "BLE:ACTIVE!");
        let hud = DtnSpoolHudView {
            transport: DtnTransportMode::L2capCoc,
            queued_bundles: 2,
            control_bundles: 1,
            bulk_bundles: 1,
            tombstones: 0,
        };
        wb.set_dtn_spool_hud(hud);
        assert!(wb.dtn_spool_hud_summary().is_some());

        let mut zero_ttl = ProximityViewModel::active(60, None);
        zero_ttl.ttl_remaining_secs = 0;
        assert_eq!(
            render_dtn_spool_hud_from_view(AirgapBadgeState::LanVpnMesh, &zero_ttl, &hud),
            ""
        );
        wb.set_proximity_view(zero_ttl);
        assert_eq!(wb.proximity_view(), &ProximityViewModel::disabled());
        assert_eq!(wb.dtn_spool_hud_summary(), None);
        assert!(wb.proximity_disclosure_lines().is_empty());
        assert_eq!(wb.posture_badges(), vec!["LAN:MESH!"]);

        let mut bad_posture = ProximityViewModel::active(60, None);
        bad_posture.posture = pn_seam::ProximityPostureView::Disabled;
        assert_eq!(
            render_dtn_spool_hud_from_view(AirgapBadgeState::LanVpnMesh, &bad_posture, &hud),
            ""
        );
        wb.set_proximity_view(bad_posture);
        assert_eq!(wb.proximity_view(), &ProximityViewModel::disabled());
    }

    #[test]
    fn optical_frontier_waterline_rejects_cf_invisible_format_chars() {
        let head = "a".repeat(40);
        let crdt = "b".repeat(64);
        for bad in ['\u{0600}', '\u{06DD}', '\u{180B}', '\u{1BCA0}', '\u{1D173}'] {
            let toml = format!(
                "version = 1\nworkspace_id = \"ws{bad}1\"\nrepo_head_oid_hex = \"{head}\"\ncrdt_frontier_blake3_hex = \"{crdt}\"\ncreated_unix_secs = 1700000000\n"
            );
            assert!(
                OpticalFrontierSheet::from_waterline_toml(toml.as_bytes(), 1, false, true).is_err(),
                "expected rejection for U+{:04X}",
                bad as u32
            );
        }
    }

    #[test]
    fn optical_frontier_sheet_rejects_dot_edges_reserved_stems_and_all_zero_hex() {
        for bad_ws in [".ws", "ws.", "CON", "NUL.ws"] {
            let sheet = OpticalFrontierSheet {
                workspace_id: bad_ws.to_owned(),
                repo_head_short: "deadbeef".to_owned(),
                frame_count: 1,
                signature_verified: false,
                airgap_enforced: true,
            };
            assert!(sheet.validate().is_err(), "ws={bad_ws:?}");
        }
        assert!(
            OpticalFrontierSheet {
                workspace_id: "ws-01".to_owned(),
                repo_head_short: "00000000".to_owned(),
                frame_count: 1,
                signature_verified: false,
                airgap_enforced: true,
            }
            .validate()
            .is_err()
        );

        let head = "a".repeat(40);
        let crdt = "b".repeat(64);
        for bad_ws in [".ws", "ws.", "CON", "NUL.toml"] {
            let toml = format!(
                "version = 1\nworkspace_id = \"{bad_ws}\"\nrepo_head_oid_hex = \"{head}\"\ncrdt_frontier_blake3_hex = \"{crdt}\"\ncreated_unix_secs = 1700000000\n"
            );
            assert!(
                OpticalFrontierSheet::from_waterline_toml(toml.as_bytes(), 1, false, true).is_err(),
                "toml ws={bad_ws:?}"
            );
        }
        for zero_head in ["0".repeat(40), "0".repeat(64)] {
            let toml = format!(
                "version = 1\nworkspace_id = \"ws-01\"\nrepo_head_oid_hex = \"{zero_head}\"\ncrdt_frontier_blake3_hex = \"{crdt}\"\ncreated_unix_secs = 1700000000\n"
            );
            assert!(
                OpticalFrontierSheet::from_waterline_toml(toml.as_bytes(), 1, false, true).is_err()
            );
        }
        let zero_crdt = format!(
            "version = 1\nworkspace_id = \"ws-01\"\nrepo_head_oid_hex = \"{head}\"\ncrdt_frontier_blake3_hex = \"{}\"\ncreated_unix_secs = 1700000000\n",
            "0".repeat(64)
        );
        assert!(
            OpticalFrontierSheet::from_waterline_toml(zero_crdt.as_bytes(), 1, false, true)
                .is_err()
        );
        for zero_sig in ["0".repeat(128), "0".repeat(6_810)] {
            let toml = format!(
                "version = 1\nworkspace_id = \"ws-01\"\nrepo_head_oid_hex = \"{head}\"\ncrdt_frontier_blake3_hex = \"{crdt}\"\ncreated_unix_secs = 1700000000\nsignature_hex = \"{zero_sig}\"\n"
            );
            assert!(
                OpticalFrontierSheet::from_waterline_toml(toml.as_bytes(), 1, false, true).is_err()
            );
        }
    }
}
