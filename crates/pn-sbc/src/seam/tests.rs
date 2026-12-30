use super::*;

#[test]
fn handle_key_and_view_model_block_bidi_and_invisible_characters() -> Result<(), SbcHostError> {
    let mut host = SbcHost::new(
        320,
        160,
        PlaneCaps::new(true, true),
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )?;
    assert!(!host.dispatch(SbcIntent::Key(KeyEvent::Char('\u{202E}')))?);
    assert!(!host.dispatch(SbcIntent::Key(KeyEvent::Char('\u{200B}')))?);
    assert!(!host.dispatch(SbcIntent::Key(KeyEvent::Char('\u{E0041}')))?);
    assert!(host.dispatch(SbcIntent::Key(KeyEvent::Char('A')))?);

    let mut vm = SbcViewModel::sample_ide(SbcThemeId::PrangriDark, false);
    vm.editor = vec!["x\u{202E}y".to_owned()];
    host.apply_view_model(&vm)?;
    let editor = host.scene().pane(PaneId::Editor);
    assert_eq!(editor.and_then(|g| g.cell(1, 0)).map(|c| c.ch), Some(' '));
    Ok(())
}

#[test]
fn resize_preserves_focus_and_rejects_invalid_size_atomically() -> Result<(), SbcHostError> {
    let mut host = SbcHost::new(
        1024,
        240,
        PlaneCaps::new(true, true),
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )?;
    assert!(host.dispatch(SbcIntent::FocusPane(PaneId::Terminal))?);
    assert_eq!(host.focus().active(), Some(PaneId::Terminal));
    assert!(host.dispatch(SbcIntent::Key(KeyEvent::Char('Z')))?);

    // Oversized resize (> 1080p cap) must fail closed without mutating host state.
    assert!(
        host.dispatch(SbcIntent::Resize {
            width: 4096,
            height: 2160,
        })
        .is_err()
    );
    assert_eq!(host.display().spec().width, 1024);
    assert_eq!(host.display().spec().height, 240);
    assert_eq!(host.focus().active(), Some(PaneId::Terminal));

    // Valid resize preserves focus and cached editor text.
    assert!(host.dispatch(SbcIntent::Resize {
        width: 1280,
        height: 360,
    })?);
    assert_eq!(host.display().spec().width, 1280);
    assert_eq!(host.focus().active(), Some(PaneId::Terminal));
    assert_eq!(
        host.scene()
            .pane(PaneId::Editor)
            .and_then(|g| g.cell(0, 0))
            .map(|c| c.ch),
        Some('Z')
    );
    Ok(())
}

#[test]
fn editor_input_and_paste_enforce_line_and_char_caps() -> Result<(), SbcHostError> {
    let mut host = SbcHost::new(
        320,
        160,
        PlaneCaps::new(true, true),
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )?;
    let long_line = vec![b'x'; SbcHost::MAX_LINE_CHARS + 64];
    assert!(host.dispatch(SbcIntent::Paste(long_line))?);
    assert_eq!(host.editor_lines.len(), 1);
    assert_eq!(
        host.editor_lines[0].chars().count(),
        SbcHost::MAX_LINE_CHARS
    );
    assert!(!host.dispatch(SbcIntent::Key(KeyEvent::Char('y')))?);

    let mut many_lines = Vec::new();
    for _ in 0..(SbcHost::MAX_EDITOR_LINES + 20) {
        many_lines.extend_from_slice(b"a\n");
    }
    assert!(host.dispatch(SbcIntent::Paste(many_lines))?);
    assert_eq!(host.editor_lines.len(), SbcHost::MAX_EDITOR_LINES);
    assert!(!host.dispatch(SbcIntent::Key(KeyEvent::Enter))?);
    Ok(())
}

#[test]
fn apply_view_model_bounds_lines_and_blocks_line_separators_and_fillers() -> Result<(), SbcHostError>
{
    let mut host = SbcHost::new(
        320,
        160,
        PlaneCaps::new(true, true),
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )?;
    for bad in ['\u{2028}', '\u{2029}', '\u{00AD}', '\u{3164}', '\u{FFA0}'] {
        assert!(
            !host.dispatch(SbcIntent::Key(KeyEvent::Char(bad)))?,
            "expected key rejection for U+{:04X}",
            bad as u32
        );
    }

    let long_line = "z".repeat(SbcHost::MAX_LINE_CHARS + 50);
    let mut vm = SbcViewModel::sample_ide(SbcThemeId::PrangriDark, false);
    vm.editor = vec![
        "a\u{2028}\u{2029}\u{00AD}\u{3164}\u{FFA0}b".to_owned(),
        long_line.clone(),
    ];
    vm.rail = (0..(SbcHost::MAX_EDITOR_LINES + 20))
        .map(|_| long_line.clone())
        .collect();
    vm.diff = vm.rail.clone();
    vm.terminal = vm.rail.clone();

    host.apply_view_model(&vm)?;
    assert_eq!(host.editor_lines.len(), 2);
    assert_eq!(
        host.editor_lines[1].chars().count(),
        SbcHost::MAX_LINE_CHARS
    );
    for pane in [PaneId::Rail, PaneId::Diff, PaneId::Terminal] {
        let lines = &host.pane_lines[pane as usize];
        assert_eq!(lines.len(), SbcHost::MAX_EDITOR_LINES);
        assert!(
            lines
                .iter()
                .all(|l| l.chars().count() == SbcHost::MAX_LINE_CHARS)
        );
    }
    let editor = host.scene().pane(PaneId::Editor);
    assert_eq!(editor.and_then(|g| g.cell(0, 0)).map(|c| c.ch), Some('a'));
    for col in 1..=5 {
        assert_eq!(
            editor.and_then(|g| g.cell(col, 0)).map(|c| c.ch),
            Some(' '),
            "expected space replacement at col {col}"
        );
    }
    assert_eq!(editor.and_then(|g| g.cell(6, 0)).map(|c| c.ch), Some('b'));
    Ok(())
}
