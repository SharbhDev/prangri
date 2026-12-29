//! Integration tests for `PN-ASSURE-04` fail-closed `pn-ffi` boundary caps,
//! `FfiFaultRing` fault routing, and `os_leaf` `PN-ASSURE-03` variation-selector parity.

use core::ffi::c_void;
use core::ptr;
use core::sync::atomic::{AtomicU32, Ordering};

use pn_core::MAX_DISPLAY_OPS;
use pn_ffi::fault_ring::{FfiFaultKind, FfiFaultRing, LEAF_A11Y, LEAF_GLYPH, LEAF_PRESENT};
use pn_ffi::host_abi::{
    MAX_HOST_A11Y_UPDATE_BYTES, MAX_HOST_DISPLAY_OPS, MAX_HOST_GLYPH_ATLAS_BYTES,
    MAX_HOST_GLYPH_ATLAS_PAGE_DIM, MAX_HOST_GLYPH_UPLOAD_BYTES, MAX_HOST_SURFACE_HEIGHT_PX,
    MAX_HOST_SURFACE_RGBA_BYTES, MAX_HOST_SURFACE_WIDTH_PX, OsLeafBridgeV1, PN_HOST_OK,
    PnOsLeafVtableV1, PnSurfaceDescriptorV1, PnSurfaceKind,
};
use pn_ffi::os_leaf::EditableA11yThrottle;
use pn_render::{
    GLYPH_ATLAS_PAGE_DIM, MAX_GLYPH_ATLAS_BYTES, MAX_SURFACE_HEIGHT, MAX_SURFACE_WIDTH,
};

static PRESENT_CALLS: AtomicU32 = AtomicU32::new(0);
static A11Y_CALLS: AtomicU32 = AtomicU32::new(0);
static GLYPH_CALLS: AtomicU32 = AtomicU32::new(0);

#[allow(unsafe_code)]
unsafe extern "C" fn record_present(
    _ctx: *mut c_void,
    _rgba: *const u8,
    _len: u32,
    _stride: u32,
) -> u32 {
    PRESENT_CALLS.fetch_add(1, Ordering::SeqCst);
    PN_HOST_OK
}

#[allow(unsafe_code)]
unsafe extern "C" fn record_a11y(_ctx: *mut c_void, _ptr: *const u8, _len: u32) -> u32 {
    A11Y_CALLS.fetch_add(1, Ordering::SeqCst);
    PN_HOST_OK
}

#[allow(unsafe_code)]
unsafe extern "C" fn oversized_dim_glyph(
    _ctx: *mut c_void,
    _cp: u32,
    _px_q4: u16,
    _scale_q8: u16,
    _dst_r8: *mut u8,
    _dst_cap: u32,
    out_wh4: *mut u16,
) -> u32 {
    GLYPH_CALLS.fetch_add(1, Ordering::SeqCst);
    if !out_wh4.is_null() {
        // SAFETY: `out_wh4` points to 4 `u16` values provided by `OsLeafBridgeV1::rasterize_glyph`.
        unsafe {
            *out_wh4 = MAX_HOST_GLYPH_ATLAS_PAGE_DIM + 1;
            *out_wh4.add(1) = 1;
        }
    }
    PN_HOST_OK
}

fn build_bridge(vtable: PnOsLeafVtableV1) -> Result<OsLeafBridgeV1, FfiFaultKind> {
    let (bridge, _) = OsLeafBridgeV1::new(vtable, 0)?;
    Ok(bridge)
}

#[test]
fn pn_assure_04_host_abi_constants_match_core_and_render() {
    assert_eq!(MAX_HOST_DISPLAY_OPS, MAX_DISPLAY_OPS);
    assert_eq!(MAX_HOST_SURFACE_WIDTH_PX, MAX_SURFACE_WIDTH);
    assert_eq!(MAX_HOST_SURFACE_HEIGHT_PX, MAX_SURFACE_HEIGHT);
    assert_eq!(MAX_HOST_GLYPH_ATLAS_PAGE_DIM, GLYPH_ATLAS_PAGE_DIM);
    assert_eq!(MAX_HOST_GLYPH_ATLAS_BYTES, MAX_GLYPH_ATLAS_BYTES);
    assert_eq!(
        MAX_HOST_SURFACE_RGBA_BYTES,
        (MAX_SURFACE_WIDTH as usize) * (MAX_SURFACE_HEIGHT as usize) * 4
    );
    assert_eq!(
        MAX_HOST_GLYPH_UPLOAD_BYTES,
        (GLYPH_ATLAS_PAGE_DIM as usize) * (GLYPH_ATLAS_PAGE_DIM as usize)
    );
}

#[test]
fn pn_assure_04_surface_descriptor_validate_bounds_fails_closed() {
    let mut ring = FfiFaultRing::new();
    let ok = PnSurfaceDescriptorV1::new(PnSurfaceKind::Desktop, 1280, 720, 256);
    assert_eq!(ok.validate_bounds(&mut ring, 1), Ok(()));
    assert_eq!(ring.total_faults(), 0);

    let mut bad_kind = ok;
    bad_kind.kind = 99;
    assert_eq!(
        bad_kind.validate_bounds(&mut ring, 2),
        Err(FfiFaultKind::AbiMismatch)
    );

    let zero_w = PnSurfaceDescriptorV1::new(PnSurfaceKind::Desktop, 0, 720, 256);
    assert_eq!(
        zero_w.validate_bounds(&mut ring, 3),
        Err(FfiFaultKind::BufferTooSmall)
    );

    let zero_h = PnSurfaceDescriptorV1::new(PnSurfaceKind::Desktop, 1280, 0, 256);
    assert_eq!(
        zero_h.validate_bounds(&mut ring, 4),
        Err(FfiFaultKind::BufferTooSmall)
    );

    let wide = PnSurfaceDescriptorV1::new(
        PnSurfaceKind::Desktop,
        MAX_HOST_SURFACE_WIDTH_PX + 1,
        1,
        256,
    );
    assert_eq!(
        wide.validate_bounds(&mut ring, 5),
        Err(FfiFaultKind::BufferTooSmall)
    );

    let tall = PnSurfaceDescriptorV1::new(
        PnSurfaceKind::Desktop,
        1,
        MAX_HOST_SURFACE_HEIGHT_PX + 1,
        256,
    );
    assert_eq!(
        tall.validate_bounds(&mut ring, 6),
        Err(FfiFaultKind::BufferTooSmall)
    );

    let zero_scale = PnSurfaceDescriptorV1::new(PnSurfaceKind::Desktop, 64, 64, 0);
    assert_eq!(
        zero_scale.validate_bounds(&mut ring, 7),
        Err(FfiFaultKind::AbiMismatch)
    );
    assert_eq!(ring.total_faults(), 6);
}

#[test]
fn pn_assure_04_present_rgba_rejects_invalid_buffers_without_calling_host()
-> Result<(), FfiFaultKind> {
    PRESENT_CALLS.store(0, Ordering::SeqCst);
    let mut vt = PnOsLeafVtableV1::empty(ptr::null_mut());
    vt.present_rgba = Some(record_present);
    let mut bridge = build_bridge(vt)?;

    let empty: [u8; 0] = [];
    assert_eq!(
        bridge.present_rgba(&empty, 4, 10),
        Err(FfiFaultKind::BufferTooSmall)
    );
    assert_eq!(
        bridge.present_rgba(&[0u8; 16], 0, 20),
        Err(FfiFaultKind::BufferTooSmall)
    );
    assert_eq!(
        bridge.present_rgba(&[0u8; 16], 6, 30),
        Err(FfiFaultKind::BufferTooSmall)
    );
    assert!(bridge.fault_ring().is_breaker_open(LEAF_PRESENT));
    assert_eq!(PRESENT_CALLS.load(Ordering::SeqCst), 0);

    let mut bridge2 = build_bridge(vt)?;
    assert_eq!(
        bridge2.present_rgba(&[0u8; 16], MAX_HOST_SURFACE_WIDTH_PX * 4 + 4, 10),
        Err(FfiFaultKind::BufferTooSmall)
    );
    assert_eq!(
        bridge2.present_rgba(&[0u8; 10], 8, 20),
        Err(FfiFaultKind::BufferTooSmall)
    );
    let tall_rgba = vec![0u8; (MAX_HOST_SURFACE_HEIGHT_PX as usize + 1) * 4];
    assert_eq!(
        bridge2.present_rgba(&tall_rgba, 4, 30),
        Err(FfiFaultKind::BufferTooSmall)
    );
    assert_eq!(PRESENT_CALLS.load(Ordering::SeqCst), 0);

    let mut bridge3 = build_bridge(vt)?;
    assert_eq!(bridge3.present_rgba(&[0u8; 16], 8, 10), Ok(()));
    assert_eq!(PRESENT_CALLS.load(Ordering::SeqCst), 1);
    Ok(())
}

#[test]
fn pn_assure_04_display_glyph_and_a11y_validators_fail_closed() -> Result<(), FfiFaultKind> {
    A11Y_CALLS.store(0, Ordering::SeqCst);
    GLYPH_CALLS.store(0, Ordering::SeqCst);
    let mut vt = PnOsLeafVtableV1::empty(ptr::null_mut());
    vt.push_a11y_update = Some(record_a11y);
    vt.rasterize_glyph = Some(oversized_dim_glyph);
    let mut bridge = build_bridge(vt)?;

    assert_eq!(
        bridge.validate_display_list_ops(MAX_HOST_DISPLAY_OPS, 1),
        Ok(())
    );
    assert_eq!(
        bridge.validate_display_list_ops(MAX_HOST_DISPLAY_OPS + 1, 2),
        Err(FfiFaultKind::BufferTooSmall)
    );

    assert_eq!(
        bridge.validate_glyph_atlas_upload(512, 512, MAX_HOST_GLYPH_UPLOAD_BYTES, 3),
        Ok(())
    );
    assert_eq!(
        bridge.validate_glyph_atlas_upload(0, 16, 0, 4),
        Err(FfiFaultKind::BufferTooSmall)
    );
    assert_eq!(
        bridge.validate_glyph_atlas_upload(513, 1, 513, 5),
        Err(FfiFaultKind::BufferTooSmall)
    );
    assert_eq!(
        bridge.validate_glyph_atlas_upload(8, 8, 63, 6),
        Err(FfiFaultKind::BufferTooSmall)
    );
    assert!(bridge.fault_ring().is_breaker_open(LEAF_GLYPH));

    let mut bridge_atlas = build_bridge(vt)?;
    assert_eq!(
        bridge_atlas.validate_glyph_atlas_total_bytes(MAX_HOST_GLYPH_ATLAS_BYTES, 1),
        Ok(())
    );
    assert_eq!(
        bridge_atlas.validate_glyph_atlas_total_bytes(MAX_HOST_GLYPH_ATLAS_BYTES + 1, 2),
        Err(FfiFaultKind::BufferTooSmall)
    );

    let mut oversized_dst = vec![0u8; MAX_HOST_GLYPH_UPLOAD_BYTES + 1];
    assert_eq!(
        bridge_atlas.rasterize_glyph(u32::from(b'A'), 256, 256, &mut oversized_dst, 3),
        Err(FfiFaultKind::BufferTooSmall)
    );
    assert_eq!(GLYPH_CALLS.load(Ordering::SeqCst), 0);

    let mut small_dst = [0u8; 64];
    assert_eq!(
        bridge_atlas.rasterize_glyph(u32::from(b'A'), 256, 256, &mut small_dst, 4),
        Err(FfiFaultKind::BufferTooSmall)
    );
    assert_eq!(GLYPH_CALLS.load(Ordering::SeqCst), 1);

    let oversized_a11y = "a".repeat(MAX_HOST_A11Y_UPDATE_BYTES + 1);
    assert_eq!(
        bridge_atlas.push_a11y_update(&oversized_a11y, 5),
        Err(FfiFaultKind::BufferTooSmall)
    );
    assert_eq!(A11Y_CALLS.load(Ordering::SeqCst), 0);
    assert_eq!(bridge_atlas.fault_ring().total_faults(), 4);
    assert!(!bridge_atlas.fault_ring().is_breaker_open(LEAF_A11Y));
    assert_eq!(bridge_atlas.push_a11y_update("{\"ok\":true}", 6), Ok(()));
    assert_eq!(A11Y_CALLS.load(Ordering::SeqCst), 1);
    Ok(())
}

#[test]
fn pn_assure_04_os_leaf_throttle_strips_non_vs16_variation_selectors() {
    let label = "OK\u{00AD}\u{070F}\u{180E}\u{FE0E}\u{E0100}!\u{FE0F}";
    let mut throttle = EditableA11yThrottle::new(1, label);
    let update = throttle.build_snapshot(100, true, "ok", 0, false);
    assert!(update.is_some());
    if let Some(ev) = update {
        assert_eq!(ev.label, "OK!\u{FE0F}");
    }
}
