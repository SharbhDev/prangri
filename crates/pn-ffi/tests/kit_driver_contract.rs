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
use pn_kit::{
    KitError, PnKitHost, SbcThemeId, SrxDisplayList, SurfaceKind, ThemeTrustTier,
    encode_theme_pack_v1,
};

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
    Ok(())
}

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
    Ok(())
}
