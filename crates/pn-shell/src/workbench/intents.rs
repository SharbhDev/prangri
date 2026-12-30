//! The one apply path for queued [`UiIntent`] commands (`ADR-0017`).
//!
//! Keyboard focus, workspace morph, and text input wait in the queue until
//! [`PrangriWorkbench::step_frame`]. Each later call that reads or writes that state
//! applies the queue first, so input order stays stable between frames.

use pn_core::A11yRole;
use pn_sbc::PaneId;
use pn_seam::UiIntent;

use super::PrangriWorkbench;

impl PrangriWorkbench {
    /// Queues `intent` with the input time that its accessibility commit keeps.
    pub(super) fn queue_intent(&mut self, intent: UiIntent, now_ms: u64) {
        self.pending_input_ms = now_ms;
        // Cannot fail: each input applies the queue before it pushes one intent.
        let _ = self.intents.push(intent);
    }

    /// Applies all queued intents in order.
    pub(crate) fn apply_pending_intents(&mut self) {
        if self.intents.is_empty() {
            return;
        }
        let mut queue = core::mem::take(&mut self.intents);
        // Cannot fail: the callback returns `Ok` and the taken queue is not shared.
        let _ = queue.drain_with(|intent| {
            self.apply_intent(intent);
            Ok(())
        });
        self.intents = queue;
    }

    fn apply_intent(&mut self, intent: UiIntent) {
        match intent {
            UiIntent::FocusPane(pane) => {
                self.focused = pane;
                self.sync_focus_scope();
            }
            UiIntent::MorphWorkspace(next) => self.apply_workspace(next),
            // The workbench takes text in the `Editor` pane only.
            UiIntent::InsertChar { ch, .. } => self.apply_editor_char(ch),
            // The workbench never queues these commands.
            UiIntent::ScrollUp { .. }
            | UiIntent::SetSafetyTier { .. }
            | UiIntent::SetMorphLevel { .. }
            | UiIntent::InvalidatePane(_) => {}
        }
    }

    fn apply_editor_char(&mut self, ch: char) {
        let text = &mut self.pane_text[PaneId::Editor as usize];
        text.push(ch);
        let text = text.clone();
        self.dirty_panes[PaneId::Editor as usize] = true;
        self.render_guard.record_edit();
        self.last_a11y_commit = Some(self.a11y.push_input_update(
            PaneId::Editor as u64 + 1,
            A11yRole::TextInput,
            "Editor".to_owned(),
            text,
            self.pending_input_ms,
        ));
    }
}
