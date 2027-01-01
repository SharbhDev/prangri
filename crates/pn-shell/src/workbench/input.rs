//! Keyboard, clipboard, IME, and pointer input.

use pn_core::{
    A11yRole, DirtyReason, GpuBackend, OverlayClickOutcome, OverlayEntry, OverlayLayer, Rect,
    SafetyDecision, UiTelemetryEvent, UiTelemetrySink,
};
use pn_platform::{
    ClipboardPayload, KeyAction, KeyChord, KeyContext, SanitizedClipboard, quarantine_clipboard,
};
use pn_sbc::{KeyEvent, PaneId, WorkspaceKind};
use pn_seam::UiIntent;
use pn_widgets::{EscOutcome, EscPrecedence};

use super::{
    COMMAND_PALETTE_OVERLAY_ID, FIDELITY_POPOVER_OVERLAY_ID, MAX_WORKBENCH_PANE_TEXT_BYTES,
    PrangriWorkbench, WorkbenchClickResult, WorkbenchError, truncate_utf8_prefix,
};

impl PrangriWorkbench {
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
            backdrop_cap: None,
            presentation_regime: None,
            graphics_clamp_reason: None,
        });
    }

    /// Dispatches a keyboard chord through `KeybindingResolver` with strict `SafetyModal` isolation.
    ///
    /// While an IME preedit is active, this method drops raw `Char` input. The `Editor` pane
    /// text, the a11y commit, and `BufferRev` then stay frozen until commit or cancel.
    ///
    /// Focus, workspace morph, and text input wait as a [`UiIntent`] until
    /// [`Self::step_frame`] or the next input applies them.
    pub fn handle_key_chord(&mut self, chord: KeyChord, now_ms: u64) -> Option<KeyAction> {
        self.apply_pending_intents();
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
                    self.dismiss_canvas_turn0_hint();
                    let next = if self.workspace == WorkspaceKind::IdeFull {
                        WorkspaceKind::ThreadFirst
                    } else {
                        WorkspaceKind::IdeFull
                    };
                    self.queue_intent(UiIntent::MorphWorkspace(next), now_ms);
                }
                KeyAction::OpenCommandPalette => {
                    self.dismiss_canvas_turn0_hint();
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
                        | EscOutcome::ClearedFilterOrSelection => {}
                        EscOutcome::Unhandled => {
                            if self.status_bar_peek_open
                                && self.lane_b_quarantine.as_ref().is_none_or(|q| !q.active)
                                && self.optical_frontier.is_none()
                            {
                                self.status_bar_peek_open = false;
                                self.chrome_dirty = true;
                            } else if self.should_show_canvas_turn0_hint() {
                                self.dismiss_canvas_turn0_hint();
                            }
                        }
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
                    if let Some(next) = self.next_focus(true) {
                        self.queue_intent(UiIntent::FocusPane(next), now_ms);
                    }
                }
                KeyAction::FocusPrev => {
                    if let Some(next) = self.next_focus(false) {
                        self.queue_intent(UiIntent::FocusPane(next), now_ms);
                    }
                }
                KeyAction::ToggleRail => {
                    self.dismiss_canvas_turn0_hint();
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
            && chord.alt
            && !chord.ctrl
            && !chord.meta
            && matches!(chord.key, KeyEvent::Char('s' | 'S'))
        {
            self.toggle_status_bar_peek();
            return None;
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
            self.queue_intent(
                UiIntent::InsertChar {
                    pane: PaneId::Editor,
                    col: 0,
                    row: 0,
                    ch,
                },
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
        self.apply_pending_intents();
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

    /// Toggles IME preedit state, freezing `BufferRev` until commit.
    pub fn set_ime_preedit(&mut self, active: bool) {
        self.apply_pending_intents();
        if active {
            self.render_guard.begin_ime_preedit();
        } else {
            self.render_guard.commit_ime_preedit();
        }
        self.overlay_dirty = true;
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
        self.apply_pending_intents();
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
                if self
                    .canvas_turn0_hint_rect()
                    .is_some_and(|r| r.contains(x, y))
                {
                    self.dismiss_canvas_turn0_hint();
                    return WorkbenchClickResult::ChromeOrOutside;
                }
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
}
