// Test cases, included so that test names do not change.

#[test]
fn hostile_m3b_batch12_widgets_enforce_bounds_sanitization_and_unique_aria() {
    use pn_core::{AriaMirrorBuilder, WidgetId};
    use pn_sbc::SbcThemeId;
    use pn_widgets::{
        BentoCard, BentoGrid, ComparisonMatrix, ComparisonRow, CtaBadge, GaugeMetric, GaugeTone,
        HitMap, IslandCtaCard, MAX_BENTO_CARDS, MAX_COMPARE_ROWS, MAX_CTA_BADGES,
        MAX_GAUGE_METRICS, MAX_PIPELINE_STAGES, PaintContext, PipelineFlowDiagram, PipelineStage,
        RadialGaugeStrip, RenderContext, SurfaceProfile,
    };

    let evil = "tok=sk-1234567890abcdef\x1b[31m\u{202E}\u{200B}\u{206A}\u{E0041}";
    let gauges = RadialGaugeStrip::new(
        WidgetId(u64::MAX),
        evil,
        (0..(MAX_GAUGE_METRICS + 6))
            .map(|i| GaugeMetric::new(i as u64, evil, evil, evil, u8::MAX, GaugeTone::Danger))
            .collect(),
    );
    assert_eq!(gauges.metrics().len(), MAX_GAUGE_METRICS);
    assert!(gauges.metrics().iter().all(|m| m.pct == 100));

    let matrix = ComparisonMatrix::new(
        WidgetId(u64::MAX),
        evil,
        evil,
        evil,
        (0..(MAX_COMPARE_ROWS + 6))
            .map(|i| {
                ComparisonRow::new(
                    i as u64,
                    evil,
                    evil,
                    u8::MAX,
                    evil,
                    u8::MAX,
                    evil,
                    GaugeTone::Ok,
                )
            })
            .collect(),
    )
    .with_evidence(evil, evil);
    assert_eq!(matrix.rows().len(), MAX_COMPARE_ROWS);
    assert!(
        matrix
            .rows()
            .iter()
            .all(|r| r.baseline_pct == 100 && r.native_pct == 100)
    );

    let bento = BentoGrid::new(
        WidgetId(u64::MAX),
        evil,
        (0..(MAX_BENTO_CARDS + 6))
            .map(|i| {
                BentoCard::new(i as u64, 99, evil, evil, evil, GaugeTone::Accent)
                    .with_foot(evil)
                    .with_href("javascript:alert(1)")
            })
            .collect(),
    );
    assert_eq!(bento.cards().len(), MAX_BENTO_CARDS);
    assert!(
        bento
            .cards()
            .iter()
            .all(|c| c.href.is_none() && c.span == 6)
    );

    let flow = PipelineFlowDiagram::new(
        WidgetId(u64::MAX),
        evil,
        (0..(MAX_PIPELINE_STAGES + 6))
            .map(|i| PipelineStage::new(i as u64, evil, evil, evil, GaugeTone::Info))
            .collect(),
    );
    assert_eq!(flow.stages().len(), MAX_PIPELINE_STAGES);

    let cta = IslandCtaCard::new(
        WidgetId(u64::MAX),
        evil,
        evil,
        evil,
        evil,
        "javascript:alert(1)",
    )
    .with_secondary(evil, "data:text/html,boom")
    .with_badges(
        (0..(MAX_CTA_BADGES + 4))
            .map(|_| CtaBadge::new(evil, GaugeTone::Warn))
            .collect(),
    );
    assert_eq!(cta.primary_href(), None);
    assert_eq!(cta.secondary_href(), None);
    assert_eq!(cta.badges().len(), MAX_CTA_BADGES);

    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Sbc512MiB, false, 0);
    let rects = [
        Rect::new(0, 0, 0, 0),
        Rect::new(0, 0, 1, 1),
        Rect::new(i32::MIN, i32::MIN, u32::MAX, u32::MAX),
        Rect::new(0, 0, u32::MAX, 24),
        Rect::new(0, 0, 260, 120),
    ];
    let mut wlist = SrxDisplayList::new();
    let mut wg = String::new();
    let mut ws = Vec::new();
    let mut wh = HitMap::new();
    let mut aria = AriaMirrorBuilder::new();
    for rect in rects {
        let mut ctx = PaintContext::new(
            &mut wlist,
            &mut wg,
            &mut ws,
            &mut wh,
            Some(&mut aria),
            &render,
        );
        assert!(gauges.paint(&mut ctx, rect).is_ok());
        assert!(matrix.paint(&mut ctx, rect).is_ok());
        assert!(bento.paint(&mut ctx, rect).is_ok());
        assert!(flow.paint(&mut ctx, rect).is_ok());
        assert!(cta.paint(&mut ctx, rect).is_ok());
    }
    let snap = aria.finish();
    for forbidden in [
        "sk-1234567890abcdef",
        "\x1b",
        "\u{202E}",
        "\u{200B}",
        "\u{206A}",
    ] {
        assert!(!wg.contains(forbidden), "glyph buf leaked {forbidden:?}");
        for node in &snap.nodes {
            assert!(
                !node.label.contains(forbidden)
                    && !node.value_text.contains(forbidden)
                    && !node.description.contains(forbidden),
                "ARIA node leaked {forbidden:?}"
            );
        }
    }

    for (name, case) in [
        ("RadialGaugeStrip", 0u8),
        ("ComparisonMatrix", 1),
        ("BentoGrid", 2),
        ("PipelineFlowDiagram", 3),
        ("IslandCtaCard", 4),
    ] {
        let mut blist = SrxDisplayList::new();
        let mut bg = String::new();
        let mut bs = Vec::new();
        let mut bh = HitMap::new();
        let mut baria = AriaMirrorBuilder::new();
        {
            let mut ctx = PaintContext::new(
                &mut blist,
                &mut bg,
                &mut bs,
                &mut bh,
                Some(&mut baria),
                &render,
            );
            let rect = Rect::new(0, 0, 260, 120);
            match case {
                0 => assert!(gauges.paint(&mut ctx, rect).is_ok()),
                1 => assert!(matrix.paint(&mut ctx, rect).is_ok()),
                2 => assert!(bento.paint(&mut ctx, rect).is_ok()),
                3 => assert!(flow.paint(&mut ctx, rect).is_ok()),
                _ => assert!(cta.paint(&mut ctx, rect).is_ok()),
            }
        }
        let mut seen = std::collections::BTreeSet::new();
        for node in baria.finish().nodes {
            assert_ne!(node.id, 0, "{name} emitted zero ARIA id");
            assert!(seen.insert(node.id), "{name} duplicate ARIA id {}", node.id);
        }
    }
}

#[test]
fn m21_web_components_and_batch11_12_href_disabled_aria_fuzz_smoke() {
    use pn_core::{
        A11yRole, A11yStateFlags, AriaMirrorBuilder, KeyModifiers, WidgetEvent, WidgetId, WidgetKey,
    };
    use pn_sbc::SbcThemeId;
    use pn_web::{
        NxAccordionItem, NxBadge, NxBentoCard, NxCompare, NxCompareRow, NxFlow, NxFlowNode,
        NxGauge, NxIslandCta, NxPopover, NxStep, NxStepper, NxTone, render_accordion, render_bento,
        render_compare, render_flow, render_gauges, render_island_cta, render_popover,
        render_stepper, validate_no_inline_style_attr,
    };
    use pn_widgets::{
        BentoCard, BentoGrid, CopyableCodeChip, DualRangeSlider, GaugeTone, HitMap, IslandCtaCard,
        LinkButton, LinkTargetKind, PaintContext, RenderContext, SurfaceProfile, WidgetAction,
        validate_safe_href,
    };

    // 1. All 8 pn-web zero-JS website component renderers resist hostile Unicode, empty IDs, and malformed hrefs.
    let evil = "ok\x1b\u{202E}\u{200B}\u{206A}\u{FFF9}\u{FE0E}\u{E0041}<script>";
    let empty_id = "\"<> ";
    let too_long = format!("https://prangri.dev/{}", "a".repeat(3_000));
    let bad_hrefs = [
        "/\\evil.example",
        "https://",
        "https:///evil",
        "https://ok.dev/a b",
        too_long.as_str(),
    ];

    let steps = [
        NxStep {
            label: evil,
            eyebrow: evil,
            title: evil,
            body: evil,
            code: Some("line1\nline2\x1b\u{202E}"),
            badges: &[NxBadge {
                label: evil,
                tone: NxTone::Ok,
            }],
        },
        NxStep {
            label: "2",
            eyebrow: "02",
            title: "Two",
            body: "Body",
            code: None,
            badges: &[],
        },
        NxStep {
            label: "3",
            eyebrow: "03",
            title: "Three",
            body: "Body",
            code: None,
            badges: &[],
        },
    ];
    let stepper_html = render_stepper(&NxStepper {
        id: empty_id,
        aria_label: evil,
        steps: &steps,
    });
    let compare_html = render_compare(&NxCompare {
        id: empty_id,
        baseline_name: evil,
        native_name: evil,
        rows: &[NxCompareRow {
            metric: evil,
            baseline_label: evil,
            baseline_pct: u8::MAX,
            native_label: evil,
            native_pct: 50,
            delta: evil,
            tone: NxTone::Warn,
        }],
        evidence_summary: Some(evil),
        evidence_body: Some(evil),
    });
    let bento_html = render_bento(
        &bad_hrefs
            .iter()
            .map(|href| NxBentoCard {
                span: 99,
                eyebrow: evil,
                title: evil,
                body: evil,
                foot: Some(evil),
                href: Some(href),
                tone: Some(NxTone::Danger),
            })
            .collect::<Vec<_>>(),
    );
    let gauges_html = render_gauges(&[NxGauge {
        value: evil,
        label: evil,
        status: evil,
        pct: u8::MAX,
        tone: NxTone::Accent,
        aria_label: evil,
    }]);
    let acc_html = render_accordion(
        empty_id,
        &[NxAccordionItem {
            question: evil,
            answer: evil,
            open: true,
        }],
    );
    let pop_html = render_popover(&NxPopover {
        id: empty_id,
        trigger_label: evil,
        title: evil,
        body: evil,
        code: Some("a\nb\u{206A}"),
        link_href: Some(bad_hrefs[0]),
        link_label: Some(evil),
    });
    let cta_html = render_island_cta(&NxIslandCta {
        eyebrow: evil,
        title: evil,
        body: evil,
        primary_href: bad_hrefs[2],
        primary_label: evil,
        secondary_href: Some(bad_hrefs[4]),
        secondary_label: Some(evil),
        badges: &[NxBadge {
            label: evil,
            tone: NxTone::Info,
        }],
    });
    let flow_html = render_flow(&NxFlow {
        id: empty_id,
        aria_label: evil,
        nodes: &[NxFlowNode {
            id: empty_id,
            eyebrow: evil,
            title: evil,
            sub: evil,
            tone: NxTone::Ok,
        }],
    });

    for (name, html) in [
        ("stepper", stepper_html.as_str()),
        ("compare", compare_html.as_str()),
        ("bento", bento_html.as_str()),
        ("gauges", gauges_html.as_str()),
        ("accordion", acc_html.as_str()),
        ("popover", pop_html.as_str()),
        ("island_cta", cta_html.as_str()),
        ("flow", flow_html.as_str()),
    ] {
        let lower = html.to_ascii_lowercase();
        assert!(
            validate_no_inline_style_attr(html),
            "{name} leaked inline style"
        );
        assert!(!lower.contains("<script"), "{name} leaked <script");
        assert!(!lower.contains("javascript:"), "{name} leaked javascript:");
        assert!(!html.contains("id=\"\""), "{name} emitted empty id");
        assert!(!html.contains("name=\"\""), "{name} emitted empty name");
        assert!(
            !html.contains("popovertarget=\"\""),
            "{name} emitted empty popovertarget"
        );
        for forbidden in [
            '\x1b',
            '\u{202E}',
            '\u{200B}',
            '\u{206A}',
            '\u{FFF9}',
            '\u{FE0E}',
            '\u{E0041}',
        ] {
            assert!(
                !html.contains(forbidden),
                "{name} leaked unsafe char {forbidden:?}"
            );
        }
    }
    assert!(bento_html.contains("href=\"#\""));
    assert!(pop_html.contains("href=\"#\""));
    assert!(cta_html.contains("href=\"#\""));

    // 2. validate_safe_href hostile matrix + disabled/focused Batch 11 widgets across hostile rects.
    for bad in [
        "/\\evil.example/x",
        "https://",
        "http://",
        "https:///evil",
        "http://\\evil",
        "https://?q=1",
    ] {
        assert_eq!(validate_safe_href(bad), None, "expected None for {bad:?}");
    }

    let key_ev = |key: WidgetKey| WidgetEvent::Key {
        key,
        modifiers: KeyModifiers::default(),
        now_ms: 10,
    };
    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 1);
    let rects = [
        Rect::new(0, 0, 0, 0),
        Rect::new(i32::MIN, i32::MIN, u32::MAX, u32::MAX),
        Rect::new(0, 0, 260, 80),
    ];

    let link_id = WidgetId(21_101);
    let mut link = LinkButton::new(link_id, "Bad", "/\\evil.example", LinkTargetKind::External);
    let _ = link.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(link_id),
    });

    let chip_id = WidgetId(21_102);
    let mut chip = CopyableCodeChip::new(chip_id, "Tok", "secret").with_disabled(true);
    let _ = chip.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(chip_id),
    });

    let slider_id = WidgetId(21_103);
    let mut slider =
        DualRangeSlider::new(slider_id, "Range", 0, 100, 10, 90, 5).with_disabled(true);
    let _ = slider.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(slider_id),
    });

    for (name, case) in [
        ("LinkButton", 0u8),
        ("CopyableCodeChip", 1u8),
        ("DualRangeSlider", 2u8),
    ] {
        let mut list = SrxDisplayList::new();
        let mut g = String::new();
        let mut s = Vec::new();
        let mut h = HitMap::new();
        let mut aria = AriaMirrorBuilder::new();
        for rect in rects {
            let mut ctx =
                PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
            match case {
                0 => assert!(link.paint(&mut ctx, rect).is_ok()),
                1 => assert!(chip.paint(&mut ctx, rect).is_ok()),
                _ => assert!(slider.paint(&mut ctx, rect).is_ok()),
            }
        }
        let snap = aria.finish();
        assert!(!snap.nodes.is_empty(), "{name} emitted no ARIA nodes");
        for node in snap.nodes {
            assert_ne!(node.id, 0, "{name} emitted zero ARIA id");
            assert!(
                node.flags.contains(A11yStateFlags::DISABLED),
                "{name} missing DISABLED on {}",
                node.id
            );
            assert!(
                !node.flags.contains(A11yStateFlags::FOCUSED),
                "{name} unexpectedly FOCUSED on {}",
                node.id
            );
        }
        let mut blist = SrxDisplayList::new();
        let mut bg = String::new();
        let mut bs = Vec::new();
        let mut bh = HitMap::new();
        let mut baria = AriaMirrorBuilder::new();
        {
            let mut ctx = PaintContext::new(
                &mut blist,
                &mut bg,
                &mut bs,
                &mut bh,
                Some(&mut baria),
                &render,
            );
            match case {
                0 => assert!(link.paint(&mut ctx, rects[2]).is_ok()),
                1 => assert!(chip.paint(&mut ctx, rects[2]).is_ok()),
                _ => assert!(slider.paint(&mut ctx, rects[2]).is_ok()),
            }
        }
        let mut seen = std::collections::BTreeSet::new();
        for node in baria.finish().nodes {
            assert!(seen.insert(node.id), "{name} duplicate ARIA id {}", node.id);
        }
    }

    // 3. IslandCtaCard with blocked primary & valid secondary stays focused on secondary;
    //    BentoGrid rejects backslash href.
    let bento_id = WidgetId(21_104);
    let bento = BentoGrid::new(
        bento_id,
        "Grid",
        vec![BentoCard::new(1, 6, "E", "T", "B", GaugeTone::Ok).with_href("/\\evil.example")],
    );
    assert_eq!(bento.cards()[0].href, None);

    let cta_id = WidgetId(21_105);
    let mut cta = IslandCtaCard::new(cta_id, "CTA", "Title", "Body", "Bad", "/\\evil.example")
        .with_secondary("Docs", "/docs");
    assert_eq!(cta.active_action(), 1);
    let _ = cta.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(cta_id),
    });
    assert_eq!(
        cta.handle_event(&key_ev(WidgetKey::Tab)),
        WidgetAction::None
    );
    assert_eq!(cta.active_action(), 1);
    assert_eq!(
        cta.handle_event(&key_ev(WidgetKey::Enter)),
        WidgetAction::Activated {
            widget_id: cta_id,
            item_index: 1,
        }
    );

    let mut clist = SrxDisplayList::new();
    let mut cg = String::new();
    let mut cs = Vec::new();
    let mut ch = HitMap::new();
    let mut caria = AriaMirrorBuilder::new();
    {
        let mut ctx = PaintContext::new(
            &mut clist,
            &mut cg,
            &mut cs,
            &mut ch,
            Some(&mut caria),
            &render,
        );
        assert!(bento.paint(&mut ctx, rects[2]).is_ok());
        assert!(cta.paint(&mut ctx, rects[2]).is_ok());
    }
    let mut seen = std::collections::BTreeSet::new();
    let snap = caria.finish();
    for node in &snap.nodes {
        assert_ne!(node.id, 0, "Batch 12 emitted zero ARIA id");
        assert!(
            seen.insert(node.id),
            "Batch 12 duplicate ARIA id {}",
            node.id
        );
    }
    let cta_buttons: Vec<_> = snap
        .nodes
        .iter()
        .filter(|n| n.parent_id == Some(cta_id.0) && n.role == A11yRole::Button)
        .collect();
    assert_eq!(cta_buttons.len(), 2);
    assert!(cta_buttons[0].flags.contains(A11yStateFlags::DISABLED));
    assert!(!cta_buttons[0].flags.contains(A11yStateFlags::FOCUSED));
    assert!(cta_buttons[1].flags.contains(A11yStateFlags::FOCUSED));
    assert!(!cta_buttons[1].flags.contains(A11yStateFlags::DISABLED));
}
