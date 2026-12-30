//! Trusted chrome and web component export tests.

use super::*;

#[test]
fn host_exports_pn_assure_trusted_chrome_and_banners_across_six_surfaces() -> Result<(), KitError> {
    use crate::WidgetId;
    use crate::internal::{
        APCA_SAFETY_BANNER_FLOOR_LC, ASSURANCE_CARD_EXT_TAG, AssuranceBannerModel, AssuranceTone,
        OverlayDispatcher, OverlayEntry, OverlayLayer, RenderContext, TrustLayer, TrustedModalKind,
        clip_untrusted_rect_against_trusted, rects_intersect,
    };
    use pn_widgets::{HitMap, PaintContext};

    let trusted = [Rect::new(8, 8, 220, 64)];
    let overlapping = Rect::new(16, 16, 100, 40);
    let safe_slot = Rect::new(8, 80, 280, 48);
    assert_eq!(
        clip_untrusted_rect_against_trusted(overlapping, &trusted),
        None
    );
    assert!(rects_intersect(overlapping, trusted[0]));
    assert_eq!(
        clip_untrusted_rect_against_trusted(safe_slot, &trusted),
        Some(safe_slot)
    );
    assert_ne!(TrustLayer::TrustedChrome, TrustLayer::UntrustedSlot);
    assert_ne!(
        TrustedModalKind::ApprovalCard,
        TrustedModalKind::AirgapReceipt
    );

    assert!(
        AssuranceBannerModel::new(
            AssuranceTone::Blocked,
            "Gate",
            "Summary",
            Some("bad\x1b[31m"),
            true,
            true,
        )
        .is_err()
    );
    let banner = AssuranceBannerModel::new(
        AssuranceTone::ReviewNeeded,
        "Policy Gate",
        "Check tool scope",
        Some("mcp:tool/fs"),
        true,
        true,
    )
    .map_err(|_| KitError::DriverUnavailable)?;
    let legacy = AssuranceBannerModel::new(
        AssuranceTone::ReviewNeeded,
        "Policy Gate",
        "Check tool scope",
        Some("mcp:tool/fs"),
        true,
        false,
    )
    .map_err(|_| KitError::DriverUnavailable)?;
    assert!(!legacy.should_render());
    assert!(legacy.to_alert_banner(WidgetId(17001)).is_none());
    assert!(legacy.to_safety_capsule(17002).is_none());
    assert!(
        legacy
            .format_for_surface(SurfaceKind::Desktop.to_surface_profile())
            .is_none()
    );
    assert_eq!(ASSURANCE_CARD_EXT_TAG, 0x0008);
    assert!(banner.safety_banner_apca_lc(SbcThemeId::PrangriDark) >= APCA_SAFETY_BANNER_FLOOR_LC);

    let mut host = PnKitHost::new()?;
    let specs = [
        (SurfaceKind::Desktop, 320u32, 240u32),
        (SurfaceKind::Web, 320, 240),
        (SurfaceKind::Mobile, 320, 240),
        (SurfaceKind::Tablet, 320, 240),
        (SurfaceKind::Tv10ft, 640, 360),
        (SurfaceKind::Sbc512MiB, 320, 240),
    ];
    for (kind, w, h) in specs {
        assert!(
            banner
                .format_for_surface(kind.to_surface_profile())
                .is_some()
        );
        let Some(alert) = banner.to_alert_banner(WidgetId(17010)) else {
            return Err(KitError::DriverUnavailable);
        };
        let Some(capsule) = banner.to_safety_capsule(17011) else {
            return Err(KitError::DriverUnavailable);
        };
        assert_eq!(capsule.taint_origin_label(), Some("mcp:tool/fs"));

        let mut overlays = OverlayDispatcher::new();
        overlays
            .push(OverlayEntry {
                id: 17011,
                layer: OverlayLayer::SafetyModal,
                title: "Policy Gate".to_owned(),
                bounds: trusted[0],
                traps_focus: true,
            })
            .map_err(|_| KitError::InvalidSurface)?;

        let render =
            RenderContext::new(SbcThemeId::PrangriDark, kind.to_surface_profile(), true, 0);
        let mut list = SrxDisplayList::new();
        let mut glyph_buf = String::new();
        let mut shaped = Vec::new();
        let mut hit_map = HitMap::new();
        let expected_band2_ops = {
            let mut ctx = PaintContext::new(
                &mut list,
                &mut glyph_buf,
                &mut shaped,
                &mut hit_map,
                None,
                &render,
            );
            alert
                .paint(&mut ctx, safe_slot)
                .map_err(|_| KitError::InvalidSurface)?;
            let ops_before_seal = ctx.op_count();
            let token = ctx
                .begin_band2_pass(&overlays)
                .map_err(|_| KitError::InvalidSurface)?;
            let _ = capsule
                .paint_with_context(trusted[0], &token, &mut ctx)
                .map_err(|_| KitError::InvalidSurface)?;
            let band2_ops = ctx.op_count().saturating_sub(ops_before_seal);
            ctx.finalize().map_err(|_| KitError::InvalidSurface)?;
            band2_ops
        };
        assert!(expected_band2_ops > 0);
        assert_eq!(
            list.band_counts()[RenderBand::Overlay as usize],
            expected_band2_ops
        );

        let handle = host.create_surface(kind, w, h)?;
        let out = host.present_surface(handle, &list, &[], &glyph_buf)?;
        assert_eq!(out.next_deadline_us, None);
        assert_eq!(out.ops_executed, list.len());
        if matches!(kind, SurfaceKind::Web) {
            let Some(wire) = host.surface_wire_bytes(handle)? else {
                return Err(KitError::DriverUnavailable);
            };
            assert!(validate_wire_v1(wire).is_ok());
        } else {
            assert!(host.surface_rgba_fnv1a64(handle)?.is_some());
            let Some(pixels) = host.surface_rgba_pixels(handle)? else {
                return Err(KitError::DriverUnavailable);
            };
            assert_eq!(pixels.len(), (w as usize) * (h as usize) * 4);
        }
        host.destroy_surface(handle)?;
    }
    assert_eq!(host.live_widget_count(), 0);
    assert_eq!(host.glyph_atlas().allocated_bytes(), 0);
    Ok(())
}

#[test]
fn kit_exports_canonical_zero_js_web_components_with_xss_and_scheme_guards() {
    use crate::internal::{
        NX_COMPONENTS_CSS, NxAccordionItem, NxBadge, NxBentoCard, NxCompare, NxCompareRow, NxFlow,
        NxFlowNode, NxGauge, NxIslandCta, NxPopover, NxStep, NxStepper, NxTone, render_accordion,
        render_bento, render_compare, render_flow, render_gauges, render_island_cta,
        render_popover, render_stepper,
    };

    assert!(!NX_COMPONENTS_CSS.is_empty());
    assert!(!NX_COMPONENTS_CSS.to_ascii_lowercase().contains("<script"));

    let xss = "<script>alert(1)</script>";
    let bad_href = "javascript:alert(1)";
    let badges = [NxBadge {
        label: "Apache-2.0",
        tone: NxTone::Ok,
    }];
    let steps = [
        NxStep {
            label: "1",
            eyebrow: "Plan",
            title: xss,
            body: "Pure Rust",
            code: Some("cargo test"),
            badges: &badges,
        },
        NxStep {
            label: "2",
            eyebrow: "Build",
            title: "Compile",
            body: "Zero JS",
            code: None,
            badges: &[],
        },
        NxStep {
            label: "3",
            eyebrow: "Ship",
            title: "Verify",
            body: "Sealed",
            code: None,
            badges: &[],
        },
    ];
    let stepper = render_stepper(&NxStepper {
        id: "s-1",
        aria_label: "Workflow",
        steps: &steps,
    });
    let rows = [NxCompareRow {
        metric: xss,
        baseline_label: "180 MiB",
        baseline_pct: 25,
        native_label: "32 MiB",
        native_pct: 95,
        delta: "-82%",
        tone: NxTone::Ok,
    }];
    let compare = render_compare(&NxCompare {
        id: "c-1",
        baseline_name: "Legacy",
        native_name: "Prangri",
        rows: &rows,
        evidence_summary: Some("Evidence"),
        evidence_body: Some(xss),
    });
    let bento = render_bento(&[NxBentoCard {
        span: 6,
        eyebrow: "UI",
        title: xss,
        body: "Body",
        foot: Some("Foot"),
        href: Some(bad_href),
        tone: Some(NxTone::Info),
    }]);
    let gauges = render_gauges(&[NxGauge {
        value: "100%",
        label: xss,
        status: "Measured",
        pct: 100,
        tone: NxTone::Ok,
        aria_label: "Budget",
    }]);
    let accordion = render_accordion(
        "faq",
        &[NxAccordionItem {
            question: xss,
            answer: xss,
            open: true,
        }],
    );
    let popover = render_popover(&NxPopover {
        id: "pop-1",
        trigger_label: "Proof",
        title: xss,
        body: xss,
        code: Some("allow()"),
        link_href: Some(bad_href),
        link_label: Some("Link"),
    });
    let cta = render_island_cta(&NxIslandCta {
        eyebrow: "Launch",
        title: xss,
        body: "Zero JS",
        primary_href: "https://prangri.dev/docs",
        primary_label: "Docs",
        secondary_href: Some(bad_href),
        secondary_label: Some("Blocked"),
        badges: &badges,
    });
    let flow_nodes = [
        NxFlowNode {
            id: "n1",
            eyebrow: "01",
            title: xss,
            sub: "Input",
            tone: NxTone::Info,
        },
        NxFlowNode {
            id: "n2",
            eyebrow: "02",
            title: "Layout",
            sub: "Flex",
            tone: NxTone::Accent,
        },
        NxFlowNode {
            id: "n3",
            eyebrow: "03",
            title: "Paint",
            sub: "Band 2",
            tone: NxTone::Warn,
        },
        NxFlowNode {
            id: "n4",
            eyebrow: "04",
            title: "Present",
            sub: "Six surfaces",
            tone: NxTone::Ok,
        },
    ];
    let flow = render_flow(&NxFlow {
        id: "f-1",
        aria_label: "Pipeline",
        nodes: &flow_nodes,
    });

    for (html, marker) in [
        (stepper, "nx-stepper"),
        (compare, "nx-compare"),
        (bento, "nx-bento"),
        (gauges, "nx-gauges"),
        (accordion, "nx-accordion"),
        (popover, "nx-pop-wrap"),
        (cta, "nx-island-cta"),
        (flow, "nx-flow-svg"),
    ] {
        let lower = html.to_ascii_lowercase();
        assert!(!html.is_empty(), "empty output for {marker}");
        assert!(html.contains(marker), "missing marker {marker}");
        assert!(!lower.contains("<script"), "unescaped <script> in {marker}");
        assert!(
            !lower.contains("javascript:"),
            "unblocked javascript: in {marker}"
        );
    }
}
