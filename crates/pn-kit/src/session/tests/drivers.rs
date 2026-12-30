//! Custom and built-in backend driver tests.

use super::*;

#[derive(Debug)]
struct MockCustomDriver {
    caps: SurfaceCapabilities,
    last_ops: usize,
    last_polarity: Option<ThemePolarity>,
}

impl PnBackendDriver for MockCustomDriver {
    fn capabilities(&self) -> SurfaceCapabilities {
        self.caps
    }

    fn present(
        &mut self,
        list: &SrxDisplayList,
        _damage: &[Rect],
        _glyph_text: &str,
    ) -> Result<DriverFrameOutput, KitError> {
        self.last_ops = list.len();
        Ok(DriverFrameOutput {
            ops_executed: list.len(),
            next_deadline_us: None,
            fallback_engaged: false,
        })
    }

    fn set_theme(&mut self, ds: &DesignSystem) -> Result<(), KitError> {
        self.last_polarity = Some(ds.tokens.polarity);
        Ok(())
    }
}

#[test]
fn host_registers_custom_driver_and_derives_polarity_render_context() -> Result<(), KitError> {
    let mut host = PnKitHost::new()?;
    let zero = MockCustomDriver {
        caps: SurfaceCapabilities {
            kind: SurfaceKind::Mobile,
            max_width_px: 0,
            max_height_px: 844,
            scale_q8: 512,
            refresh_hz_q8: 60 * 256,
            supports_sdf_aa: true,
            supports_native_fonts: true,
            supports_shadows: true,
            safe_insets_px: [0; 4],
        },
        last_ops: 0,
        last_polarity: None,
    };
    assert_eq!(
        host.register_driver(Box::new(zero)),
        Err(KitError::InvalidSurface)
    );

    let custom = MockCustomDriver {
        caps: SurfaceCapabilities {
            kind: SurfaceKind::Mobile,
            max_width_px: 390,
            max_height_px: 844,
            scale_q8: 512,
            refresh_hz_q8: 60 * 256,
            supports_sdf_aa: true,
            supports_native_fonts: true,
            supports_shadows: true,
            safe_insets_px: [47, 0, 34, 0],
        },
        last_ops: 0,
        last_polarity: None,
    };
    let handle = host.register_driver(Box::new(custom))?;
    let dark_ctx = host.render_context(handle, true, 12)?;
    assert_eq!(dark_ctx.theme, SbcThemeId::PrangriDark);
    assert_eq!(
        dark_ctx.metrics.profile,
        SurfaceKind::Mobile.to_surface_profile()
    );

    let light = host.light_theme();
    host.apply_theme(handle, light)?;
    let light_ctx = host.render_context(handle, true, 24)?;
    assert_eq!(light_ctx.theme, SbcThemeId::PrangriLight);
    assert_eq!(
        host.surface_theme(handle)?.tokens.polarity,
        ThemePolarity::Light
    );
    assert_eq!(host.surface_wire_bytes(handle)?, None);
    assert_eq!(host.surface_rgba_fnv1a64(handle)?, None);

    let list = sample_list()?;
    let out = host.present_surface(handle, &list, &[], "custom")?;
    assert_eq!(out.ops_executed, list.len());
    assert_eq!(out.next_deadline_us, None);
    Ok(())
}

#[test]
fn custom_surface_rejects_forged_design_system_before_driver_call() -> Result<(), KitError> {
    let valid =
        DesignSystem::try_from_tokens(PRANGRI_DARK, PRANGRI_METRICS, ThemeTrustTier::Builtin)
            .map_err(KitError::ThemeRejected)?;
    let mut forged = valid;
    forged.tokens.fg_primary = forged.tokens.bg_canvas;

    let mut surface = KitSurface::Custom {
        driver: Box::new(MockCustomDriver {
            caps: SurfaceCapabilities {
                kind: SurfaceKind::Mobile,
                max_width_px: 390,
                max_height_px: 844,
                scale_q8: 512,
                refresh_hz_q8: 60 * 256,
                supports_sdf_aa: true,
                supports_native_fonts: true,
                supports_shadows: true,
                safe_insets_px: [0; 4],
            },
            last_ops: 0,
            last_polarity: None,
        }),
        active_theme: Box::new(valid),
    };
    assert!(matches!(
        surface.set_theme(&forged),
        Err(KitError::ThemeRejected(_))
    ));
    assert_eq!(*surface.theme(), valid);
    Ok(())
}

#[test]
fn wire_surface_driver_clears_stale_bytes_on_failed_present() -> Result<(), KitError> {
    let mut host = PnKitHost::new()?;
    let web = host.create_surface(SurfaceKind::Web, 320, 240)?;
    let list = sample_list()?;
    let _ = host.present_surface(web, &list, &[], "ok")?;
    assert!(host.surface_wire_bytes(web)?.is_some_and(|b| !b.is_empty()));

    let too_many = vec![Rect::new(0, 0, 1, 1); pn_web::canvas2d::MAX_DAMAGE_RECTS + 1];
    assert_eq!(
        host.present_surface(web, &list, &too_many, "bad"),
        Err(KitError::DriverUnavailable)
    );
    assert_eq!(host.surface_wire_bytes(web)?, Some(&[][..]));
    Ok(())
}

#[derive(Debug)]
struct CustomCpuDriver(SoftwareSurfaceDriver);

impl PnBackendDriver for CustomCpuDriver {
    fn capabilities(&self) -> SurfaceCapabilities {
        self.0.capabilities()
    }

    fn present(
        &mut self,
        list: &SrxDisplayList,
        damage: &[Rect],
        glyph_text: &str,
    ) -> Result<DriverFrameOutput, KitError> {
        self.0.present(list, damage, glyph_text)
    }

    fn set_theme(&mut self, ds: &DesignSystem) -> Result<(), KitError> {
        self.0.set_theme(ds)
    }

    fn rgba_surface(&self) -> Option<&RgbaSurface> {
        Some(self.0.surface())
    }
}

#[derive(Debug)]
struct CustomWireDriver(WireSurfaceDriver);

impl PnBackendDriver for CustomWireDriver {
    fn capabilities(&self) -> SurfaceCapabilities {
        self.0.capabilities()
    }

    fn present(
        &mut self,
        list: &SrxDisplayList,
        damage: &[Rect],
        glyph_text: &str,
    ) -> Result<DriverFrameOutput, KitError> {
        self.0.present(list, damage, glyph_text)
    }

    fn set_theme(&mut self, ds: &DesignSystem) -> Result<(), KitError> {
        self.0.set_theme(ds)
    }

    fn wire_bytes(&self) -> Option<&[u8]> {
        Some(self.0.wire_bytes())
    }
}

#[test]
fn host_custom_driver_exposes_rgba_and_wire_readback_uniformly() -> Result<(), KitError> {
    let mut host = PnKitHost::new()?;
    let cpu = SoftwareSurfaceDriver::new(SurfaceKind::Desktop, 64, 32, true)?;
    let cpu_handle = host.register_driver(Box::new(CustomCpuDriver(cpu)))?;
    let wire = WireSurfaceDriver::new(64, 32)?;
    let wire_handle = host.register_driver(Box::new(CustomWireDriver(wire)))?;

    let list = sample_list()?;
    let _ = host.present_surface(cpu_handle, &list, &[], "ok")?;
    let _ = host.present_surface(wire_handle, &list, &[], "ok")?;

    let Some(rgba) = host.surface_rgba(cpu_handle)? else {
        return Err(KitError::DriverUnavailable);
    };
    assert_eq!((rgba.width(), rgba.height()), (64, 32));
    let Some(pixels) = host.surface_rgba_pixels(cpu_handle)? else {
        return Err(KitError::DriverUnavailable);
    };
    assert_eq!(pixels.len(), 64 * 32 * 4);
    assert_eq!(host.surface_rgba_fnv1a64(cpu_handle)?, Some(rgba.fnv1a64()));
    assert!(host.surface_wire_bytes(cpu_handle)?.is_none());

    let Some(bytes) = host.surface_wire_bytes(wire_handle)? else {
        return Err(KitError::DriverUnavailable);
    };
    assert!(validate_wire_v1(bytes).is_ok());
    assert!(host.surface_rgba(wire_handle)?.is_none());
    assert!(host.surface_rgba_pixels(wire_handle)?.is_none());
    assert!(host.surface_rgba_fnv1a64(wire_handle)?.is_none());
    Ok(())
}

#[test]
fn m22_register_driver_rejects_oversized_dimensions_and_zero_scale_or_refresh()
-> Result<(), KitError> {
    let mut host = PnKitHost::new()?;
    for (w, h, scale, refresh) in [
        (MAX_SURFACE_WIDTH + 1, 240, 256, 60 * 256),
        (320, MAX_SURFACE_HEIGHT + 1, 256, 60 * 256),
        (320, 240, 0, 60 * 256),
        (320, 240, 256, 0),
    ] {
        let driver = MockCustomDriver {
            caps: SurfaceCapabilities {
                kind: SurfaceKind::Desktop,
                max_width_px: w,
                max_height_px: h,
                scale_q8: scale,
                refresh_hz_q8: refresh,
                supports_sdf_aa: true,
                supports_native_fonts: false,
                supports_shadows: true,
                safe_insets_px: [0; 4],
            },
            last_ops: 0,
            last_polarity: None,
        };
        assert_eq!(
            host.register_driver(Box::new(driver)),
            Err(KitError::InvalidSurface),
            "expected InvalidSurface for w={w} h={h} scale={scale} refresh={refresh}"
        );
    }
    Ok(())
}
