//! Optical `SyncFrontier` QR modal and camera scan flow.

use pn_core::{
    A11yRole, DirtyReason, OverlayEntry, OverlayLayer, Rect, SafetyDecision, SafetyModalMeta,
};
use pn_sbc::RiskTier;
use pn_seam::{AirgapBadgeState, sanitize_lane_b_text};

use super::{OPTICAL_FRONTIER_MODAL_ID, OpticalFrontierSheet, PrangriWorkbench, WorkbenchError};

impl PrangriWorkbench {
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
        self.apply_pending_intents();
        let _ = self.optical_qr_camera.stop_all_tracks();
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
        self.optical_frontier
            .as_ref()
            .filter(|s| s.validate().is_ok())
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
        sheet.validate().ok()?;
        let airgap_enforced =
            sheet.airgap_enforced || self.airgap_view.egress_state == AirgapBadgeState::AirgapLocal;
        pn_web::render_optical_frontier_card_html(
            &sheet.workspace_id,
            &sheet.repo_head_short,
            sheet.frame_count,
            sheet.signature_verified,
            airgap_enforced,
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
        let airgap_enforced =
            sheet.airgap_enforced || self.airgap_view.egress_state == AirgapBadgeState::AirgapLocal;
        let airgap = if airgap_enforced { " AIRGAP" } else { "" };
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
}
