//! Air-gap, proximity, and DTN posture with their header badges.

use pn_core::{DirtyReason, SafetyDecision};
use pn_seam::{
    AirgapBadgeState, AirgapViewModel, DTN_TELEMETRY_WIRE_BYTES, DtnSpoolHudView, DtnTransportMode,
    ProximityViewModel, sanitize_lane_b_text,
};

use super::{PROXIMITY_PAIRING_MODAL_ID, PrangriWorkbench, WorkbenchError};

impl PrangriWorkbench {
    pub(super) fn dismiss_proximity_pairing_modal_fail_closed(&mut self) {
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
        if view.badge_label.is_empty() {
            view.badge_label =
                AirgapViewModel::from_posture(view.egress_state, view.radio_advisory).badge_label;
        }
        if view
            .pending_receipt
            .as_ref()
            .is_some_and(|r| r.validate().is_err())
        {
            view.pending_receipt = None;
        }
        if view.validate().is_err() {
            view = AirgapViewModel::from_posture(view.egress_state, view.radio_advisory);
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
        } else if !view.radio_active {
            self.proximity_view = ProximityViewModel::disabled();
        } else {
            view.badge_label = Self::sanitize_single_line_badge(&view.badge_label);
            view.hostname_exposure_warning =
                Self::sanitize_single_line_badge(&view.hostname_exposure_warning);
            view.controller_power_disclosure =
                Self::sanitize_single_line_badge(&view.controller_power_disclosure);
            view.oversize_fallback_hint =
                Self::sanitize_single_line_badge(&view.oversize_fallback_hint);
            if view
                .pairing_sheet
                .as_ref()
                .is_some_and(|s| s.validate().is_err())
            {
                view.pairing_sheet = None;
            }
            self.proximity_view = if view.validate().is_ok() {
                view
            } else {
                ProximityViewModel::disabled()
            };
        }
        if !self.proximity_view.is_active_valid() {
            self.dtn_spool_hud = DtnSpoolHudView::disabled();
            self.dismiss_proximity_pairing_modal_fail_closed();
        }
        self.chrome_dirty = true;
    }

    /// Returns the active DTN carrier spool HUD snapshot, failing closed on air-gap or invalid state.
    #[must_use]
    pub fn dtn_spool_hud(&self) -> DtnSpoolHudView {
        if self.airgap_view.egress_state == AirgapBadgeState::AirgapLocal
            || !self.proximity_view.is_active_valid()
            || self.proximity_view.validate().is_err()
            || self.dtn_spool_hud.validate().is_err()
        {
            return DtnSpoolHudView::disabled();
        }
        self.dtn_spool_hud
    }

    /// Updates the DTN carrier spool HUD, failing closed under `AirgapLocal` or inactive radio.
    pub fn set_dtn_spool_hud(&mut self, mut hud: DtnSpoolHudView) {
        if self.airgap_view.egress_state == AirgapBadgeState::AirgapLocal
            || !self.proximity_view.is_active_valid()
            || self.proximity_view.validate().is_err()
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
        if self.airgap_view.egress_state == AirgapBadgeState::AirgapLocal
            || !self.proximity_view.is_active_valid()
            || self.proximity_view.validate().is_err()
        {
            return Ok([0u8; DTN_TELEMETRY_WIRE_BYTES]);
        }
        self.dtn_spool_hud
            .to_binary_wire()
            .map_err(WorkbenchError::InvalidReceipt)
    }

    /// Formats a compact DTN spool HUD badge when proximity radio is active.
    #[must_use]
    pub fn dtn_spool_hud_summary(&self) -> Option<String> {
        if self.airgap_view.egress_state == AirgapBadgeState::AirgapLocal
            || !self.proximity_view.is_active_valid()
            || self.proximity_view.validate().is_err()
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
        if self.airgap_view.validate().is_ok() {
            badges.push(self.airgap_view.badge_label.as_str());
        } else if self.airgap_view.egress_state == AirgapBadgeState::AirgapLocal {
            badges.push(pn_seam::AIRGAP_BADGE_LOCAL);
        }
        if self.airgap_view.egress_state != AirgapBadgeState::AirgapLocal
            && self.proximity_view.is_active_valid()
            && self.proximity_view.validate().is_ok()
            && !self.proximity_view.badge_label.is_empty()
        {
            badges.push(self.proximity_view.badge_label.as_str());
        }
        badges
    }

    /// Returns mandatory proximity disclosures only while active outside `AirgapLocal`.
    #[must_use]
    pub fn proximity_disclosure_lines(&self) -> Vec<String> {
        if self.airgap_view.egress_state == AirgapBadgeState::AirgapLocal
            || !self.proximity_view.is_active_valid()
        {
            return Vec::new();
        }
        let mut sanitized = self.proximity_view.clone();
        sanitized.hostname_exposure_warning =
            Self::sanitize_single_line_badge(&sanitized.hostname_exposure_warning);
        sanitized.controller_power_disclosure =
            Self::sanitize_single_line_badge(&sanitized.controller_power_disclosure);
        sanitized.oversize_fallback_hint =
            Self::sanitize_single_line_badge(&sanitized.oversize_fallback_hint);
        if sanitized.validate().is_err() {
            return Vec::new();
        }
        let mut lines = vec![
            sanitized.hostname_exposure_warning,
            sanitized.controller_power_disclosure,
            Self::sanitize_single_line_badge(&format!(
                "TTL remaining: {}s",
                sanitized.ttl_remaining_secs
            )),
            format!("Fallback: {}", sanitized.oversize_fallback_hint),
        ];
        if let Some(hud) = self.dtn_spool_hud_summary() {
            lines.push(Self::sanitize_single_line_badge(&hud));
        }
        lines
    }

    /// Writes active posture badges into `out` without allocating when `out` has capacity.
    pub(super) fn write_header_badge_text_into(&self, out: &mut String) {
        out.clear();
        if self.airgap_view.validate().is_ok() {
            out.push('[');
            out.push_str(&self.airgap_view.badge_label);
            out.push(']');
        } else if self.airgap_view.egress_state == AirgapBadgeState::AirgapLocal {
            out.push('[');
            out.push_str(pn_seam::AIRGAP_BADGE_LOCAL);
            out.push(']');
        }
        if self.airgap_view.egress_state != AirgapBadgeState::AirgapLocal
            && self.proximity_view.is_active_valid()
            && self.proximity_view.validate().is_ok()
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
            let airgap_enforced = sheet.airgap_enforced
                || self.airgap_view.egress_state == AirgapBadgeState::AirgapLocal;
            let airgap = if airgap_enforced { " AIRGAP" } else { "" };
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
        proximity.is_active_valid() && proximity.validate().is_ok() && hud.validate().is_ok(),
        hud.transport.badge_label(),
        hud.queued_bundles,
        hud.control_bundles,
        hud.bulk_bundles,
        hud.tombstones,
    )
}
