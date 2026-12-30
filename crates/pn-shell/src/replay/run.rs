//! Deterministic fixture execution against the workbench.

use pn_core::OverlayLayer;
use pn_platform::ClipboardPayload;
use pn_sbc::{KeyEvent, RiskTier};

use crate::snapshot::{SnapshotCaps, dump_workbench_state_json};
use crate::workbench::PrangriWorkbench;

use super::{ReplayError, ReplayEvent, ReplayOutput, parse_replay_fixture};

/// Executes a replay fixture deterministically and checks workbench invariants and optional hash.
pub fn run_replay_json(
    input_json: &str,
    expected_fnv1a: Option<u64>,
    caps: SnapshotCaps,
) -> Result<ReplayOutput, ReplayError> {
    let fixture = parse_replay_fixture(input_json)?;
    let mut wb = PrangriWorkbench::new(
        fixture.width,
        fixture.height,
        fixture.theme,
        fixture.workspace,
        RiskTier::High,
        fixture.cvd_safe,
    )
    .map_err(|e| ReplayError::Io(e.to_string()))?;

    let mut events_applied = 0usize;
    for ev in fixture.events {
        match ev {
            ReplayEvent::KeyChord { chord, now_ms } => {
                let safety_active_before = wb
                    .overlays()
                    .top()
                    .is_some_and(|e| e.layer == OverlayLayer::SafetyModal);
                let is_esc = chord.key == KeyEvent::Escape && !chord.ctrl && !chord.alt;
                let _ = wb.handle_key_chord(chord, now_ms);
                if safety_active_before
                    && is_esc
                    && !wb.overlays().contains_layer(OverlayLayer::SafetyModal)
                {
                    return Err(ReplayError::Invariant(
                        "Escape dismissed active SafetyModal".to_owned(),
                    ));
                }
            }
            ReplayEvent::SetPaneText { pane, text } => wb.set_pane_text_sanitized(pane, &text),
            ReplayEvent::ClipboardText { text, now_ms } => {
                let _ = wb
                    .handle_clipboard(ClipboardPayload::PlainText(text.into_bytes()), now_ms)
                    .map_err(|e| ReplayError::Invariant(e.to_string()))?;
            }
            ReplayEvent::OpenLaneBQuarantine {
                bundle_id,
                diff,
                now_ms,
            } => {
                let _ = wb
                    .open_lane_b_quarantine_diff(bundle_id, &diff, now_ms)
                    .map_err(|e| ReplayError::Invariant(e.to_string()))?;
            }
            ReplayEvent::ResolveSafetyModal { decision } => {
                let _ = wb.resolve_active_safety_modal(decision);
            }
            ReplayEvent::ReopenMinimizedSafetyModal => {
                let _ = wb.reopen_minimized_safety_modal();
            }
            ReplayEvent::PointerClick { x, y } => {
                let safety_active_before = wb
                    .overlays()
                    .top()
                    .is_some_and(|e| e.layer == OverlayLayer::SafetyModal);
                let _ = wb.handle_pointer_click(x, y);
                if safety_active_before && !wb.overlays().contains_layer(OverlayLayer::SafetyModal)
                {
                    return Err(ReplayError::Invariant(
                        "PointerClick dismissed active SafetyModal".to_owned(),
                    ));
                }
            }
            ReplayEvent::StepFrame { now_us } => {
                let rep = wb
                    .step_frame(now_us)
                    .map_err(|e| ReplayError::Invariant(e.to_string()))?;
                if rep.frame_arena_used_after_reset != 0 {
                    return Err(ReplayError::Invariant(
                        "FrameArena was not reset to 0".to_owned(),
                    ));
                }
            }
        }
        events_applied += 1;
    }

    wb.apply_pending_intents();
    let actual = wb.fnv1a64();
    if let Some(expected) = expected_fnv1a
        && actual != expected
    {
        return Err(ReplayError::ParityMismatch { expected, actual });
    }

    Ok(ReplayOutput {
        fnv1a64: actual,
        events_applied,
        snapshot_json: dump_workbench_state_json(&wb, caps),
    })
}
