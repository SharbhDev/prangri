//! Single-crate Sharbh example exporting themed widgets across all six Prangri surfaces.

use pn_kit::{
    DisplayOp, HitMap, KitError, OverlayDispatcher, OverlayEntry, OverlayLayer, PRANGRI_DARK,
    PRANGRI_LIGHT, PRANGRI_METRICS, PaintContext, PnKitHost, Rect, RenderContext, RiskTier,
    SafetyCapsuleCard, SbcThemeId, SrxDisplayList, SurfaceKind, ThemeTrustTier, WIDGET_CATALOG,
    encode_theme_pack_v1, validate_wire_v1,
};

fn build_frame(
    kind: SurfaceKind,
    width: u32,
    height: u32,
) -> Result<(SrxDisplayList, String), KitError> {
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped_runs = Vec::new();
    let mut hit_map = HitMap::new();
    let render = RenderContext::new(SbcThemeId::PrangriDark, kind.to_surface_profile(), true, 0);
    let mut overlays = OverlayDispatcher::new();
    overlays
        .push(OverlayEntry {
            id: 1,
            layer: OverlayLayer::SafetyModal,
            title: "Safety Gate".to_owned(),
            bounds: Rect::new(16, 16, width.saturating_sub(32), 72),
            traps_focus: true,
        })
        .map_err(|_| KitError::InvalidSurface)?;

    let card = SafetyCapsuleCard::new(
        1,
        "Safety Capsule",
        "Confirm write to local workspace",
        RiskTier::High,
        true,
    );
    let mut ctx = PaintContext::new(
        &mut list,
        &mut glyph_buf,
        &mut shaped_runs,
        &mut hit_map,
        None,
        &render,
    );
    ctx.push_chrome_op(DisplayOp::FillRect {
        rect: Rect::new(0, 0, width, height),
        color_argb: PRANGRI_DARK.bg_canvas,
        radius_px: 0,
        border_width_px: 0,
        border_argb: 0,
    })
    .map_err(|_| KitError::InvalidSurface)?;
    ctx.push_chrome_op(DisplayOp::FillRect {
        rect: Rect::new(
            12,
            100,
            width.saturating_sub(24),
            height.saturating_sub(112),
        ),
        color_argb: PRANGRI_DARK.bg_elevated,
        radius_px: 8,
        border_width_px: 1,
        border_argb: PRANGRI_DARK.border_subtle,
    })
    .map_err(|_| KitError::InvalidSurface)?;
    let token = ctx
        .begin_band2_pass(&overlays)
        .map_err(|_| KitError::InvalidSurface)?;
    let _ = card
        .paint_with_context(
            Rect::new(16, 16, width.saturating_sub(32), 72),
            &token,
            &mut ctx,
        )
        .map_err(|_| KitError::InvalidSurface)?;
    ctx.finalize().map_err(|_| KitError::InvalidSurface)?;
    Ok((list, glyph_buf))
}

fn run() -> Result<(), KitError> {
    let mut host = PnKitHost::new()?;
    let mut pack = Vec::new();
    let _header = encode_theme_pack_v1(&PRANGRI_LIGHT, &PRANGRI_METRICS, &mut pack)
        .map_err(KitError::ThemePackInvalid)?;
    let external_light = host.register_theme_pack(&pack)?;
    assert_eq!(host.theme(external_light)?.trust, ThemeTrustTier::Untrusted);
    assert_eq!(host.catalog_entries().len(), WIDGET_CATALOG.len());

    let surfaces = [
        (SurfaceKind::Desktop, 640u32, 360u32),
        (SurfaceKind::Web, 640, 360),
        (SurfaceKind::Mobile, 360, 640),
        (SurfaceKind::Tablet, 768, 512),
        (SurfaceKind::Tv10ft, 1280, 720),
        (SurfaceKind::Sbc512MiB, 320, 240),
    ];

    for (kind, w, h) in surfaces {
        let handle = host.create_surface(kind, w, h)?;
        host.apply_theme(handle, external_light)?;
        let _ = host.mount_catalog_widget(handle, "composites.safety_capsule_card")?;
        let (list, glyph_buf) = build_frame(kind, w, h)?;
        let out = host.present_surface(handle, &list, &[], &glyph_buf)?;
        assert_eq!(out.next_deadline_us, None);
        let caps = host.surface_capabilities(handle)?;
        if matches!(kind, SurfaceKind::Tv10ft) {
            assert_eq!(caps.safe_insets_px, [36, 64, 36, 64]);
        }
        if matches!(kind, SurfaceKind::Web) {
            let Some(wire) = host.surface_wire_bytes(handle)? else {
                return Err(KitError::DriverUnavailable);
            };
            assert!(validate_wire_v1(wire).is_ok());
            println!(
                "surface={kind:?} mode={:?} ops={} wire_bytes={} insets={:?} idle_hz=0",
                kind.degradation_mode(),
                out.ops_executed,
                wire.len(),
                caps.safe_insets_px
            );
        } else {
            let digest = host.surface_rgba_fnv1a64(handle)?.unwrap_or(0);
            println!(
                "surface={kind:?} mode={:?} ops={} fnv1a64=0x{digest:016x} insets={:?} idle_hz=0",
                kind.degradation_mode(),
                out.ops_executed,
                caps.safe_insets_px
            );
        }
    }
    assert_eq!(host.glyph_atlas().allocated_bytes(), 0);
    println!(
        "OK: exported {} catalog widgets across 6 surfaces (atlas={} B).",
        WIDGET_CATALOG.len(),
        host.glyph_atlas().allocated_bytes()
    );
    Ok(())
}

fn main() {
    if let Err(err) = run() {
        eprintln!("ERROR: {err}");
        std::process::exit(1);
    }
}
