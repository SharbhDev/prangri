//! `UiIntent` queue apply path (`ADR-0017` follow-up 1).

use super::*;
use crate::replay::run_replay_json;
use crate::snapshot::SnapshotCaps;

fn workbench() -> PrangriWorkbench {
    PrangriWorkbench::new(
        TEST_WB_W,
        TEST_WB_H,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .unwrap_or_else(|e| panic!("workbench init failed: {e}"))
}

fn step(wb: &mut PrangriWorkbench, now_us: u64) {
    assert!(wb.step_frame(now_us).is_ok());
}

fn press(wb: &mut PrangriWorkbench, ch: char, now_ms: u64) {
    let _ = wb.handle_key_chord(KeyChord::plain(KeyEvent::Char(ch)), now_ms);
}

fn focus_next(wb: &mut PrangriWorkbench) {
    let _ = wb.handle_key_chord(KeyChord::plain(KeyEvent::Tab), 1);
}

fn editor(wb: &PrangriWorkbench) -> &str {
    &wb.pane_text[PaneId::Editor as usize]
}

#[test]
fn step_frame_applies_queued_focus_morph_and_insert_intents() {
    let mut wb = workbench();
    step(&mut wb, 0);
    assert!(!wb.is_dirty());

    focus_next(&mut wb);
    assert_eq!(wb.focused(), PaneId::Editor);
    assert_eq!(wb.intents.len(), 1);
    assert!(wb.is_dirty());
    step(&mut wb, 10_000);
    assert_eq!(wb.focused(), PaneId::Diff);
    assert!(wb.intents.is_empty());
    assert!(!wb.is_dirty());

    press(&mut wb, 'x', 7);
    assert_eq!(editor(&wb), "");
    assert!(wb.last_a11y_commit().is_none());
    step(&mut wb, 20_000);
    assert_eq!(editor(&wb), "x");
    assert!(matches!(
        wb.last_a11y_commit(),
        Some(c) if c.text == "x" && c.timestamp_ms == 7
    ));

    let _ = wb.handle_key_chord(KeyChord::ctrl(KeyEvent::Char('m')), 8);
    assert_eq!(wb.workspace(), WorkspaceKind::IdeFull);
    step(&mut wb, 30_000);
    assert_eq!(wb.workspace(), WorkspaceKind::ThreadFirst);
}

#[test]
fn later_input_applies_queued_intents_first() {
    let mut wb = workbench();
    focus_next(&mut wb);
    focus_next(&mut wb);
    step(&mut wb, 0);
    assert_eq!(wb.focused(), PaneId::Terminal);

    press(&mut wb, 'a', 2);
    press(&mut wb, 'b', 3);
    assert_eq!(
        wb.handle_clipboard(ClipboardPayload::PlainText(b"c".to_vec()), 4),
        Ok(true)
    );
    assert_eq!(editor(&wb), "abc");

    press(&mut wb, 'd', 5);
    wb.set_ime_preedit(true);
    assert_eq!(editor(&wb), "abcd");
    wb.set_ime_preedit(false);

    press(&mut wb, 'e', 6);
    wb.set_pane_text(PaneId::Editor, "new");
    step(&mut wb, 10_000);
    assert_eq!(editor(&wb), "new");

    focus_next(&mut wb);
    let rail = wb
        .pane_rect(PaneId::Rail)
        .unwrap_or_else(|| panic!("rail rect expected"));
    let _ = wb.handle_pointer_click(rail.x + 2, rail.y + 2);
    step(&mut wb, 20_000);
    assert_eq!(wb.focused(), PaneId::Rail);

    let _ = wb.handle_key_chord(KeyChord::ctrl(KeyEvent::Char('m')), 7);
    wb.morph_workspace(WorkspaceKind::IdeFull);
    step(&mut wb, 30_000);
    assert_eq!(wb.workspace(), WorkspaceKind::IdeFull);
}

#[test]
fn replay_applies_intents_that_no_frame_drained() {
    let fixture = r#"{"schema_version":1,"width":640,"height":360,"theme":"prangri-dark",
        "workspace":"ide_full","cvd_safe":false,
        "events":[{"kind":"key_chord","key":"char","ch":"m","ctrl":true,"now_ms":1}]}"#;
    let out = run_replay_json(fixture, None, SnapshotCaps::default())
        .unwrap_or_else(|e| panic!("replay failed: {e}"));
    assert!(
        out.snapshot_json.contains(r#""workspace":"thread_first""#),
        "{}",
        out.snapshot_json
    );
}
