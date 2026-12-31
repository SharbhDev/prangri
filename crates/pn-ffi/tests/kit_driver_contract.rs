//! Integration contract tests for `pn-ffi --features kit-driver` wired into `pn_kit::PnKitHost`.

use core::ffi::c_void;
use core::sync::atomic::{AtomicU32, Ordering};

use pn_core::{
    DisplayOp, PRANGRI_DARK, PRANGRI_LIGHT, PRANGRI_METRICS, Rect, RenderBand, TileSlot,
};
use pn_ffi::host_abi::{OsLeafBridgeV1, PnOsLeafVtableV1, PnSurfaceDescriptorV1, PnSurfaceKind};
use pn_ffi::kit_driver::{MobileKitDriver, OsLeafKitDriver, TvKitDriver};
use pn_ffi::surfaces::{
    MobilePlatformKind, MobileSurfaceAdapter, TvPlatformKind, TvSurfaceAdapter,
};
use pn_kit::internal::{
    PnBackendDriver, SbcThemeId, SurfaceKind, ThemeTrustTier, encode_theme_pack_v1,
};
use pn_kit::{KitError, PnKitHost, SrxDisplayList};

static FAIL_PRESENT_CALLS: AtomicU32 = AtomicU32::new(0);

#[allow(unsafe_code)]
unsafe extern "C" fn failing_present_rgba(
    _ctx: *mut c_void,
    _rgba: *const u8,
    _len: u32,
    _stride: u32,
) -> u32 {
    FAIL_PRESENT_CALLS.fetch_add(1, Ordering::SeqCst);
    7
}

fn sample_list() -> Result<SrxDisplayList, KitError> {
    let mut list = SrxDisplayList::new();
    list.push(
        RenderBand::Chrome,
        DisplayOp::FillRect {
            rect: Rect::new(0, 0, 64, 32),
            color_argb: PRANGRI_DARK.bg_elevated,
            radius_px: 4,
            border_width_px: 1,
            border_argb: PRANGRI_DARK.border_subtle,
        },
    )
    .map_err(|_| KitError::InvalidSurface)?;
    Ok(list)
}

#[test]
fn pn_kit_host_registers_os_leaf_driver_and_trips_breaker_into_cpu_fallback() -> Result<(), KitError>
{
    FAIL_PRESENT_CALLS.store(0, Ordering::SeqCst);
    let mut vtable = PnOsLeafVtableV1::empty(core::ptr::null_mut());
    vtable.present_rgba = Some(failing_present_rgba);
    let Ok((bridge, _)) = OsLeafBridgeV1::new(vtable, 0) else {
        return Err(KitError::DriverUnavailable);
    };
    let desc = PnSurfaceDescriptorV1::new(PnSurfaceKind::Desktop, 64, 32, 512);
    let mut driver = OsLeafKitDriver::new(desc, bridge)?;
    driver.set_clock_ms(100);

    let mut host = PnKitHost::new()?;
    let handle = host.register_driver(Box::new(driver))?;
    let list = sample_list()?;

    for _ in 0..3 {
        let out = host.present_surface(handle, &list, &[], "ok")?;
        assert!(out.fallback_engaged);
        assert_eq!(out.next_deadline_us, None);
    }
    assert_eq!(FAIL_PRESENT_CALLS.load(Ordering::SeqCst), 3);

    // 4th frame must short-circuit via the tripped LEAF_PRESENT breaker without invoking C callback.
    let out4 = host.present_surface(handle, &list, &[], "ok")?;
    assert!(out4.fallback_engaged);
    assert_eq!(out4.next_deadline_us, None);
    assert_eq!(FAIL_PRESENT_CALLS.load(Ordering::SeqCst), 3);

    let Some(rgba) = host.surface_rgba(handle)? else {
        return Err(KitError::DriverUnavailable);
    };
    assert_eq!((rgba.width(), rgba.height()), (64, 32));
    let Some(pixels) = host.surface_rgba_pixels(handle)? else {
        return Err(KitError::DriverUnavailable);
    };
    assert_eq!(pixels.len(), 64 * 32 * 4);
    assert_ne!(host.surface_rgba_fnv1a64(handle)?, None);
    assert_ne!(host.surface_rgba_fnv1a64(handle)?, Some(0));
    Ok(())
}

#[cfg_attr(
    miri,
    ignore = "full-res 720p software framebuffer exceeds Miri time budget"
)]
#[test]
fn pn_kit_host_registers_mobile_and_tv_drivers_across_theme_hot_swap() -> Result<(), KitError> {
    let mut mobile_desc = PnSurfaceDescriptorV1::new(PnSurfaceKind::Mobile, 390, 844, 768);
    mobile_desc.inset_top_px = 47;
    mobile_desc.inset_bottom_px = 34;
    let Ok(mobile_adapter) = MobileSurfaceAdapter::new(
        MobilePlatformKind::IosUiKit,
        mobile_desc,
        PRANGRI_DARK.bg_canvas,
        None,
    ) else {
        return Err(KitError::InvalidSurface);
    };
    let mobile_driver = MobileKitDriver::new(mobile_adapter)?;

    let tv_desc = PnSurfaceDescriptorV1::new(PnSurfaceKind::Tv10ft, 1280, 720, 512);
    let tiles = vec![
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
            row: 0,
            col_span: 1,
            row_span: 1,
            stale: false,
        },
        TileSlot {
            id: 3,
            col: 0,
            row: 1,
            col_span: 1,
            row_span: 1,
            stale: false,
        },
        TileSlot {
            id: 4,
            col: 1,
            row: 1,
            col_span: 1,
            row_span: 1,
            stale: false,
        },
    ];
    let Ok(tv_adapter) = TvSurfaceAdapter::new(
        TvPlatformKind::TvOs,
        tv_desc,
        2,
        2,
        tiles,
        PRANGRI_DARK.bg_canvas,
        None,
    ) else {
        return Err(KitError::InvalidSurface);
    };
    assert_eq!(tv_adapter.scc_count(), 1);
    let tv_driver = TvKitDriver::new(tv_adapter)?;

    let mut host = PnKitHost::new()?;
    let mobile_handle = host.register_driver(Box::new(mobile_driver))?;
    let tv_handle = host.register_driver(Box::new(tv_driver))?;

    let mut pack = Vec::new();
    let _header = encode_theme_pack_v1(&PRANGRI_LIGHT, &PRANGRI_METRICS, &mut pack)
        .map_err(KitError::ThemePackInvalid)?;
    let external_light = host.register_theme_pack(&pack)?;
    assert_eq!(host.theme(external_light)?.trust, ThemeTrustTier::Untrusted);

    host.apply_theme(mobile_handle, external_light)?;
    host.apply_theme(tv_handle, external_light)?;
    host.set_surface_glyph_provider(
        mobile_handle,
        Box::new(pn_kit::internal::CachedGlyphProvider::with_default_budget(
            Box::new(pn_kit::internal::Rom8x16Provider),
        )),
    )?;
    host.set_surface_glyph_provider(
        tv_handle,
        Box::new(pn_kit::internal::CachedGlyphProvider::with_default_budget(
            Box::new(pn_kit::internal::Rom8x16Provider),
        )),
    )?;

    let mobile_ctx = host.render_context(mobile_handle, true, 10)?;
    assert_eq!(mobile_ctx.theme, SbcThemeId::PrangriLight);
    assert_eq!(
        mobile_ctx.metrics.profile,
        SurfaceKind::Mobile.to_surface_profile()
    );
    assert_eq!(
        host.surface_capabilities(mobile_handle)?.safe_insets_px,
        [47, 0, 34, 0]
    );

    let tv_ctx = host.render_context(tv_handle, true, 10)?;
    assert_eq!(tv_ctx.theme, SbcThemeId::PrangriLight);
    assert_eq!(
        tv_ctx.metrics.profile,
        SurfaceKind::Tv10ft.to_surface_profile()
    );
    assert_eq!(
        host.surface_capabilities(tv_handle)?.safe_insets_px,
        [36, 64, 36, 64]
    );

    let empty = SrxDisplayList::new();
    assert_eq!(
        host.present_surface(mobile_handle, &empty, &[], "")?
            .next_deadline_us,
        None
    );
    assert_eq!(
        host.present_surface(tv_handle, &empty, &[], "")?
            .next_deadline_us,
        None
    );

    let Some(mobile_pixels) = host.surface_rgba_pixels(mobile_handle)? else {
        return Err(KitError::DriverUnavailable);
    };
    assert_eq!(mobile_pixels.len(), 390 * 844 * 4);
    assert_ne!(host.surface_rgba_fnv1a64(mobile_handle)?, None);
    assert_ne!(host.surface_rgba_fnv1a64(mobile_handle)?, Some(0));

    let Some(tv_pixels) = host.surface_rgba_pixels(tv_handle)? else {
        return Err(KitError::DriverUnavailable);
    };
    assert_eq!(tv_pixels.len(), 1280 * 720 * 4);
    assert_ne!(host.surface_rgba_fnv1a64(tv_handle)?, None);
    assert_ne!(host.surface_rgba_fnv1a64(tv_handle)?, Some(0));
    Ok(())
}

#[cfg(feature = "native-fonts")]
mod native_fonts_contract {
    use core::ffi::c_void;
    use core::sync::atomic::{AtomicU32, AtomicU64, Ordering};

    use pn_core::{DisplayOp, PRANGRI_DARK, Rect, RenderBand};
    use pn_ffi::fonts::NativeFontBackend;
    use pn_ffi::host_abi::{
        OsLeafBridgeV1, PN_HOST_OK, PnOsLeafVtableV1, PnSurfaceDescriptorV1, PnSurfaceKind,
    };
    use pn_ffi::kit_driver::OsLeafKitDriver;
    use pn_kit::{KitError, PnKitHost, SrxDisplayList};

    static LAST_PRESENT_HASH: AtomicU64 = AtomicU64::new(0);
    static OK_GLYPH_CALLS: AtomicU32 = AtomicU32::new(0);
    static FAIL_GLYPH_CALLS: AtomicU32 = AtomicU32::new(0);

    fn fnv1a64(bytes: &[u8]) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for &b in bytes {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
        h
    }

    #[allow(unsafe_code)]
    unsafe extern "C" fn capture_present_rgba(
        _ctx: *mut c_void,
        rgba: *const u8,
        len: u32,
        _stride: u32,
    ) -> u32 {
        if rgba.is_null() {
            return 1;
        }
        // SAFETY: Caller guarantees `rgba` is valid for `len` bytes for the call duration.
        let bytes = unsafe { core::slice::from_raw_parts(rgba, len as usize) };
        LAST_PRESENT_HASH.store(fnv1a64(bytes), Ordering::SeqCst);
        PN_HOST_OK
    }

    #[allow(unsafe_code)]
    unsafe extern "C" fn solid_native_glyph_ok(
        _ctx: *mut c_void,
        _codepoint: u32,
        _px_size_q4: u16,
        _scale_q8: u16,
        out_r8: *mut u8,
        out_cap: u32,
        out_wh4: *mut u16,
    ) -> u32 {
        OK_GLYPH_CALLS.fetch_add(1, Ordering::SeqCst);
        if out_r8.is_null() || out_wh4.is_null() || out_cap < 128 {
            return 2;
        }
        // SAFETY: Checked `out_wh4` non-null and `out_r8` non-null with `out_cap >= 128`.
        unsafe {
            *out_wh4 = 8;
            *out_wh4.add(1) = 16;
            *out_wh4.add(2) = 0;
            *out_wh4.add(3) = 14;
            core::ptr::write_bytes(out_r8, 0xFF, 128);
        }
        PN_HOST_OK
    }

    #[allow(unsafe_code)]
    unsafe extern "C" fn failing_native_glyph(
        _ctx: *mut c_void,
        _codepoint: u32,
        _px_size_q4: u16,
        _scale_q8: u16,
        _out_r8: *mut u8,
        _out_cap: u32,
        _out_wh4: *mut u16,
    ) -> u32 {
        FAIL_GLYPH_CALLS.fetch_add(1, Ordering::SeqCst);
        9
    }

    fn glyph_slab_list() -> Result<SrxDisplayList, KitError> {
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
        Ok(list)
    }

    #[test]
    fn pn_kit_host_os_leaf_native_fonts_rasterize_and_trip_breaker_to_rom_fallback()
    -> Result<(), KitError> {
        LAST_PRESENT_HASH.store(0, Ordering::SeqCst);
        OK_GLYPH_CALLS.store(0, Ordering::SeqCst);
        FAIL_GLYPH_CALLS.store(0, Ordering::SeqCst);

        let desc = PnSurfaceDescriptorV1::new(PnSurfaceKind::Desktop, 32, 16, 256);
        let list = glyph_slab_list()?;

        // 1. ROM baseline hash.
        let mut rom_vt = PnOsLeafVtableV1::empty(core::ptr::null_mut());
        rom_vt.present_rgba = Some(capture_present_rgba);
        let Ok((rom_bridge, _)) = OsLeafBridgeV1::new(rom_vt, 0) else {
            return Err(KitError::DriverUnavailable);
        };
        let rom_driver = OsLeafKitDriver::new(desc, rom_bridge)?;
        let mut host = PnKitHost::new()?;
        let rom_handle = host.register_driver(Box::new(rom_driver))?;
        let rom_out = host.present_surface(rom_handle, &list, &[], "ABCD")?;
        assert!(!rom_out.fallback_engaged);
        let rom_hash = LAST_PRESENT_HASH.load(Ordering::SeqCst);
        assert_ne!(rom_hash, 0);

        // 2. Native font active hash differs from ROM baseline.
        let mut ok_vt = PnOsLeafVtableV1::empty(core::ptr::null_mut());
        ok_vt.present_rgba = Some(capture_present_rgba);
        ok_vt.rasterize_glyph = Some(solid_native_glyph_ok);
        let Ok((ok_bridge, _)) = OsLeafBridgeV1::new(ok_vt, 0) else {
            return Err(KitError::DriverUnavailable);
        };
        let mut ok_driver = OsLeafKitDriver::new(desc, ok_bridge)?;
        ok_driver.enable_native_fonts(NativeFontBackend::CoreText);
        let ok_handle = host.register_driver(Box::new(ok_driver))?;
        let ok_out = host.present_surface(ok_handle, &list, &[], "ABCD")?;
        assert!(!ok_out.fallback_engaged);
        assert_eq!(OK_GLYPH_CALLS.load(Ordering::SeqCst), 4);
        let native_hash = LAST_PRESENT_HASH.load(Ordering::SeqCst);
        assert_ne!(native_hash, rom_hash);

        // 2b. Second frame hits CachedGlyphProvider atlas with zero additional C11 FFI calls.
        let ok_out2 = host.present_surface(ok_handle, &list, &[], "ABCD")?;
        assert!(!ok_out2.fallback_engaged);
        assert_eq!(OK_GLYPH_CALLS.load(Ordering::SeqCst), 4);
        assert_eq!(LAST_PRESENT_HASH.load(Ordering::SeqCst), native_hash);

        // 3. Native font failures trip LEAF_GLYPH breaker after 3 calls and fall back to ROM parity.
        let mut fail_vt = PnOsLeafVtableV1::empty(core::ptr::null_mut());
        fail_vt.present_rgba = Some(capture_present_rgba);
        fail_vt.rasterize_glyph = Some(failing_native_glyph);
        let Ok((fail_bridge, _)) = OsLeafBridgeV1::new(fail_vt, 0) else {
            return Err(KitError::DriverUnavailable);
        };
        let mut fail_driver = OsLeafKitDriver::new(desc, fail_bridge)?;
        fail_driver.set_clock_ms(100);
        fail_driver.enable_native_fonts(NativeFontBackend::CoreText);
        let fail_handle = host.register_driver(Box::new(fail_driver))?;
        let fail_out1 = host.present_surface(fail_handle, &list, &[], "ABCD")?;
        assert!(!fail_out1.fallback_engaged);
        assert_eq!(FAIL_GLYPH_CALLS.load(Ordering::SeqCst), 3);
        assert_eq!(LAST_PRESENT_HASH.load(Ordering::SeqCst), rom_hash);

        let fail_out2 = host.present_surface(fail_handle, &list, &[], "ABCD")?;
        assert!(!fail_out2.fallback_engaged);
        assert_eq!(FAIL_GLYPH_CALLS.load(Ordering::SeqCst), 3);
        assert_eq!(LAST_PRESENT_HASH.load(Ordering::SeqCst), rom_hash);

        let empty = SrxDisplayList::new();
        assert_eq!(
            host.present_surface(fail_handle, &empty, &[], "")?
                .next_deadline_us,
            None
        );
        Ok(())
    }

    static SBC_GLYPH_CALLS: AtomicU32 = AtomicU32::new(0);

    #[allow(unsafe_code)]
    unsafe extern "C" fn sbc_native_glyph_ok(
        _ctx: *mut c_void,
        _codepoint: u32,
        _px_size_q4: u16,
        _scale_q8: u16,
        out_r8: *mut u8,
        out_cap: u32,
        out_wh4: *mut u16,
    ) -> u32 {
        SBC_GLYPH_CALLS.fetch_add(1, Ordering::SeqCst);
        if out_r8.is_null() || out_wh4.is_null() || out_cap < 128 {
            return 2;
        }
        // SAFETY: Checked `out_wh4` non-null and `out_r8` non-null with `out_cap >= 128`.
        unsafe {
            *out_wh4 = 8;
            *out_wh4.add(1) = 16;
            *out_wh4.add(2) = 0;
            *out_wh4.add(3) = 14;
            core::ptr::write_bytes(out_r8, 0xFF, 128);
        }
        PN_HOST_OK
    }

    #[test]
    fn pn_kit_host_sbc_native_fonts_keeps_zero_byte_atlas_passthrough() -> Result<(), KitError> {
        SBC_GLYPH_CALLS.store(0, Ordering::SeqCst);
        let desc = PnSurfaceDescriptorV1::new(PnSurfaceKind::Sbc512MiB, 32, 16, 256);
        let list = glyph_slab_list()?;
        let mut sbc_vt = PnOsLeafVtableV1::empty(core::ptr::null_mut());
        sbc_vt.rasterize_glyph = Some(sbc_native_glyph_ok);
        let Ok((sbc_bridge, _)) = OsLeafBridgeV1::new(sbc_vt, 0) else {
            return Err(KitError::DriverUnavailable);
        };
        let mut sbc_driver = OsLeafKitDriver::new(desc, sbc_bridge)?;
        sbc_driver.enable_native_fonts(NativeFontBackend::CoreText);
        let mut host = PnKitHost::new()?;
        let sbc_handle = host.register_driver(Box::new(sbc_driver))?;

        let _ = host.present_surface(sbc_handle, &list, &[], "ABCD")?;
        assert_eq!(SBC_GLYPH_CALLS.load(Ordering::SeqCst), 4);
        let _ = host.present_surface(sbc_handle, &list, &[], "ABCD")?;
        assert_eq!(SBC_GLYPH_CALLS.load(Ordering::SeqCst), 8);
        Ok(())
    }
}

#[test]
fn kit_drivers_reject_forged_design_system_without_mutating_state() -> Result<(), KitError> {
    let vtable = PnOsLeafVtableV1::empty(core::ptr::null_mut());
    let Ok((bridge, _)) = OsLeafBridgeV1::new(vtable, 0) else {
        return Err(KitError::DriverUnavailable);
    };
    let os_desc = PnSurfaceDescriptorV1::new(PnSurfaceKind::Desktop, 32, 32, 512);
    let mut os_driver = OsLeafKitDriver::new(os_desc, bridge)?;

    let mobile_desc = PnSurfaceDescriptorV1::new(PnSurfaceKind::Mobile, 64, 64, 512);
    let Ok(mobile_adapter) = MobileSurfaceAdapter::new(
        MobilePlatformKind::IosUiKit,
        mobile_desc,
        PRANGRI_DARK.bg_canvas,
        None,
    ) else {
        return Err(KitError::InvalidSurface);
    };
    let mut mobile_driver = MobileKitDriver::new(mobile_adapter)?;

    let tv_desc = PnSurfaceDescriptorV1::new(PnSurfaceKind::Tv10ft, 64, 64, 512);
    let tiles = vec![TileSlot {
        id: 1,
        col: 0,
        row: 0,
        col_span: 1,
        row_span: 1,
        stale: false,
    }];
    let Ok(tv_adapter) = TvSurfaceAdapter::new(
        TvPlatformKind::TvOs,
        tv_desc,
        1,
        1,
        tiles,
        PRANGRI_DARK.bg_canvas,
        None,
    ) else {
        return Err(KitError::InvalidSurface);
    };
    let mut tv_driver = TvKitDriver::new(tv_adapter)?;

    let os_theme_before = *os_driver.theme();
    let os_hash_before = os_driver.rgba_fnv1a64();
    let mobile_theme_before = *mobile_driver.theme();
    let mobile_hash_before = mobile_driver.adapter().rgba_fnv1a64();
    let tv_theme_before = *tv_driver.theme();
    let tv_hash_before = tv_driver.adapter().rgba_fnv1a64();

    let mut forged = os_theme_before;
    forged.tokens.fg_primary = forged.tokens.bg_canvas;

    assert!(matches!(
        os_driver.set_theme(&forged),
        Err(KitError::ThemeRejected(_))
    ));
    assert_eq!(*os_driver.theme(), os_theme_before);
    assert_eq!(os_driver.rgba_fnv1a64(), os_hash_before);

    assert!(matches!(
        mobile_driver.set_theme(&forged),
        Err(KitError::ThemeRejected(_))
    ));
    assert_eq!(*mobile_driver.theme(), mobile_theme_before);
    assert_eq!(mobile_driver.adapter().rgba_fnv1a64(), mobile_hash_before);

    assert!(matches!(
        tv_driver.set_theme(&forged),
        Err(KitError::ThemeRejected(_))
    ));
    assert_eq!(*tv_driver.theme(), tv_theme_before);
    assert_eq!(tv_driver.adapter().rgba_fnv1a64(), tv_hash_before);
    Ok(())
}

#[test]
fn os_leaf_kit_driver_rejects_zero_dimensions_and_invalid_surface_kind() -> Result<(), KitError> {
    let mut bad_kind = PnSurfaceDescriptorV1::new(PnSurfaceKind::Desktop, 64, 32, 512);
    bad_kind.kind = 99;
    let bad_descs = [
        PnSurfaceDescriptorV1::new(PnSurfaceKind::Desktop, 0, 32, 512),
        PnSurfaceDescriptorV1::new(PnSurfaceKind::Desktop, 64, 0, 512),
        bad_kind,
    ];
    for desc in bad_descs {
        let vtable = PnOsLeafVtableV1::empty(core::ptr::null_mut());
        let Ok((bridge, _)) = OsLeafBridgeV1::new(vtable, 0) else {
            return Err(KitError::DriverUnavailable);
        };
        assert_eq!(
            OsLeafKitDriver::new(desc, bridge).err(),
            Some(KitError::InvalidSurface)
        );
    }
    Ok(())
}
