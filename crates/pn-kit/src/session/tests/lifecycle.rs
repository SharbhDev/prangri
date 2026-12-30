//! Surface, theme, widget, timer, and glyph provider lifecycle tests.

use super::*;

#[test]
fn host_mounts_all_six_surfaces_with_presets_and_dormant_idle() -> Result<(), KitError> {
    let mut host = PnKitHost::new()?;
    let list = sample_list()?;
    let specs = [
        (SurfaceKind::Desktop, 640, 360),
        (SurfaceKind::Web, 640, 360),
        (SurfaceKind::Mobile, 360, 640),
        (SurfaceKind::Tablet, 768, 512),
        (SurfaceKind::Tv10ft, 1280, 720),
        (SurfaceKind::Sbc512MiB, 320, 240),
    ];

    for (kind, w, h) in specs {
        let handle = host.create_surface(kind, w, h)?;
        let caps = host.surface_capabilities(handle)?;
        assert_eq!(caps.kind, kind);
        if matches!(kind, SurfaceKind::Tv10ft) {
            assert_eq!(caps.safe_insets_px, [36, 64, 36, 64]);
        }
        let out = host.present_surface(handle, &list, &[], "ok")?;
        assert_eq!(out.next_deadline_us, None);
        assert!(!out.fallback_engaged);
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
    }
    assert_eq!(host.glyph_atlas().allocated_bytes(), 0);
    Ok(())
}

#[test]
fn host_theme_pack_hot_swap_admits_untrusted_and_rejects_stale_handles() -> Result<(), KitError> {
    let mut host = PnKitHost::new()?;
    let mut pack = Vec::new();
    let _header = encode_theme_pack_v1(&PRANGRI_LIGHT, &PRANGRI_METRICS, &mut pack)
        .map_err(KitError::ThemePackInvalid)?;
    let theme_handle = host.register_theme_pack(&pack)?;
    assert_eq!(host.theme(theme_handle)?.trust, ThemeTrustTier::Untrusted);

    let surface = host.create_surface(SurfaceKind::Desktop, 320, 240)?;
    host.apply_theme(surface, theme_handle)?;
    host.destroy_surface(surface)?;

    let list = sample_list()?;
    assert_eq!(
        host.apply_theme(surface, theme_handle),
        Err(KitError::StaleHandle)
    );
    assert_eq!(
        host.present_surface(surface, &list, &[], ""),
        Err(KitError::StaleHandle)
    );
    Ok(())
}

#[test]
fn host_mounts_every_catalog_entry_and_rejects_unknown_id() -> Result<(), KitError> {
    let mut host = PnKitHost::new()?;
    let surface = host.create_surface(SurfaceKind::Desktop, 640, 360)?;
    let mut count = 0usize;
    for spec in host.catalog_entries() {
        let _ = host.mount_catalog_widget(surface, spec.id)?;
        count += 1;
    }
    assert_eq!(count, WIDGET_CATALOG.len());
    assert_eq!(
        host.mount_catalog_widget(surface, "unknown.widget"),
        Err(KitError::InvalidSurface)
    );
    Ok(())
}

#[test]
fn software_theme_hot_swap_updates_compositor_canvas_pixels() -> Result<(), KitError> {
    let mut host = PnKitHost::new()?;
    let surface = host.create_surface(SurfaceKind::Desktop, 32, 32)?;
    let empty = SrxDisplayList::new();
    let _ = host.present_surface(surface, &empty, &[], "")?;
    let dark_digest = host.surface_rgba_fnv1a64(surface)?;

    let light_handle = host.light_theme();
    host.apply_theme(surface, light_handle)?;
    let _ = host.present_surface(surface, &empty, &[], "")?;
    let light_digest = host.surface_rgba_fnv1a64(surface)?;

    assert_ne!(dark_digest, light_digest);
    let mut ref_surface =
        pn_render::RgbaSurface::new(32, 32).map_err(|_| KitError::InvalidSurface)?;
    ref_surface.clear(PRANGRI_LIGHT.bg_canvas);
    assert_eq!(light_digest, Some(ref_surface.fnv1a64()));
    Ok(())
}

#[test]
fn destroy_surface_sweeps_mounted_widgets_and_keeps_other_surfaces() -> Result<(), KitError> {
    let mut host = PnKitHost::new()?;
    let s1 = host.create_surface(SurfaceKind::Desktop, 320, 240)?;
    let s2 = host.create_surface(SurfaceKind::Web, 320, 240)?;
    let w1 = host.mount_catalog_widget(s1, "composites.alert_banner")?;
    let w2 = host.mount_catalog_widget(s1, "composites.kpi_stat_card")?;
    let w_other = host.mount_catalog_widget(s2, "composites.alert_banner")?;
    assert_eq!(host.live_widget_count(), 3);
    assert_eq!(host.widget(w1)?.surface, s1);

    host.destroy_surface(s1)?;
    assert_eq!(host.live_widget_count(), 1);
    assert_eq!(host.widget(w1), Err(KitError::StaleHandle));
    assert_eq!(host.widget(w2), Err(KitError::StaleHandle));
    assert_eq!(host.widget(w_other)?.surface, s2);
    let _ = host.unmount_widget(w_other)?;
    assert_eq!(host.live_widget_count(), 0);
    assert_eq!(host.widget(w_other), Err(KitError::StaleHandle));
    Ok(())
}

#[test]
fn host_timer_deadline_and_poll_due_timers_return_to_dormant_idle() -> Result<(), KitError> {
    let mut host = PnKitHost::new()?;
    assert_eq!(host.next_timer_deadline_us(), None);
    assert_eq!(host.live_timer_count(), 0);

    let t_late = host.schedule_timer(50_000)?;
    let t_early = host.schedule_timer(10_000)?;
    let t_mid = host.schedule_timer(25_000)?;
    assert_eq!(host.next_timer_deadline_us(), Some(10_000));
    assert_eq!(host.live_timer_count(), 3);

    let due = host.poll_due_timers(25_000);
    assert_eq!(due, vec![t_early, t_mid]);
    assert_eq!(host.cancel_timer(t_early), Err(KitError::StaleHandle));
    assert_eq!(host.next_timer_deadline_us(), Some(50_000));
    assert_eq!(host.live_timer_count(), 1);

    let due_final = host.poll_due_timers(50_000);
    assert_eq!(due_final, vec![t_late]);
    assert_eq!(host.next_timer_deadline_us(), None);
    assert_eq!(host.live_timer_count(), 0);
    Ok(())
}

#[test]
fn host_unregister_theme_protects_builtins_and_reclaims_external_slots() -> Result<(), KitError> {
    let mut host = PnKitHost::new()?;
    assert_eq!(host.live_theme_count(), 2);
    assert_eq!(
        host.unregister_theme(host.dark_theme()),
        Err(KitError::ProtectedBuiltin)
    );
    assert_eq!(
        host.unregister_theme(host.light_theme()),
        Err(KitError::ProtectedBuiltin)
    );

    let mut pack = Vec::new();
    let _header = encode_theme_pack_v1(&PRANGRI_LIGHT, &PRANGRI_METRICS, &mut pack)
        .map_err(KitError::ThemePackInvalid)?;
    let ext = host.register_theme_pack(&pack)?;
    assert_eq!(host.live_theme_count(), 3);

    let removed = host.unregister_theme(ext)?;
    assert_eq!(removed.trust, ThemeTrustTier::Untrusted);
    assert_eq!(host.live_theme_count(), 2);
    assert_eq!(host.theme(ext), Err(KitError::StaleHandle));
    Ok(())
}

#[test]
fn host_set_surface_glyph_provider_installs_on_software_and_rejects_web_wire()
-> Result<(), KitError> {
    use pn_render::{CachedGlyphProvider, Rom8x16Provider};

    let mut host = PnKitHost::new()?;
    let desktop = host.create_surface(SurfaceKind::Desktop, 64, 32)?;
    let web = host.create_surface(SurfaceKind::Web, 64, 32)?;
    assert_eq!(host.live_surface_count(), 2);

    host.set_surface_glyph_provider(
        desktop,
        Box::new(CachedGlyphProvider::with_default_budget(Box::new(
            Rom8x16Provider,
        ))),
    )?;
    let mut list = SrxDisplayList::new();
    list.push(
        RenderBand::Chrome,
        DisplayOp::GlyphSlab {
            rect: Rect::new(0, 0, 32, 16),
            cols: 4,
            rows: 1,
            cell_w: 8,
            cell_h: 16,
            fg_argb: PRANGRI_DARK.fg_primary,
            bg_argb: PRANGRI_DARK.bg_canvas,
            glyph_offset: 0,
            glyph_len: 4,
        },
    )
    .map_err(|_| KitError::InvalidSurface)?;
    let out = host.present_surface(desktop, &list, &[], "TEST")?;
    assert_eq!(out.next_deadline_us, None);

    assert_eq!(
        host.set_surface_glyph_provider(web, Box::new(Rom8x16Provider)),
        Err(KitError::DriverUnavailable)
    );
    Ok(())
}

#[test]
fn host_widgets_on_surface_and_rgba_readback_reject_stale_handles() -> Result<(), KitError> {
    let mut host = PnKitHost::new()?;
    assert!(host.catalog_spec("composites.command_bar").is_some());
    assert!(host.catalog_spec("composites.missing").is_none());

    let desktop = host.create_surface(SurfaceKind::Desktop, 64, 32)?;
    let web = host.create_surface(SurfaceKind::Web, 64, 32)?;
    let w1 = host.mount_catalog_widget(desktop, "controls.meter_gauge")?;
    let w2 = host.mount_catalog_widget(desktop, "composites.command_bar")?;
    let w3 = host.mount_catalog_widget(web, "controls.tag_input")?;

    assert_eq!(
        host.widgets_on_surface(desktop)?,
        vec![(w1, "controls.meter_gauge"), (w2, "composites.command_bar")]
    );
    assert_eq!(
        host.widgets_on_surface(web)?,
        vec![(w3, "controls.tag_input")]
    );

    let list = sample_list()?;
    let _ = host.present_surface(desktop, &list, &[], "ok")?;
    let _ = host.present_surface(web, &list, &[], "ok")?;

    let Some(rgba) = host.surface_rgba(desktop)? else {
        return Err(KitError::DriverUnavailable);
    };
    assert_eq!((rgba.width(), rgba.height()), (64, 32));
    let Some(pixels) = host.surface_rgba_pixels(desktop)? else {
        return Err(KitError::DriverUnavailable);
    };
    assert_eq!(pixels.len(), 64 * 32 * 4);
    assert!(host.surface_rgba(web)?.is_none());
    assert!(host.surface_rgba_pixels(web)?.is_none());

    host.destroy_surface(desktop)?;
    assert_eq!(host.widgets_on_surface(desktop), Err(KitError::StaleHandle));
    assert!(matches!(
        host.surface_rgba(desktop),
        Err(KitError::StaleHandle)
    ));
    assert_eq!(
        host.surface_rgba_pixels(desktop),
        Err(KitError::StaleHandle)
    );
    Ok(())
}
