// Test cases, included so that test names do not change.

#[test]
fn m29_bounded_sanitization_blocks_zero_width_secret_smuggling_and_widget_oversized_inputs() {
    use pn_core::telemetry::MAX_TELEMETRY_TEXT_BYTES;
    use pn_core::{
        DEFAULT_RING_MAX_BYTES, GpuBackend, RingTelemetrySink, UiTelemetryEvent, UiTelemetrySink,
        WidgetId, is_unsafe_ui_char, sanitize_bounded_ui_text,
    };
    use pn_widgets::{
        MAX_MARKDOWN_LINE_BYTES, MAX_TEXT_AREA_LINE_BYTES, TextArea, parse_markdown_lines,
    };

    let mut huge = concat!(
        "sk-\u{200B}m29leak12345 ",
        "pass\u{200C}word=m29hunter2 ",
        "Bea\u{202E}rer m29tok9876 ",
        "sk-\nm29nlsecret ",
        "\x1b[31m\u{0600}\u{1BCA0}\u{1D173}\u{E0041}"
    )
    .to_owned();
    huge.push_str(&"x".repeat(256 * 1024));

    let cleaned = sanitize_bounded_ui_text(&huge, 256);
    assert!(cleaned.len() <= 256);
    assert!(!cleaned.chars().any(is_unsafe_ui_char));
    for leak in ["m29leak12345", "m29hunter2", "m29tok9876", "m29nlsecret"] {
        assert!(!cleaned.contains(leak), "leaked {leak} in: {cleaned}");
    }

    let mut sink = RingTelemetrySink::new(DEFAULT_RING_MAX_BYTES);
    sink.record(UiTelemetryEvent {
        backend: GpuBackend::Metal,
        adapter_name: huge.clone(),
        is_software_fallback: false,
        device_lost_events: 0,
        web_gpu_fallback_reason: None,
        frame_p99_us: 0,
        untouched_pane_repaints: 0,
        timestamp_ms: 1,
        is_startup: true,
        note: huge,
        backdrop_cap: None,
        presentation_regime: None,
        graphics_clamp_reason: None,
    });
    let Some(startup) = sink.pinned_startup() else {
        panic!("expected pinned startup event");
    };
    for field in [&startup.adapter_name, &startup.note] {
        assert!(field.len() <= MAX_TELEMETRY_TEXT_BYTES);
        assert!(!field.chars().any(is_unsafe_ui_char));
        for leak in ["m29leak12345", "m29hunter2", "m29tok9876", "m29nlsecret"] {
            assert!(!field.contains(leak), "telemetry leaked {leak}");
        }
    }

    let mut md_hostile = "### sk-\u{200B}m29mdleak \u{202E}\u{E0041}".to_owned();
    md_hostile.push_str(&"m".repeat(128 * 1024));
    let lines = parse_markdown_lines(&md_hostile);
    assert_eq!(lines.len(), 1);
    assert!(lines[0].text.len() <= MAX_MARKDOWN_LINE_BYTES);
    assert!(!lines[0].text.contains("m29mdleak"));
    assert!(!lines[0].text.chars().any(is_unsafe_ui_char));

    let mut area = TextArea::new(WidgetId(929), "Notes", "Type", 16, 128);
    let mut ta_hostile = "pass\u{200C}word=m29taleak \u{202E}\u{1BCA0}".to_owned();
    ta_hostile.push_str(&"t".repeat(128 * 1024));
    area.set_text(&ta_hostile);
    let ta_text = area.text();
    assert!(ta_text.len() <= MAX_TEXT_AREA_LINE_BYTES);
    assert!(!ta_text.contains("m29taleak"));
    assert!(!ta_text.chars().any(is_unsafe_ui_char));
}

#[test]
fn m30_streaming_and_tabular_widgets_bound_raw_scan_and_block_split_secret_smuggling() {
    use pn_core::{WidgetId, is_unsafe_ui_char};
    use pn_widgets::{
        CommandBar, CommandBarItem, DataTable, LogEntry, LogLevel, LogStreamViewer,
        MAX_COMMAND_LABEL_BYTES, MAX_LOG_MESSAGE_BYTES, MAX_NOTIFICATION_TEXT_BYTES,
        MAX_TABLE_CELL_BYTES, MAX_TERMINAL_LINE_BYTES, MAX_TIMELINE_TEXT_BYTES,
        NotificationCenter, NotificationEntry, TableColumn, TableRow, TerminalLine,
        TerminalLineKind, TerminalPane, TimelineEvent, TimelineFeed, ToastSeverity,
    };

    let mut huge = concat!(
        "sk-\u{200B}m30leak12345 ",
        "pass\u{200C}word=m30hunter2 ",
        "Bea\u{202E}rer m30tok9876 ",
        "sk-\nm30nlsecret ",
        "\x1b[31m\u{0600}\u{1BCA0}\u{1D173}\u{E0041}"
    )
    .to_owned();
    huge.push_str(&"x".repeat(128 * 1024));

    let assert_clean = |name: &str, value: &str, max_bytes: usize| {
        assert!(
            value.len() <= max_bytes,
            "{name} exceeded {max_bytes}: {}",
            value.len()
        );
        assert!(
            !value.chars().any(is_unsafe_ui_char),
            "{name} leaked unsafe char"
        );
        for leak in ["m30leak12345", "m30hunter2", "m30tok9876", "m30nlsecret"] {
            assert!(!value.contains(leak), "{name} leaked {leak}");
        }
    };

    let mut logs = LogStreamViewer::new(WidgetId(930), &huge, 16, 128);
    logs.push_entry(LogEntry::new(1, 1, LogLevel::Error, &huge, &huge));
    for entry in logs.entries() {
        assert_clean("log.source", &entry.source, MAX_LOG_MESSAGE_BYTES);
        assert_clean("log.message", &entry.message, MAX_LOG_MESSAGE_BYTES);
    }

    let mut term = TerminalPane::new(WidgetId(931), &huge, 16, 128);
    term.push_line(TerminalLine::new(1, TerminalLineKind::Output, &huge));
    for line in term.lines() {
        assert_clean("term.text", &line.text, MAX_TERMINAL_LINE_BYTES);
    }

    let bar = CommandBar::new(
        WidgetId(932),
        &huge,
        vec![CommandBarItem::button(1, &huge)],
    );
    for item in bar.items() {
        assert_clean("cmd.label", &item.label, MAX_COMMAND_LABEL_BYTES);
    }

    let table = DataTable::new(
        WidgetId(933),
        &huge,
        vec![TableColumn::new(1, &huge, 16)],
        vec![TableRow::new(1, vec![huge.clone()])],
        16,
        128,
    );
    for col in table.columns() {
        assert_clean("table.col", &col.title, MAX_TABLE_CELL_BYTES);
    }
    for row in table.rows() {
        for cell in &row.cells {
            assert_clean("table.cell", cell, MAX_TABLE_CELL_BYTES);
        }
    }

    let mut notifs = NotificationCenter::new(WidgetId(934), &huge, 16, 128);
    notifs.push(NotificationEntry::new(
        1,
        ToastSeverity::Warn,
        &huge,
        &huge,
        1,
    ));
    for entry in notifs.entries() {
        assert_clean("notif.title", &entry.title, MAX_NOTIFICATION_TEXT_BYTES);
        assert_clean("notif.body", &entry.body, MAX_NOTIFICATION_TEXT_BYTES);
    }

    let feed = TimelineFeed::new(
        WidgetId(935),
        &huge,
        vec![TimelineEvent::new(
            1,
            ToastSeverity::Info,
            &huge,
            &huge,
            &huge,
        )],
        16,
        128,
    );
    for ev in feed.events() {
        assert_clean("tl.timestamp", &ev.timestamp, MAX_TIMELINE_TEXT_BYTES);
        assert_clean("tl.actor", &ev.actor, MAX_TIMELINE_TEXT_BYTES);
        assert_clean("tl.summary", &ev.summary, MAX_TIMELINE_TEXT_BYTES);
    }
}

#[test]
fn m31_remaining_composites_bound_raw_scan_and_block_split_secret_smuggling() {
    use pn_core::{A11yNodeSpec, AriaMirrorBuilder, WidgetId, is_unsafe_ui_char};
    use pn_sbc::SbcThemeId;
    use pn_widgets::{
        AccordionGroup, AccordionSection, ActionItem, AlertBanner, BentoCard, BentoGrid,
        ContextMenu, DialogSheet, DrawerEdge, DrawerSheet, GaugeTone, HitMap, KanbanBoard,
        KanbanCard, KanbanColumn, KanbanPriority, MAX_ACCORDION_TEXT_BYTES, MAX_ALERT_TEXT_BYTES,
        MAX_BENTO_TEXT_BYTES, MAX_DIALOG_TEXT_BYTES, MAX_DRAWER_TEXT_BYTES,
        MAX_INSPECTOR_TEXT_BYTES, MAX_KANBAN_TEXT_BYTES, MAX_MENU_TEXT_BYTES,
        MAX_TOOLTIP_BYTES, MAX_TREE_LABEL_BYTES, MAX_WIZARD_TEXT_BYTES, MenuItem, PaintContext,
        PropertyEntry, PropertyInspector, RenderContext, StepperWizard, SurfaceProfile,
        ToastSeverity, TooltipPopover, TreeNode, TreeView, WizardStep,
    };

    let mut huge = concat!(
        "sk-\u{200B}m31leak12345 ",
        "pass\u{200C}word=m31hunter2 ",
        "Bea\u{202E}rer m31tok9876 ",
        "sk-\nm31nlsecret ",
        "\x1b[31m\u{0600}\u{1BCA0}\u{1D173}\u{E0041}"
    )
    .to_owned();
    huge.push_str(&"z".repeat(128 * 1024));

    let assert_clean = |name: &str, value: &str, max_bytes: usize| {
        assert!(
            value.len() <= max_bytes,
            "{name} exceeded {max_bytes}: {}",
            value.len()
        );
        assert!(
            !value.chars().any(is_unsafe_ui_char),
            "{name} leaked unsafe char"
        );
        for leak in ["m31leak12345", "m31hunter2", "m31tok9876", "m31nlsecret"] {
            assert!(!value.contains(leak), "{name} leaked {leak}");
        }
    };

    let acc = AccordionGroup::new(
        WidgetId(940),
        &huge,
        vec![AccordionSection::new(1, &huge, &huge, true)],
        false,
    );
    assert_clean("acc.label", acc.a11y_label(), MAX_ACCORDION_TEXT_BYTES);
    for sec in acc.sections() {
        assert_clean("acc.title", &sec.title, MAX_ACCORDION_TEXT_BYTES);
        assert_clean("acc.body", &sec.body, MAX_ACCORDION_TEXT_BYTES);
    }

    let menu = ContextMenu::new(
        WidgetId(941),
        &huge,
        vec![MenuItem::action(1, &huge)],
        0,
        0,
        true,
    );
    assert_clean("menu.label", menu.a11y_label(), MAX_MENU_TEXT_BYTES);
    for item in menu.items() {
        assert_clean("menu.item", &item.label, MAX_MENU_TEXT_BYTES);
    }

    let dlg = DialogSheet::new(
        WidgetId(942),
        &huge,
        &huge,
        vec![ActionItem::new(1, "OK")],
        true,
    );
    assert_clean("dlg.title", dlg.title(), MAX_DIALOG_TEXT_BYTES);
    assert_clean("dlg.body", dlg.body(), MAX_DIALOG_TEXT_BYTES);

    let drawer = DrawerSheet::new(
        WidgetId(943),
        DrawerEdge::Right,
        &huge,
        vec![huge.clone()],
        160,
        true,
    );
    assert_clean("drawer.title", drawer.title(), MAX_DRAWER_TEXT_BYTES);
    for line in drawer.lines() {
        assert_clean("drawer.line", line, MAX_DRAWER_TEXT_BYTES);
    }

    let board = KanbanBoard::new(
        WidgetId(944),
        &huge,
        vec![KanbanColumn::new(
            1,
            &huge,
            vec![KanbanCard::new(1, &huge, KanbanPriority::P0)],
        )],
    );
    assert_clean("kanban.label", board.a11y_label(), MAX_KANBAN_TEXT_BYTES);
    for col in board.columns() {
        assert_clean("kanban.col", &col.title, MAX_KANBAN_TEXT_BYTES);
        for card in &col.cards {
            assert_clean("kanban.card", &card.title, MAX_KANBAN_TEXT_BYTES);
        }
    }

    let inspector = PropertyInspector::new(
        WidgetId(945),
        &huge,
        vec![PropertyEntry::new(1, &huge, &huge, &huge)],
        16,
        128,
    );
    assert_clean(
        "insp.label",
        inspector.a11y_label(),
        MAX_INSPECTOR_TEXT_BYTES,
    );
    for e in inspector.entries() {
        assert_clean("insp.section", &e.section, MAX_INSPECTOR_TEXT_BYTES);
        assert_clean("insp.key", &e.key, MAX_INSPECTOR_TEXT_BYTES);
        assert_clean("insp.value", &e.value, MAX_INSPECTOR_TEXT_BYTES);
    }

    let tree = TreeView::new(
        WidgetId(946),
        &huge,
        vec![TreeNode::branch(1, None, 0, &huge, true)],
        16,
        128,
    );
    assert_clean("tree.label", tree.a11y_label(), MAX_TREE_LABEL_BYTES);
    for node in tree.nodes() {
        assert_clean("tree.node", &node.label, MAX_TREE_LABEL_BYTES);
    }

    let alert = AlertBanner::new(WidgetId(947), ToastSeverity::Warn, &huge, &huge);
    assert_clean("alert.label", alert.a11y_label(), MAX_ALERT_TEXT_BYTES);
    assert_clean(
        "alert.banner",
        &alert.format_banner(),
        MAX_ALERT_TEXT_BYTES * 2 + 32,
    );

    let bento = BentoGrid::new(
        WidgetId(948),
        &huge,
        vec![BentoCard::new(1, 4, &huge, &huge, &huge, GaugeTone::Info)],
    );
    assert_clean("bento.label", bento.a11y_label(), MAX_BENTO_TEXT_BYTES);
    for card in bento.cards() {
        assert_clean("bento.eyebrow", &card.eyebrow, MAX_BENTO_TEXT_BYTES);
        assert_clean("bento.title", &card.title, MAX_BENTO_TEXT_BYTES);
        assert_clean("bento.body", &card.body, MAX_BENTO_TEXT_BYTES);
    }

    let tip = TooltipPopover::new(WidgetId(949), &huge, &huge, 10, 10, true);
    assert_clean("tip.label", tip.a11y_label(), MAX_TOOLTIP_BYTES);
    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 0);
    let mut list = SrxDisplayList::new();
    let mut glyphs = String::new();
    let mut shaped = Vec::new();
    let mut hits = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyphs,
            &mut shaped,
            &mut hits,
            Some(&mut aria),
            &render,
        );
        assert!(tip.paint(&mut ctx, Rect::new(0, 0, 320, 200)).is_ok());
    }
    let snap = aria.finish();
    for node in &snap.nodes {
        assert_clean("tip.aria.label", &node.label, MAX_TOOLTIP_BYTES);
        assert_clean("tip.aria.value", &node.value_text, MAX_TOOLTIP_BYTES);
    }

    let wiz = StepperWizard::new(WidgetId(950), &huge, vec![WizardStep::new(1, &huge, &huge)]);
    assert_clean("wiz.label", wiz.a11y_label(), MAX_WIZARD_TEXT_BYTES);
    for step in wiz.steps() {
        assert_clean("wiz.step.label", &step.label, MAX_WIZARD_TEXT_BYTES);
        assert_clean("wiz.step.detail", &step.detail, MAX_WIZARD_TEXT_BYTES);
    }
}

#[test]
fn m32_migrated_controls_and_split_tab_strip_bound_raw_scan_and_block_split_secret_smuggling() {
    use pn_core::{AriaMirrorBuilder, Rect, SrxDisplayList, WidgetId, is_unsafe_ui_char};
    use pn_layout::FlexDirection;
    use pn_sbc::SbcThemeId;
    use pn_widgets::{
        ActionItem, ActionList, ActionListOrientation, AvatarBadge, BreadcrumbSegment,
        BreadcrumbTrail, Combobox, HitMap, LinkButton, LinkTargetKind, MAX_ACTION_LABEL_BYTES,
        MAX_AVATAR_NAME_BYTES, MAX_BREADCRUMB_LABEL_BYTES, MAX_COMBOBOX_QUERY_BYTES,
        MAX_LINK_LABEL_BYTES, MAX_SELECT_LABEL_BYTES, MAX_TAB_LABEL_BYTES, MAX_TAG_BYTES,
        MAX_TEXT_FIELD_BYTES, MAX_TEXT_FIELD_META_BYTES, MAX_TOGGLE_LABEL_BYTES, PaintContext,
        PresenceStatus, RenderContext, SelectControl, SplitTabStrip, SurfaceProfile, TabItem,
        TagInput, TextField, TextFieldValidation, ToggleControl, ToggleKind,
    };

    let mut huge = concat!(
        "sk-\u{200B}m32leak12345 ",
        "pass\u{200C}word=m32hunter2 ",
        "Bea\u{202E}rer m32tok9876 ",
        "sk-\nm32nlsecret ",
        "\x1b[31m\u{0600}\u{1BCA0}\u{1D173}\u{E0041}"
    )
    .to_owned();
    huge.push_str(&"x".repeat(128 * 1024));

    let assert_clean = |name: &str, text: &str, max_bytes: usize| {
        assert!(
            text.len() <= max_bytes,
            "{name} len {} > {max_bytes}",
            text.len()
        );
        assert!(
            !text.chars().any(is_unsafe_ui_char),
            "{name} retained unsafe UI char"
        );
        for leak in ["m32leak12345", "m32hunter2", "m32tok9876", "m32nlsecret"] {
            assert!(!text.contains(leak), "{name} leaked {leak} in: {text}");
        }
    };

    let strip = SplitTabStrip::new(
        WidgetId(960),
        &huge,
        vec![TabItem::new(1, &huge)],
        FlexDirection::Row,
        5_000,
        4,
    );
    for tab in strip.tabs() {
        assert_clean("strip.tab", &tab.label, MAX_TAB_LABEL_BYTES);
    }

    let list = ActionList::new(
        WidgetId(961),
        &huge,
        vec![ActionItem::new(1, &huge).with_detail(&huge)],
        ActionListOrientation::Vertical,
    );
    for item in list.items() {
        assert_clean("list.label", &item.label, MAX_ACTION_LABEL_BYTES);
        if let Some(detail) = item.detail.as_deref() {
            assert_clean("list.detail", detail, MAX_ACTION_LABEL_BYTES);
        }
    }

    let avatar = AvatarBadge::new(WidgetId(962), &huge, PresenceStatus::Online);
    assert_clean("avatar.name", avatar.display_name(), MAX_AVATAR_NAME_BYTES);

    let crumbs = BreadcrumbTrail::new(WidgetId(963), &huge, vec![BreadcrumbSegment::new(1, &huge)]);
    for seg in crumbs.segments() {
        assert_clean("crumb.seg", &seg.label, MAX_BREADCRUMB_LABEL_BYTES);
    }

    let mut combo = Combobox::new(WidgetId(964), &huge, &huge, vec![ActionItem::new(1, &huge)]);
    combo.set_query(&huge);
    assert_clean("combo.query", combo.query(), MAX_COMBOBOX_QUERY_BYTES);

    let link = LinkButton::new(
        WidgetId(965),
        &huge,
        "https://example.com",
        LinkTargetKind::External,
    );
    assert_clean("link.label", link.label(), MAX_LINK_LABEL_BYTES);

    let select = SelectControl::new(WidgetId(966), &huge, &huge, vec![ActionItem::new(1, &huge)]);
    assert_clean("select.label", select.label(), MAX_SELECT_LABEL_BYTES);
    for opt in select.options() {
        assert_clean("select.opt", &opt.label, MAX_SELECT_LABEL_BYTES);
    }

    let tags = TagInput::new(WidgetId(967), &huge, vec![huge.clone()]);
    for tag in tags.tags() {
        assert_clean("tag.item", tag, MAX_TAG_BYTES);
    }

    let toggle = ToggleControl::new(WidgetId(968), ToggleKind::Switch, &huge, true);
    assert_clean("toggle.label", toggle.label(), MAX_TOGGLE_LABEL_BYTES);

    let mut field = TextField::new(WidgetId(969), &huge, &huge, 1024);
    field.set_validation(TextFieldValidation::Invalid {
        message: huge.clone(),
    });
    let _ = field.set_text(&huge);
    if let TextFieldValidation::Invalid { message } = field.validation() {
        assert_clean("field.validation", message, MAX_TEXT_FIELD_META_BYTES);
    }

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 0);
    let mut list = SrxDisplayList::new();
    let mut glyphs = String::new();
    let mut shaped = Vec::new();
    let mut hits = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyphs,
            &mut shaped,
            &mut hits,
            Some(&mut aria),
            &render,
        );
        assert!(strip.paint(&mut ctx, Rect::new(0, 0, 320, 120)).is_ok());
        assert!(tags.paint(&mut ctx, Rect::new(0, 120, 320, 48)).is_ok());
        assert!(field.paint(&mut ctx, Rect::new(0, 168, 320, 40)).is_ok());
    }
    assert_clean("paint.glyphs", &glyphs, MAX_TEXT_FIELD_BYTES + 2_048);
    let snap = aria.finish();
    for node in &snap.nodes {
        assert_clean("aria.label", &node.label, MAX_TEXT_FIELD_BYTES + 2_048);
        assert_clean("aria.value", &node.value_text, MAX_TEXT_FIELD_BYTES + 2_048);
    }
}

#[test]
fn m33_a11y_snapshot_fidelity_and_dom_aria_bound_scans_and_block_split_secrets() {
    use pn_core::{
        A11yCoalescer, A11yLivePoliteness, A11yRole, A11yStateFlags, AriaMirrorBuilder,
        FidelityPressureEvent, MAX_A11Y_LABEL_BYTES, MAX_A11Y_TEXT_BYTES, OverlayDispatcher, Rect,
        is_unsafe_ui_char,
    };
    use pn_sbc::{RiskTier, SbcThemeId, WorkspaceKind};
    use pn_shell::{PrangriWorkbench, SnapshotCaps, dump_workbench_state_json};
    use pn_web::{MAX_ARIA_ANNOUNCEMENT_CHARS, WebDomBridge};

    let mut huge = concat!(
        "sk-\u{200B}m33leak12345 ",
        "pass\u{200C}word=m33hunter2 ",
        "Bea\u{202E}rer m33tok9876 ",
        "sk-\nm33nlsecret ",
        "\x1b[31m\u{0600}\u{1BCA0}\u{1D173}\u{E0041}"
    )
    .to_owned();
    huge.push_str(&"x".repeat(128 * 1024));

    let leaks = ["m33leak12345", "m33hunter2", "m33tok9876", "m33nlsecret"];

    let mut builder = AriaMirrorBuilder::new();
    assert!(builder.push_node(
        10,
        None,
        A11yRole::Region,
        Rect::new(0, 0, 120, 40),
        A11yStateFlags::default(),
        A11yLivePoliteness::Off,
        &huge,
        &huge,
        &huge,
    ));
    let snap = builder.finish();
    for field in [
        snap.nodes[0].label.as_str(),
        snap.nodes[0].value_text.as_str(),
        snap.nodes[0].description.as_str(),
    ] {
        assert!(field.len() <= MAX_A11Y_LABEL_BYTES);
        assert!(!field.chars().any(is_unsafe_ui_char));
        for leak in leaks {
            assert!(!field.contains(leak), "leaked {leak} in aria node");
        }
    }

    let mut commit_payload = concat!(
        "line1\n\t",
        "sk-\u{200B}m33leak12345 ",
        "pass\u{200C}word=m33hunter2 ",
        "Bea\u{202E}rer m33tok9876 ",
        "\x1b[31m\u{0600}\u{1BCA0}\u{1D173}\u{E0041}"
    )
    .to_owned();
    commit_payload.push_str(&"x".repeat(128 * 1024));

    let mut coalescer = A11yCoalescer::new();
    let commit =
        coalescer.push_input_update(11, A11yRole::TextInput, huge.clone(), commit_payload, 100);
    assert!(commit.text.len() <= MAX_A11Y_TEXT_BYTES);
    assert!(commit.text.contains('\n') && commit.text.contains('\t'));
    assert!(
        commit
            .text
            .chars()
            .all(|ch| matches!(ch, '\n' | '\t') || !is_unsafe_ui_char(ch))
    );
    for leak in ["m33leak12345", "m33hunter2", "m33tok9876"] {
        assert!(!commit.text.contains(leak), "leaked {leak} in commit text");
    }

    let mut wb = match PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    ) {
        Ok(w) => w,
        Err(err) => panic!("workbench init: {err}"),
    };
    let _ = wb.apply_external_pressure(FidelityPressureEvent::default(), &huge, 1);
    let json = dump_workbench_state_json(&wb, SnapshotCaps::default());
    for leak in leaks {
        assert!(!json.contains(leak), "leaked {leak} in snapshot JSON");
    }

    let mut dom = WebDomBridge::new();
    let ann = dom.announce_live(&huge);
    assert!(ann.text.chars().count() <= MAX_ARIA_ANNOUNCEMENT_CHARS);
    assert!(!ann.text.chars().any(is_unsafe_ui_char));
    for leak in leaks {
        assert!(!ann.text.contains(leak), "leaked {leak} in announcement");
    }

    let overlays = OverlayDispatcher::new();
    let _ = dom.sync_aria_mirror(&snap, &overlays);
    for node in dom.mirror_nodes() {
        for field in [
            node.label.as_str(),
            node.value_text.as_str(),
            node.description.as_str(),
        ] {
            assert!(!field.chars().any(is_unsafe_ui_char));
            for leak in leaks {
                assert!(!field.contains(leak), "leaked {leak} in DOM mirror node");
            }
        }
    }
}

#[test]
fn m34_assurance_layer1_widgets_and_text_edit_bound_scans_and_block_split_secrets() {
    use pn_core::{A11yNodeSpec, MAX_A11Y_LABEL_BYTES, is_unsafe_ui_char};
    use pn_sbc::RiskTier;
    use pn_widgets::{
        AssuranceBannerTone, AssuranceCardExtV1, AssuranceTrustRank, CommandPaletteWidget,
        DiffFileSection, MAX_ALERT_TEXT_BYTES, PaletteItem, PlanChecklistWidget, PlanStepItem,
        PlanStepKind, SafetyCapsuleCard, TextEditPrimitive, UnifiedDiffWidget,
        format_ambient_usage_badge, format_assurance_banner,
    };

    let mut huge = concat!(
        "sk-\u{200B}m34leak12345 ",
        "pass\u{200C}word=m34hunter2 ",
        "Bea\u{202E}rer m34tok9876 ",
        "sk-\nm34nlsecret ",
        "\x1b[31m\u{0600}\u{1BCA0}\u{1D173}\u{E0041}"
    )
    .to_owned();
    huge.push_str(&"x".repeat(128 * 1024));
    let all_leaks = ["m34leak12345", "m34hunter2", "m34tok9876", "m34nlsecret"];
    let inline_leaks = ["m34leak12345", "m34hunter2", "m34tok9876"];

    let assert_clean = |name: &str, text: &str, max_bytes: usize, leaks: &[&str]| {
        assert!(
            text.len() <= max_bytes,
            "{name} len {} > {max_bytes}",
            text.len()
        );
        assert!(
            !text.chars().any(is_unsafe_ui_char),
            "{name} retained unsafe UI char"
        );
        let lower = text.to_ascii_lowercase();
        for leak in leaks {
            assert!(!lower.contains(leak), "{name} leaked {leak} in: {text}");
        }
    };

    let ext = match AssuranceCardExtV1::new(AssuranceTrustRank::Untrusted, "external-pr-diff") {
        Ok(v) => v,
        Err(err) => panic!("assurance ext init: {err}"),
    };
    let banner =
        match format_assurance_banner(AssuranceBannerTone::Blocked, &huge, true, true, Some(&ext)) {
            Ok(Some(v)) => v,
            Ok(None) => panic!("expected assurance banner"),
            Err(err) => panic!("assurance banner failed: {err}"),
        };
    assert_clean(
        "assurance.detail",
        &banner.detail,
        MAX_ALERT_TEXT_BYTES,
        &all_leaks,
    );

    let diff =
        UnifiedDiffWidget::from_sections(1, &huge, vec![DiffFileSection::new(&huge, vec![])], 64);
    assert_clean(
        "diff.label",
        diff.a11y_label(),
        MAX_A11Y_LABEL_BYTES,
        &all_leaks,
    );
    assert_clean(
        "diff.header",
        &diff.lines()[0].text,
        1_024 + 64,
        &inline_leaks,
    );

    let plan = PlanChecklistWidget::new(
        2,
        &huge,
        vec![PlanStepItem {
            id: 1,
            kind: PlanStepKind::Run,
            summary: huge.clone(),
            selected: true,
            risk: RiskTier::High,
        }],
        64,
    );
    assert_clean(
        "plan.label",
        plan.a11y_label(),
        MAX_A11Y_LABEL_BYTES,
        &all_leaks,
    );
    let row0 = plan.format_row(0).unwrap_or_default();
    assert_clean("plan.row0", &row0, 1_024 + 64, &inline_leaks);

    let palette = CommandPaletteWidget::new(
        3,
        &huge,
        vec![PaletteItem {
            id: 1,
            label: huge.clone(),
            shortcut: huge.clone(),
            category: huge.clone(),
        }],
        8,
    );
    assert_clean(
        "palette.label",
        palette.a11y_label(),
        MAX_A11Y_LABEL_BYTES,
        &all_leaks,
    );
    if let Some(item) = palette.selected_item() {
        assert_clean(
            "palette.item.label",
            &item.label,
            MAX_A11Y_LABEL_BYTES,
            &all_leaks,
        );
        assert_clean(
            "palette.item.shortcut",
            &item.shortcut,
            MAX_A11Y_LABEL_BYTES,
            &all_leaks,
        );
        assert_clean(
            "palette.item.category",
            &item.category,
            MAX_A11Y_LABEL_BYTES,
            &all_leaks,
        );
    }

    let capsule = SafetyCapsuleCard::new(4, &huge, &huge, RiskTier::High, true);
    assert_clean(
        "capsule.label",
        capsule.a11y_label(),
        MAX_A11Y_LABEL_BYTES,
        &all_leaks,
    );
    assert_clean(
        "capsule.summary",
        capsule.summary(),
        MAX_A11Y_LABEL_BYTES,
        &all_leaks,
    );

    let (badge, _) = format_ambient_usage_badge(10, 5, 100, 1_000, &huge);
    assert_clean("usage.badge", &badge, 1_024 + 64, &inline_leaks);

    let mut edit = TextEditPrimitive::new(128);
    let _ = edit.paste(&huge);
    assert!(edit.text().len() <= 128);
    assert!(!edit.text().chars().any(is_unsafe_ui_char));
    let _ = edit.set_preedit(&huge, &[], 0);
    if let Some(pre) = edit.preedit() {
        assert!(pre.text.len() <= 128);
        assert!(!pre.text.chars().any(is_unsafe_ui_char));
    }
}
