use super::*;

#[test]
fn safety_capsule_paints_summary_hint_and_gates_shadows() {
    let mut card = SafetyCapsuleCard::new(
        42,
        "Quarantine",
        "Bundle hazards stripped",
        RiskTier::High,
        true,
    );
    let _ = card.handle_escape_blocked();

    for theme in [
        SbcThemeId::SharbhDark,
        SbcThemeId::PrangriDark,
        SbcThemeId::ShunyaDark,
        SbcThemeId::HcDark,
        SbcThemeId::HcLight,
    ] {
        let mut list = SrxDisplayList::new();
        list.begin_sealed_safety();
        let text = card
            .paint_with_offset(Rect::new(0, 0, 480, 120), theme, 4, &mut list)
            .unwrap_or_else(|e| panic!("paint failed: {e}"));
        assert!(text.contains("[HIGH] Quarantine"));
        assert!(text.contains("Bundle hazards stripped"));
        assert!(text.contains(APPROVAL_ESC_MICRO_HINT));
        assert!(
            !list
                .ops()
                .iter()
                .any(|t| matches!(t.op, DisplayOp::ShadowRect { .. }))
        );
        let slabs = list
            .ops()
            .iter()
            .filter(|t| matches!(t.op, DisplayOp::GlyphSlab { .. }))
            .count();
        assert_eq!(slabs, 3);
    }
}

#[test]
fn safety_capsule_strips_control_and_bidi_chars_and_overscan_uses_u64() {
    let card = SafetyCapsuleCard::new(
        1,
        "Allow\x1b[31m\u{202E}Exec",
        "Run\u{200B}cmd\u{E0041}",
        RiskTier::High,
        false,
    );
    assert_eq!(card.a11y_label(), "Allow[31mExec");
    assert_eq!(card.summary(), "Runcmd");

    let huge = Rect::new(0, 0, 1_000_000_000, 1_000_000_000);
    let inset = TileWallboardWidget::safe_inset_rect(huge);
    assert_eq!(inset.x, 50_000_000);
    assert_eq!(inset.y, 50_000_000);
    assert_eq!(inset.width, 900_000_000);
    assert_eq!(inset.height, 900_000_000);

    let Ok(grid) = NormalizedTileGrid::new(1, 1, vec![]) else {
        panic!("empty 1x1 grid must succeed");
    };
    let wallboard = TileWallboardWidget::new(2, "Wall\x1b[31m\u{202E}Board\u{E0041}\u{3164}", grid);
    assert_eq!(wallboard.a11y_label(), "Wall[31mBoard");

    let Ok(two_col) = NormalizedTileGrid::new(
        2,
        2,
        vec![
            TileSlot {
                id: 1,
                col: 0,
                row: 0,
                col_span: 1,
                row_span: 1,
                stale: false,
            },
            TileSlot {
                id: 2,
                col: 1,
                row: 1,
                col_span: 1,
                row_span: 1,
                stale: false,
            },
        ],
    ) else {
        panic!("2x2 grid must succeed");
    };
    let huge_board = TileWallboardWidget::new(3, "Wallboard", two_col);
    let rects = huge_board.tile_rects(Rect::new(0, 0, u32::MAX, u32::MAX));
    assert_eq!(rects.len(), 2);
    assert!(rects[1].1.x >= rects[0].1.x);
    assert!(rects[1].1.y >= rects[0].1.y);
}

#[test]
fn pn_assure_03_safety_capsule_validates_taint_origin_label_and_strips_vs() {
    let card = SafetyCapsuleCard::new(
        7,
        "Approve\u{FE00}Write\u{E0100}",
        "Target\u{FE0F}file\u{FFF9}x",
        RiskTier::High,
        true,
    );
    assert_eq!(card.a11y_label(), "ApproveWrite");
    assert_eq!(card.summary(), "Targetfilex");
    assert_eq!(card.taint_origin_label(), None);

    let labeled = card.clone().with_taint_origin_label("mcp:github/pr-42");
    assert!(labeled.is_ok());
    assert_eq!(
        labeled
            .ok()
            .and_then(|c| c.taint_origin_label().map(str::to_owned)),
        Some("mcp:github/pr-42".to_owned())
    );

    assert!(card.clone().with_taint_origin_label("").is_err());
    assert!(
        card.clone()
            .with_taint_origin_label("bad\u{202E}src")
            .is_err()
    );
    assert!(card.with_taint_origin_label(&"x".repeat(129)).is_err());
}

#[test]
fn pn_assure_02_assurance_banner_tones_apca_and_six_surface_degradation() {
    let omitted = AssuranceBannerModel::new(
        AssuranceTone::Passed,
        "Verified",
        "All checks passed",
        None,
        true,
        false,
    )
    .ok();
    assert!(omitted.is_some());
    if let Some(m) = omitted {
        assert!(!m.should_render());
        assert!(m.to_safety_capsule(1).is_none());
        assert!(m.to_alert_banner(WidgetId(1)).is_none());
        assert!(m.format_for_surface(SurfaceProfile::Desktop).is_none());
    }

    let surfaces = [
        SurfaceProfile::Desktop,
        SurfaceProfile::WebCanvas,
        SurfaceProfile::WebAria,
        SurfaceProfile::MobileTablet,
        SurfaceProfile::Tv10Foot,
        SurfaceProfile::Sbc512MiB,
    ];
    for tone in [
        AssuranceTone::Passed,
        AssuranceTone::ReviewNeeded,
        AssuranceTone::Blocked,
    ] {
        let Ok(model) = AssuranceBannerModel::new(
            tone,
            "Gate",
            "Checked policy",
            Some("mcp:github/pr-7"),
            true,
            true,
        ) else {
            panic!("valid model must succeed");
        };
        assert!(model.to_safety_capsule(9).is_some());
        assert!(model.to_alert_banner(WidgetId(9)).is_some());
        for surface in surfaces {
            let text = model.format_for_surface(surface).unwrap_or_default();
            assert!(text.contains(tone.tag()), "missing tag on {surface:?}");
        }
        for theme in [SbcThemeId::SharbhDark, SbcThemeId::SharbhLight] {
            let lc = model.safety_banner_apca_lc(theme);
            assert!(
                lc >= APCA_BODY_FLOOR_LC,
                "tone {tone:?} theme {theme:?} APCA {lc:.1} < {APCA_BODY_FLOOR_LC}"
            );
            if tone == AssuranceTone::Blocked {
                assert!(
                    lc >= APCA_SAFETY_BANNER_FLOOR_LC,
                    "blocked banner theme {theme:?} APCA {lc:.1} < {APCA_SAFETY_BANNER_FLOOR_LC}"
                );
            }
        }
    }
}
