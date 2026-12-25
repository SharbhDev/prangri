//! Integrated pure-Rust [`PrangriWorkbench`] uniting `pn-core`, `pn-layout`, `pn-platform`, `pn-render`, `pn-sbc`, and `pn-seam`.

use core::fmt;

use pn_core::{
    A11yCoalescer, A11yRole, DisplayListError, DisplayOp, GpuBackend, OverlayDispatcher,
    OverlayEntry, OverlayError, OverlayLayer, Rect, RenderBackend, RenderBand, RenderError,
    RingTelemetrySink, SrxDisplayList,
};
use pn_layout::{FlexDirection, split_pane_rects};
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
    AirgapBadgeState, AirgapReceiptPrompt, AirgapViewModel, DtnSpoolHudView, DtnTransportMode,
    FrameArena, IntentQueue, PaneEpochArena, ProximityPairingSheet, ProximityViewModel,
    RadioAdvisory, RenderGuard, SeamError, sanitize_lane_b_text,
};
use pn_widgets::{AmbientUsageBadge, UsageSnapshot};

const HEADER_HEIGHT_PX: u32 = 16;
const FRAME_ARENA_BYTES: usize = 64 * 1024;
const COMMAND_PALETTE_OVERLAY_ID: u64 = 100;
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

impl OpticalFrontierSheet {
    /// Maximum number of Base45 QR frames accepted for one `SyncFrontier` sheet.
    pub const MAX_FRAME_COUNT: u8 = 8;

    fn is_safe_workspace_byte(b: u8) -> bool {
        b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b':')
    }

    /// Validates fail-closed identifiers, short hex head, and frame count bounds.
    pub fn validate(&self) -> Result<(), &'static str> {
        let ws = self.workspace_id.trim();
        if ws.is_empty() || ws.len() > 64 {
            return Err("workspace_id must be 1..=64 safe ASCII bytes");
        }
        if !ws.bytes().all(Self::is_safe_workspace_byte) {
            return Err("workspace_id contains invalid characters");
        }
        let head = self.repo_head_short.trim();
        if !(4..=64).contains(&head.len()) || !head.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("repo_head_short must be 4..=64 ASCII hex characters");
        }
        if self.frame_count == 0 || self.frame_count > Self::MAX_FRAME_COUNT {
            return Err("frame_count must be within 1..=8");
        }
        Ok(())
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
        }
    }
}

impl core::error::Error for WorkbenchError {}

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
    usage_badge: Option<AmbientUsageBadge>,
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
        Ok(Self {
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
            usage_badge: None,
        })
    }

    #[must_use]
    pub const fn compositor(&self) -> &SoftwareCompositor {
        &self.compositor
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

    /// Updates air-gap posture and enforces fail-closed proximity shutdown on `AirgapLocal`.
    pub fn set_airgap_view(&mut self, view: AirgapViewModel) {
        self.airgap_view = view;
        if self.airgap_view.egress_state == AirgapBadgeState::AirgapLocal {
            self.proximity_view = ProximityViewModel::for_airgap_override();
            self.dtn_spool_hud = DtnSpoolHudView::disabled();
        }
        self.chrome_dirty = true;
    }

    /// Updates proximity posture, refusing activation while `AirgapLocal` is active.
    pub fn set_proximity_view(&mut self, view: ProximityViewModel) {
        if self.airgap_view.egress_state == AirgapBadgeState::AirgapLocal {
            self.proximity_view = ProximityViewModel::for_airgap_override();
        } else {
            self.proximity_view = view;
        }
        if !self.proximity_view.radio_active {
            self.dtn_spool_hud = DtnSpoolHudView::disabled();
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
            || !self.proximity_view.radio_active
            || hud.transport == DtnTransportMode::Disabled
        {
            self.dtn_spool_hud = DtnSpoolHudView::disabled();
        } else {
            let min_queued = hud.control_bundles.saturating_add(hud.bulk_bundles);
            hud.queued_bundles = hud.queued_bundles.max(min_queued);
            self.dtn_spool_hud = hud;
        }
        self.chrome_dirty = true;
    }

    /// Formats a compact DTN spool HUD badge when proximity radio is active.
    #[must_use]
    pub fn dtn_spool_hud_summary(&self) -> Option<String> {
        if self.airgap_view.egress_state == AirgapBadgeState::AirgapLocal
            || !self.proximity_view.radio_active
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

    /// Returns active posture badge labels without allowing `AIRGAP:LOCAL` and `BLE:ACTIVE` together.
    #[must_use]
    pub fn posture_badges(&self) -> Vec<&str> {
        let mut badges = Vec::with_capacity(2);
        if !self.airgap_view.badge_label.is_empty() {
            badges.push(self.airgap_view.badge_label.as_str());
        }
        if self.proximity_view.radio_active && !self.proximity_view.badge_label.is_empty() {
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
        self.overlays.push(OverlayEntry {
            id: AIRGAP_RECEIPT_MODAL_ID,
            layer: OverlayLayer::SafetyModal,
            title: "Airgap Export Receipt".to_owned(),
            bounds: Rect::new(x, y, w, h),
            traps_focus: true,
        })?;
        self.airgap_view.pending_receipt = Some(prompt);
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
        self.overlays.push(OverlayEntry {
            id: PROXIMITY_PAIRING_MODAL_ID,
            layer: OverlayLayer::SafetyModal,
            title: "Proximity Pairing".to_owned(),
            bounds: Rect::new(x, y, w, h),
            traps_focus: true,
        })?;
        self.proximity_view.pairing_sheet = Some(sheet);
        self.overlay_dirty = true;
        self.chrome_dirty = true;
        Ok(true)
    }

    /// Returns mandatory proximity disclosures only while active outside `AirgapLocal`.
    #[must_use]
    pub fn proximity_disclosure_lines(&self) -> Vec<String> {
        if self.airgap_view.egress_state == AirgapBadgeState::AirgapLocal
            || !self.proximity_view.radio_active
        {
            return Vec::new();
        }
        vec![
            self.proximity_view.hostname_exposure_warning.clone(),
            self.proximity_view.controller_power_disclosure.clone(),
            format!("TTL remaining: {}s", self.proximity_view.ttl_remaining_secs),
            format!("Fallback: {}", self.proximity_view.oversize_fallback_hint),
        ]
    }

    /// Formats active posture badges as bracketed header labels separated by a single space.
    #[must_use]
    pub fn header_badge_text(&self) -> String {
        let mut text = self
            .posture_badges()
            .into_iter()
            .map(|label| format!("[{label}]"))
            .collect::<Vec<_>>()
            .join(" ");
        if let Some(hud) = self.dtn_spool_hud_summary() {
            if !text.is_empty() {
                text.push(' ');
            }
            text.push_str(&hud);
        }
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
        let cleaned_id: String = sanitize_lane_b_text(&bundle_id_raw)
            .trim()
            .chars()
            .take(64)
            .collect();
        let bundle_id = if cleaned_id.is_empty() {
            "unknown-bundle".to_owned()
        } else {
            cleaned_id
        };
        let w = (self.width * 2 / 3).max(16);
        let h = (self.height / 2).max(16);
        let x = ((self.width.saturating_sub(w)) / 2) as i32;
        let y = ((self.height.saturating_sub(h)) / 2) as i32;
        let _ = self.overlays.dismiss(LANE_B_QUARANTINE_MODAL_ID);
        self.overlays.push(OverlayEntry {
            id: LANE_B_QUARANTINE_MODAL_ID,
            layer: OverlayLayer::SafetyModal,
            title: "Lane B Quarantine Diff".to_owned(),
            bounds: Rect::new(x, y, w, h),
            traps_focus: true,
        })?;
        self.set_pane_text(PaneId::Diff, sanitized);
        self.focused = PaneId::Diff;
        self.lane_b_quarantine = Some(LaneBQuarantineView {
            bundle_id: bundle_id.clone(),
            raw_bytes_stripped,
            active: true,
        });
        self.overlay_dirty = true;
        self.chrome_dirty = true;
        let alert = if raw_bytes_stripped {
            format!("Lane B diff quarantined ({bundle_id}, hazards stripped)")
        } else {
            format!("Lane B diff quarantined ({bundle_id})")
        };
        let _ = self.a11y.push_input_update(
            LANE_B_QUARANTINE_MODAL_ID,
            A11yRole::TextInput,
            "Lane B Quarantine".to_owned(),
            alert,
            now_ms,
        );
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
        let _ = self.overlays.dismiss(OPTICAL_FRONTIER_MODAL_ID);
        self.overlays.push(OverlayEntry {
            id: OPTICAL_FRONTIER_MODAL_ID,
            layer: OverlayLayer::SafetyModal,
            title: "Optical SyncFrontier QR".to_owned(),
            bounds: Rect::new(x, y, w, h),
            traps_focus: true,
        })?;
        let summary = format!(
            "Optical SyncFrontier {} @ {} ({} frame(s), verified={})",
            sheet.workspace_id, sheet.repo_head_short, sheet.frame_count, sheet.signature_verified
        );
        self.optical_frontier = Some(sheet);
        self.overlay_dirty = true;
        self.chrome_dirty = true;
        let _ = self.a11y.push_input_update(
            OPTICAL_FRONTIER_MODAL_ID,
            A11yRole::TextInput,
            "Optical SyncFrontier QR".to_owned(),
            summary,
            now_ms,
        );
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

    /// Stops all active QR camera tracks and clears buffered optical QR frames.
    pub fn abort_optical_qr_scan(&mut self) {
        let _ = self.optical_qr_camera.stop_all_tracks();
        self.optical_qr_collector.reset();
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

    /// Dismisses the active optical `SyncFrontier` QR sheet, aborts any camera scan, and clears `SafetyModal`.
    pub fn dismiss_optical_frontier_modal(&mut self) -> Option<OpticalFrontierSheet> {
        self.abort_optical_qr_scan();
        let prev = self.optical_frontier.take()?;
        let _ = self.overlays.dismiss(OPTICAL_FRONTIER_MODAL_ID);
        self.overlay_dirty = true;
        self.chrome_dirty = true;
        Some(prev)
    }

    /// Resolves the active Lane B quarantine review and dismisses its `SafetyModal` barrier.
    pub fn resolve_lane_b_quarantine(&mut self, decision: LaneBDecision) -> Option<String> {
        let view = self.lane_b_quarantine.take()?;
        let _ = self.overlays.dismiss(LANE_B_QUARANTINE_MODAL_ID);
        if decision == LaneBDecision::Rejected {
            self.set_pane_text(PaneId::Diff, "[Lane B diff rejected]");
        } else {
            self.dirty_panes[PaneId::Diff as usize] = true;
        }
        self.overlay_dirty = true;
        self.chrome_dirty = true;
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
                let cols = split_pane_rects(body, FlexDirection::Row, &[0.2, 0.8], 0);
                let (rail, main) = (cols.first().copied()?, cols.get(1).copied()?);
                let rows = split_pane_rects(main, FlexDirection::Column, &[0.67, 0.33], 0);
                let (top, term) = (rows.first().copied()?, rows.get(1).copied()?);
                let top_cols = split_pane_rects(top, FlexDirection::Row, &[0.5, 0.5], 0);
                let (editor, diff) = (top_cols.first().copied()?, top_cols.get(1).copied()?);
                match pane {
                    PaneId::Rail => Some(rail),
                    PaneId::Editor => Some(editor),
                    PaneId::Diff => Some(diff),
                    PaneId::Terminal => Some(term),
                }
            }
            WorkspaceKind::ThreadFirst => {
                let rows = split_pane_rects(body, FlexDirection::Column, &[0.67, 0.33], 0);
                let (editor, term) = (rows.first().copied()?, rows.get(1).copied()?);
                match pane {
                    PaneId::Rail | PaneId::Diff => None,
                    PaneId::Editor => Some(editor),
                    PaneId::Terminal => Some(term),
                }
            }
        }
    }

    /// Replaces the text in `pane` and marks only that pane dirty.
    pub fn set_pane_text(&mut self, pane: PaneId, text: impl Into<String>) {
        self.pane_text[pane as usize] = text.into();
        self.dirty_panes[pane as usize] = true;
    }

    /// Sanitizes untrusted Lane B text before placing it into `pane`.
    pub fn set_pane_text_sanitized(&mut self, pane: PaneId, raw: &str) {
        let sanitized = sanitize_lane_b_text(raw);
        self.set_pane_text(pane, sanitized);
    }

    /// Dispatches a keyboard chord through `KeybindingResolver` with strict `SafetyModal` isolation.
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
                    self.morph_workspace(next);
                }
                KeyAction::OpenCommandPalette => {
                    if self.overlays.top().map(|e| e.id) != Some(COMMAND_PALETTE_OVERLAY_ID) {
                        let w = (self.width / 2).max(16);
                        let h = (self.height / 3).max(16);
                        let x = ((self.width.saturating_sub(w)) / 2) as i32;
                        let y = ((self.height.saturating_sub(h)) / 2) as i32;
                        let _ = self.overlays.push(OverlayEntry {
                            id: COMMAND_PALETTE_OVERLAY_ID,
                            layer: OverlayLayer::CommandPalette,
                            title: "Command Palette".to_owned(),
                            bounds: Rect::new(x, y, w, h),
                            traps_focus: true,
                        });
                        self.overlay_dirty = true;
                    }
                }
                KeyAction::DismissOverlay | KeyAction::ConfirmSafetyModal => {
                    if self.overlays.pop().is_some() {
                        self.overlay_dirty = true;
                        self.chrome_dirty = true;
                        self.dirty_panes = [true, true, true, true];
                    }
                }
                KeyAction::FocusNext => self.cycle_focus(true),
                KeyAction::FocusPrev => self.cycle_focus(false),
                KeyAction::ToggleRail => {
                    let next = if self.workspace == WorkspaceKind::IdeFull {
                        WorkspaceKind::ThreadFirst
                    } else {
                        WorkspaceKind::IdeFull
                    };
                    self.morph_workspace(next);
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
            self.pane_text[PaneId::Editor as usize].push(ch);
            self.dirty_panes[PaneId::Editor as usize] = true;
            self.render_guard.record_edit();
            let _ = self.a11y.push_input_update(
                PaneId::Editor as u64 + 1,
                A11yRole::TextInput,
                "Editor".to_owned(),
                self.pane_text[PaneId::Editor as usize].clone(),
                now_ms,
            );
        }
        None
    }

    /// Quarantines untrusted clipboard data (`INV-GUI-02`) before appending text to `Editor`.
    pub fn handle_clipboard(
        &mut self,
        payload: ClipboardPayload,
        now_ms: u64,
    ) -> Result<bool, WorkbenchError> {
        if self.lane_b_quarantine.as_ref().is_some_and(|q| q.active) {
            return Ok(false);
        }
        let sanitized = quarantine_clipboard(payload)?;
        if let SanitizedClipboard::Text(text) = sanitized {
            self.pane_text[PaneId::Editor as usize].push_str(&text);
            self.dirty_panes[PaneId::Editor as usize] = true;
            self.render_guard.record_edit();
            let _ = self.a11y.push_input_update(
                PaneId::Editor as u64 + 1,
                A11yRole::TextInput,
                "Editor".to_owned(),
                self.pane_text[PaneId::Editor as usize].clone(),
                now_ms,
            );
            return Ok(true);
        }
        Ok(false)
    }

    /// Pushes an overlay entry and marks the overlay band dirty.
    pub fn open_overlay(&mut self, entry: OverlayEntry) -> Result<(), WorkbenchError> {
        self.overlays.push(entry)?;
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
        self.chrome_dirty = true;
        self.overlay_dirty = true;
        self.dirty_panes = [true, true, true, true];
    }

    /// Renders only dirty bands and panes through `SrxDisplayList`, resetting `FrameArena` to `0`.
    pub fn step_frame(&mut self, now_us: u64) -> Result<WorkbenchFrameReport, WorkbenchError> {
        let any_dirty =
            self.chrome_dirty || self.overlay_dirty || self.dirty_panes.iter().any(|&d| d);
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
        let swatches = theme_swatches(self.theme);
        let palette = build_theme_palette(self.theme);
        let badge = sbc_safety_badge(self.risk_tier as u32, self.cvd_safe);

        let mut list = SrxDisplayList::new();
        let mut damage: Vec<Rect> = Vec::new();
        let mut visible_count = 0u32;
        let mut repainted_panes = 0u32;

        let header_badges = self.header_badge_text();
        let hdr_h = HEADER_HEIGHT_PX.min(self.height);
        let badge_chars = header_badges.chars().count() as u32;
        let badge_text_w = badge_chars.saturating_mul(GLYPH_WIDTH as u32);
        let pill_w = badge_text_w.saturating_add(4);
        let pill_h = (GLYPH_HEIGHT as u32).saturating_add(2);
        let badge_pill = if self.chrome_dirty
            && !header_badges.is_empty()
            && pill_w.saturating_add(4) <= self.width
            && hdr_h >= pill_h
        {
            let pill_x = self.width.saturating_sub(pill_w.saturating_add(2)) as i32;
            let pill_y = hdr_h.saturating_sub(pill_h) / 2;
            let pill_bg = if self.proximity_view.radio_active {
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

        if self.chrome_dirty {
            let full = Rect::new(0, 0, self.width, self.height);
            list.push(
                RenderBand::Chrome,
                DisplayOp::FillRect {
                    rect: full,
                    color_argb: swatches.bg_canvas,
                    radius_px: 0,
                },
            )?;
            let hdr_bg = palette
                .get(badge.bg_lut_idx)
                .unwrap_or(swatches.bg_recessed);
            let hdr_border = palette.get(badge.border_lut_idx).unwrap_or(swatches.border);
            let hdr_rect = Rect::new(0, 0, self.width, hdr_h);
            list.push(
                RenderBand::Chrome,
                DisplayOp::FillRect {
                    rect: hdr_rect,
                    color_argb: hdr_bg,
                    radius_px: 0,
                },
            )?;
            list.push(
                RenderBand::Chrome,
                DisplayOp::HairlineRule {
                    x0: 0,
                    y0: hdr_rect.height.saturating_sub(1) as i32,
                    x1: self.width.saturating_sub(1) as i32,
                    y1: hdr_rect.height.saturating_sub(1) as i32,
                    color_argb: hdr_border,
                },
            )?;
            if let Some((pill_rect, _text_rect, pill_bg)) = badge_pill {
                list.push(
                    RenderBand::Chrome,
                    DisplayOp::FillRect {
                        rect: pill_rect,
                        color_argb: pill_bg,
                        radius_px: 2,
                    },
                )?;
            }
            damage.push(full);
        }

        let mut glyph_buf = String::new();
        let mut glyph_cursor = 0u32;
        if let Some((_pill_rect, text_rect, pill_bg)) = badge_pill {
            glyph_buf.push_str(&header_badges);
            list.push(
                RenderBand::GlyphGrid,
                DisplayOp::GlyphSlab {
                    rect: text_rect,
                    cols: badge_chars as u16,
                    rows: 1,
                    cell_w: GLYPH_WIDTH as u16,
                    cell_h: GLYPH_HEIGHT as u16,
                    fg_argb: swatches.fg_primary,
                    bg_argb: pill_bg,
                    glyph_offset: glyph_cursor,
                    glyph_len: badge_chars,
                },
            )?;
            glyph_cursor = glyph_cursor.saturating_add(badge_chars);
        }
        if self.chrome_dirty
            && let Some(usage) = &self.usage_badge
        {
            let char_len = usage.label().chars().count().min(u32::MAX as usize) as u32;
            let right_edge = badge_pill
                .map(|(pill_rect, _, _)| (pill_rect.x as u32).saturating_sub(4))
                .unwrap_or(self.width);
            let badge_w = char_len
                .saturating_mul(GLYPH_WIDTH as u32)
                .saturating_add(8)
                .min(right_edge);
            if badge_w >= 8 {
                let badge_x = right_edge.saturating_sub(badge_w) as i32;
                let badge_rect = Rect::new(badge_x, 0, badge_w, hdr_h);
                glyph_buf.push_str(usage.label());
                usage.paint_with_offset(
                    badge_rect,
                    self.theme,
                    self.cvd_safe,
                    glyph_cursor,
                    &mut list,
                )?;
                glyph_cursor = glyph_cursor.saturating_add(char_len);
            }
        }
        for pane in [PaneId::Rail, PaneId::Editor, PaneId::Diff, PaneId::Terminal] {
            let Some(rect) = self.pane_rect(pane) else {
                continue;
            };
            visible_count = visible_count.saturating_add(1);
            if !self.dirty_panes[pane as usize] {
                continue;
            }
            let text = &self.pane_text[pane as usize];
            let char_len = text.chars().count() as u32;
            glyph_buf.push_str(text);
            let cols = (rect.width / (GLYPH_WIDTH as u32)).max(1) as u16;
            let rows = (rect.height / (GLYPH_HEIGHT as u32)).max(1) as u16;
            let bg = if pane == PaneId::Rail {
                swatches.bg_recessed
            } else {
                swatches.bg_canvas
            };
            list.push(
                RenderBand::GlyphGrid,
                DisplayOp::GlyphSlab {
                    rect,
                    cols,
                    rows,
                    cell_w: GLYPH_WIDTH as u16,
                    cell_h: GLYPH_HEIGHT as u16,
                    fg_argb: swatches.fg_primary,
                    bg_argb: bg,
                    glyph_offset: glyph_cursor,
                    glyph_len: char_len,
                },
            )?;
            glyph_cursor = glyph_cursor.saturating_add(char_len);
            damage.push(rect);
            repainted_panes = repainted_panes.saturating_add(1);
            self.render_guard.record_pane_repaint(pane);
        }
        self.compositor.set_glyph_buffer(glyph_buf);

        let webview_occluded = self.overlays.is_webview_occluded();
        if self.overlay_dirty || !self.overlays.is_empty() || self.render_guard.ime_preedit_active()
        {
            for entry in self.overlays.render_order() {
                if entry.layer == OverlayLayer::EmbeddedWebView && webview_occluded {
                    continue;
                }
                let fill = match entry.layer {
                    OverlayLayer::SafetyModal => {
                        palette.get(badge.bg_lut_idx).unwrap_or(0xFF40_1010)
                    }
                    OverlayLayer::CommandPalette => swatches.bg_recessed,
                    OverlayLayer::EmbeddedWebView => 0xFF18_2028,
                    _ => swatches.border,
                };
                list.push(
                    RenderBand::Overlay,
                    DisplayOp::ShadowRect {
                        rect: entry.bounds,
                        spread_px: 2,
                        blur_px: 4,
                        color_argb: 0x6600_0000,
                    },
                )?;
                list.push(
                    RenderBand::Overlay,
                    DisplayOp::FillRect {
                        rect: entry.bounds,
                        color_argb: fill,
                        radius_px: 4,
                    },
                )?;
                damage.push(entry.bounds);
            }
            if self.render_guard.ime_preedit_active()
                && let Some(editor_rect) = self.pane_rect(PaneId::Editor)
            {
                let u_rect = Rect::new(editor_rect.x + 2, editor_rect.y + 18, 24, 2);
                list.push(
                    RenderBand::Overlay,
                    DisplayOp::ImeUnderline {
                        x: u_rect.x,
                        y: u_rect.y,
                        width: u_rect.width,
                        color_argb: swatches.accent,
                        dashed: true,
                    },
                )?;
                damage.push(u_rect);
            }
        }

        let ops_submitted = list.len();
        self.compositor.submit_frame(&list, &damage)?;
        self.pacer.record_present(now_us);
        self.render_guard.record_frame(repainted_panes);
        self.chrome_dirty = false;
        self.overlay_dirty = false;
        self.dirty_panes = [false, false, false, false];
        self.frame_arena.reset();

        Ok(WorkbenchFrameReport {
            painted: true,
            ops_submitted,
            dirty_panes: repainted_panes,
            untouched_panes: visible_count.saturating_sub(repainted_panes),
            buffer_rev: self.render_guard.buffer_rev(),
            active_observers: self.pane_epochs.active_observer_count(),
            frame_arena_used_after_reset: self.frame_arena.used(),
            idle_timers: self.pacer.idle_timers(),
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
        proximity.radio_active,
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
        assert!(wb.overlays.pop().is_some());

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
}
