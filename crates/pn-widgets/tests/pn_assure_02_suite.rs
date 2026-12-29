//! Verification suite for `PN-ASSURE-02` six-surface taint provenance banners (`0x0008`).

use pn_core::{
    A11yRole, AriaMirrorBuilder, KeyModifiers, Rect, RenderBackend, RenderBand, SrxDisplayList,
    WidgetEvent, WidgetId, WidgetKey,
};
use pn_render::DisplayListCellBackend;
use pn_sbc::{ALL_THEMES, SbcThemeId, build_theme_palette};
use pn_widgets::{
    ASSURANCE_CARD_SCHEMA_VER, ASSURANCE_V1_CAP_BIT, ActionItem, AssuranceBannerTone,
    AssuranceCardError, AssuranceCardExtV1, AssuranceTrustRank, EXT_TAG_ASSURANCE_CARD, HitMap,
    MAX_TAINT_ORIGIN_LABEL_BYTES, MIN_ASSURANCE_BANNER_APCA_LC_Q16, MIN_ASSURANCE_BODY_APCA_LC_Q16,
    PaintContext, RenderContext, SurfaceProfile, WidgetAction, format_assurance_banner,
};

fn esc_event() -> WidgetEvent {
    WidgetEvent::Key {
        key: WidgetKey::Escape,
        modifiers: KeyModifiers::default(),
        now_ms: 100,
    }
}

#[test]
fn assurance_card_ext_v1_constants_and_validation_fail_closed() {
    assert_eq!(EXT_TAG_ASSURANCE_CARD, 0x0008);
    assert_eq!(ASSURANCE_V1_CAP_BIT, 1u64 << 34);
    assert_eq!(ASSURANCE_CARD_SCHEMA_VER, 1);

    let ok = AssuranceCardExtV1::new(AssuranceTrustRank::Untrusted, "external-pr-diff");
    assert!(ok.is_ok());

    let bad_ver = AssuranceCardExtV1 {
        schema_ver: 2,
        source_trust_rank: AssuranceTrustRank::External,
        taint_origin_label: "valid".to_owned(),
    };
    assert_eq!(
        bad_ver.validate(),
        Err(AssuranceCardError::InvalidSchemaVersion(2))
    );

    for empty in ["", "   "] {
        assert_eq!(
            AssuranceCardExtV1::new(AssuranceTrustRank::External, empty),
            Err(AssuranceCardError::EmptyLabel)
        );
    }

    let oversized = "a".repeat(MAX_TAINT_ORIGIN_LABEL_BYTES + 1);
    assert_eq!(
        AssuranceCardExtV1::new(AssuranceTrustRank::External, oversized),
        Err(AssuranceCardError::LabelTooLong {
            len: MAX_TAINT_ORIGIN_LABEL_BYTES + 1,
            max: MAX_TAINT_ORIGIN_LABEL_BYTES,
        })
    );

    for unsafe_lbl in [
        " leading",
        "trailing ",
        "bad\nline",
        "bad\rline",
        "bad\ttab",
        "del\x7fchar",
        "bidi\u{202E}spoof",
        "tag\u{E0041}spoof",
        "vs1\u{FE00}spoof",
        "vs16\u{FE0F}spoof",
    ] {
        assert_eq!(
            AssuranceCardExtV1::new(AssuranceTrustRank::Untrusted, unsafe_lbl),
            Err(AssuranceCardError::UnsafeLabel),
            "expected UnsafeLabel for {unsafe_lbl:?}"
        );
    }
}

#[test]
fn format_assurance_banner_enforces_cap_negotiation_anti_strip_and_redaction()
-> Result<(), AssuranceCardError> {
    let ext = AssuranceCardExtV1::new(AssuranceTrustRank::Untrusted, "external-pr-diff")?;

    // N-1 / N-4 peer omits banner when ASSURANCE_V1 is absent.
    assert_eq!(
        format_assurance_banner(AssuranceBannerTone::Passed, "ok", false, false, None)?,
        None
    );
    // Reject unexpected 0x0008 without ASSURANCE_V1 capability.
    assert_eq!(
        format_assurance_banner(AssuranceBannerTone::Blocked, "bad", false, true, Some(&ext)),
        Err(AssuranceCardError::UnexpectedExtensionWithoutCap)
    );
    // Anti-strip: tainted card under ASSURANCE_V1 must carry 0x0008 metadata.
    assert_eq!(
        format_assurance_banner(AssuranceBannerTone::Blocked, "bad", true, true, None),
        Err(AssuranceCardError::MissingExtensionOnTaintedCard)
    );

    for (tone, expected_tag) in [
        (AssuranceBannerTone::Passed, "[PASS]"),
        (AssuranceBannerTone::ReviewNeeded, "[REVIEW]"),
        (AssuranceBannerTone::Blocked, "[BLOCKED]"),
    ] {
        let vm = format_assurance_banner(
            tone,
            "check token=sk-1234567890abcdef \u{202E}ok\x1b",
            true,
            true,
            Some(&ext),
        )?
        .ok_or(AssuranceCardError::MissingExtensionOnTaintedCard)?;
        assert!(vm.headline.starts_with(expected_tag));
        assert_eq!(
            vm.taint_label.as_deref(),
            Some("[UNTRUSTED] external-pr-diff")
        );
        assert!(!vm.detail.contains("sk-1234567890abcdef"));
        assert!(!vm.detail.contains('\u{202E}'));
        assert!(!vm.detail.contains('\x1b'));
        assert!(
            vm.formatted_body()
                .contains("Source: [UNTRUSTED] external-pr-diff")
        );
    }
    Ok(())
}

#[test]
fn assurance_banners_meet_apca_75_lc_floor_across_all_48_theme_states()
-> Result<(), AssuranceCardError> {
    let ext = AssuranceCardExtV1::new(AssuranceTrustRank::External, "webhook-payload")?;
    for &theme in ALL_THEMES.iter() {
        for cvd_safe in [false, true] {
            for tone in [
                AssuranceBannerTone::Passed,
                AssuranceBannerTone::ReviewNeeded,
                AssuranceBannerTone::Blocked,
            ] {
                let vm = format_assurance_banner(tone, "provenance check", true, true, Some(&ext))?
                    .ok_or(AssuranceCardError::MissingExtensionOnTaintedCard)?;
                let colors = vm.resolve_colors(theme, cvd_safe);
                assert!(
                    colors.apca_lc_q16 >= MIN_ASSURANCE_BANNER_APCA_LC_Q16,
                    "theme={theme:?} cvd={cvd_safe} tone={tone:?} got {} q16 < {}",
                    colors.apca_lc_q16,
                    MIN_ASSURANCE_BANNER_APCA_LC_Q16
                );
                assert!(colors.apca_lc_q16 >= MIN_ASSURANCE_BODY_APCA_LC_Q16);
            }
        }
    }
    Ok(())
}

#[test]
fn assurance_banner_and_dialog_render_across_all_six_surfaces_and_seal()
-> Result<(), Box<dyn std::error::Error>> {
    let ext = AssuranceCardExtV1::new(AssuranceTrustRank::Untrusted, "external-pr-diff")?;
    let blocked_vm = format_assurance_banner(
        AssuranceBannerTone::Blocked,
        "Untrusted input blocked",
        true,
        true,
        Some(&ext),
    )?
    .ok_or("expected blocked banner")?;
    let passed_vm = format_assurance_banner(
        AssuranceBannerTone::Passed,
        "Verification passed",
        true,
        false,
        None,
    )?
    .ok_or("expected passed banner")?;

    let mut blocked_banner = blocked_vm.to_alert_banner(WidgetId(8101), Some("Inspect"));
    let _ = blocked_banner.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(WidgetId(8101)),
    });
    assert_eq!(
        blocked_banner.handle_event(&esc_event()),
        WidgetAction::None
    );
    assert!(!blocked_banner.is_dismissed());

    let mut passed_banner = passed_vm.to_alert_banner(WidgetId(8102), None);
    let _ = passed_banner.handle_event(&WidgetEvent::FocusChanged {
        focused: Some(WidgetId(8102)),
    });
    assert_eq!(
        passed_banner.handle_event(&esc_event()),
        WidgetAction::Redraw
    );
    assert!(passed_banner.is_dismissed());

    let dialog =
        blocked_vm.to_dialog_sheet(WidgetId(8103), vec![ActionItem::new(1, "Review")], true);

    let bounds = Rect::new(0, 0, 320, 120);
    for profile in [
        SurfaceProfile::Desktop,
        SurfaceProfile::WebCanvas,
        SurfaceProfile::WebAria,
        SurfaceProfile::MobileTablet,
        SurfaceProfile::Tv10Foot,
        SurfaceProfile::Sbc512MiB,
    ] {
        let render = RenderContext::new(SbcThemeId::PrangriDark, profile, true, 1);
        let mut list = SrxDisplayList::new();
        let mut g = String::new();
        let mut s = Vec::new();
        let mut h = HitMap::new();
        let mut aria = AriaMirrorBuilder::new();
        {
            let mut ctx =
                PaintContext::new(&mut list, &mut g, &mut s, &mut h, Some(&mut aria), &render);
            blocked_banner.paint(&mut ctx, Rect::new(0, 0, 320, 28))?;
            dialog.paint(&mut ctx, bounds)?;
        }
        assert_eq!(list.band_counts()[RenderBand::Overlay as usize], 0);
        assert!(g.contains("[BLOCKED]"));
        assert!(g.contains("[UNTRUSTED] external-pr-diff"));
        let snap = aria.finish();
        assert!(snap.nodes.iter().any(|n| n.role == A11yRole::Status));
        assert!(snap.nodes.iter().any(|n| n.role == A11yRole::Region));

        if matches!(profile, SurfaceProfile::Sbc512MiB) {
            let mut cell =
                DisplayListCellBackend::new(40, 12, build_theme_palette(SbcThemeId::PrangriDark))?;
            cell.set_glyph_buffer(g);
            cell.submit_frame(&list, &[bounds])?;
        }
    }

    // Sealed safety suppresses DialogSheet fail-closed.
    let desk = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, false, 1);
    let mut sealed = SrxDisplayList::new();
    sealed.begin_sealed_safety();
    let mut sg = String::new();
    let mut ss = Vec::new();
    let mut sh = HitMap::new();
    let mut sa = AriaMirrorBuilder::new();
    {
        let mut ctx =
            PaintContext::new(&mut sealed, &mut sg, &mut ss, &mut sh, Some(&mut sa), &desk);
        dialog.paint(&mut ctx, bounds)?;
    }
    assert!(sealed.is_empty());
    assert!(sa.finish().nodes.is_empty());
    Ok(())
}
