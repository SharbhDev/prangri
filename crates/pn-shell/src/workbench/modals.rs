//! `SafetyModal` sheets: receipt, pairing, Lane B quarantine, and resolution.

use pn_core::{
    A11yRole, DirtyReason, OverlayEntry, OverlayLayer, Rect, SafetyDecision, SafetyModalMeta,
};
use pn_sbc::{PaneId, RiskTier};
use pn_seam::{AirgapBadgeState, AirgapReceiptPrompt, ProximityPairingSheet, sanitize_lane_b_text};

use super::{
    AIRGAP_RECEIPT_MODAL_ID, LANE_B_QUARANTINE_MODAL_ID, LaneBDecision, LaneBQuarantineView,
    OPTICAL_FRONTIER_MODAL_ID, PROXIMITY_PAIRING_MODAL_ID, PrangriWorkbench, WorkbenchError,
};

impl PrangriWorkbench {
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

    fn is_valid_lane_b_quarantine(v: &LaneBQuarantineView) -> bool {
        v.active
            && !v.bundle_id.trim().is_empty()
            && v.bundle_id.len() <= 64
            && !v.bundle_id.chars().any(pn_core::is_unsafe_ui_char)
    }

    /// Returns the active, validated Lane B diff quarantine state, failing closed on invalid mutation.
    #[must_use]
    pub fn lane_b_quarantine_view(&self) -> Option<&LaneBQuarantineView> {
        self.lane_b_quarantine
            .as_ref()
            .filter(|v| Self::is_valid_lane_b_quarantine(v))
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

    /// Resolves the active Lane B quarantine review and dismisses its `SafetyModal` barrier.
    pub fn resolve_lane_b_quarantine(&mut self, decision: LaneBDecision) -> Option<String> {
        let view = self.lane_b_quarantine.take()?;
        let valid = Self::is_valid_lane_b_quarantine(&view);
        let effective_decision = if valid {
            decision
        } else {
            LaneBDecision::Rejected
        };
        let safety_decision = match effective_decision {
            LaneBDecision::Approved => SafetyDecision::Allow,
            LaneBDecision::Rejected => SafetyDecision::Deny,
        };
        let _ = self
            .overlays
            .resolve_safety_modal(LANE_B_QUARANTINE_MODAL_ID, safety_decision);
        if effective_decision == LaneBDecision::Rejected {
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
        valid.then_some(view.bundle_id)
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
}
