use super::*;
use core::ptr;

#[allow(unsafe_code)]
unsafe extern "C" fn ok_present(_ctx: *mut c_void, _rgba: *const u8, len: u32, stride: u32) -> u32 {
    if len == 0 || stride == 0 {
        1
    } else {
        PN_HOST_OK
    }
}

#[test]
fn host_abi_size_and_offset_match_c11_header() {
    let ptr_sz = size_of::<*const c_void>();
    assert_eq!(PN_HOST_ABI_VERSION, 1);
    assert_eq!(size_of::<PnSurfaceDescriptorV1>(), 32);
    assert_eq!(offset_of!(PnSurfaceDescriptorV1, surface_epoch), 24);
    assert_eq!(size_of::<PnOsLeafVtableV1>(), 8 + 7 * ptr_sz);
    assert_eq!(offset_of!(PnOsLeafVtableV1, present_rgba), 8 + ptr_sz);
    assert_eq!(
        offset_of!(PnOsLeafVtableV1, read_clipboard_sanitized),
        8 + 6 * ptr_sz
    );
}

#[test]
fn panicking_callback_returns_sentinel_and_logs_fault() {
    let mut ring = FfiFaultRing::new();
    let status = invoke_host_callback(&mut ring, LEAF_PRESENT, 1_000, || {
        panic!("synthetic host callback panic");
    });
    assert_eq!(status, SRX_FFI_PANIC_STATUS);
    assert_eq!(ring.total_faults(), 1);
    let Some(first) = ring.first_fault() else {
        panic!("panic fault must be recorded");
    };
    assert_eq!(first.kind, FfiFaultKind::CallbackPanic as u8);
    assert_eq!(first.status_code, SRX_FFI_PANIC_STATUS);
    assert_eq!(first.leaf_id, LEAF_PRESENT);
}

#[test]
#[allow(unsafe_code)]
fn rejects_mismatched_abi_version_or_struct_size() {
    let mut ring = FfiFaultRing::new();

    // SAFETY: Passing null explicitly tests the fail-closed null check.
    let null_res = unsafe { validate_vtable_ptr(ptr::null(), &mut ring, 10) };
    assert!(matches!(null_res, Err(FfiFaultKind::NullPointer)));

    let mut bad_ver = PnOsLeafVtableV1::empty(ptr::null_mut());
    bad_ver.abi_version = 99;
    assert_eq!(
        validate_vtable(&bad_ver, &mut ring, 20),
        Err(FfiFaultKind::AbiMismatch)
    );

    let mut bad_size = PnOsLeafVtableV1::empty(ptr::null_mut());
    bad_size.struct_size = 16;
    assert_eq!(
        validate_vtable(&bad_size, &mut ring, 30),
        Err(FfiFaultKind::AbiMismatch)
    );

    let mut good = PnOsLeafVtableV1::empty(ptr::null_mut());
    good.present_rgba = Some(ok_present);
    let Ok((mut bridge, _)) = OsLeafBridgeV1::new(good, 40) else {
        panic!("valid vtable must initialize bridge");
    };
    assert_eq!(bridge.present_rgba(&[0u8; 16], 16, 50), Ok(()));
}

#[test]
#[allow(unsafe_code)]
fn validate_vtable_ptr_rejects_truncated_header_without_oob_read() {
    #[repr(C, align(8))]
    struct TruncatedVtableHeader {
        struct_size: u32,
        abi_version: u32,
    }

    let header = TruncatedVtableHeader {
        struct_size: 8,
        abi_version: PN_HOST_ABI_VERSION,
    };
    let mut ring = FfiFaultRing::new();
    let ptr = core::ptr::from_ref(&header).cast::<PnOsLeafVtableV1>();
    // SAFETY: `header` provides the 8-byte `(struct_size, abi_version)` prefix aligned to 8.
    let res = unsafe { validate_vtable_ptr(ptr, &mut ring, 60) };
    assert_eq!(res.err(), Some(FfiFaultKind::AbiMismatch));
    assert_eq!(ring.total_faults(), 1);
    let Some(first) = ring.first_fault() else {
        panic!("truncated vtable fault must be recorded");
    };
    assert_eq!(first.kind, FfiFaultKind::AbiMismatch as u8);
    assert_eq!(first.status_code, 8);
}

#[test]
#[allow(unsafe_code)]
fn validate_vtable_ptr_rejects_misaligned_pointer() {
    #[repr(C, align(8))]
    struct AlignedBuf([u8; size_of::<PnOsLeafVtableV1>() + 8]);

    let buf = AlignedBuf([0u8; size_of::<PnOsLeafVtableV1>() + 8]);
    let ptr = core::ptr::from_ref(&buf.0[1]).cast::<PnOsLeafVtableV1>();
    let mut ring = FfiFaultRing::new();
    // SAFETY: `validate_vtable_ptr` rejects unaligned pointers before any dereference.
    let res = unsafe { validate_vtable_ptr(ptr, &mut ring, 70) };
    assert_eq!(res.err(), Some(FfiFaultKind::AbiMismatch));
    assert_eq!(ring.total_faults(), 1);
    let Some(first) = ring.first_fault() else {
        panic!("misaligned vtable fault must be recorded");
    };
    assert_eq!(first.kind, FfiFaultKind::AbiMismatch as u8);
    assert_eq!(first.extra, align_of::<PnOsLeafVtableV1>() as u32);
}

#[allow(unsafe_code)]
unsafe extern "C" fn ok_but_oversized_glyph(
    _ctx: *mut c_void,
    _cp: u32,
    _px_q4: u16,
    _scale_q8: u16,
    _dst_r8: *mut u8,
    _dst_cap: u32,
    out_wh4: *mut u16,
) -> u32 {
    if !out_wh4.is_null() {
        // SAFETY: `out_wh4` points to a 4-element `u16` buffer per `OsLeafBridgeV1`.
        unsafe {
            *out_wh4 = 64;
            *out_wh4.add(1) = 64;
        }
    }
    PN_HOST_OK
}

#[allow(unsafe_code)]
unsafe extern "C" fn ok_but_nul_clipboard(
    _ctx: *mut c_void,
    dst_utf8: *mut u8,
    dst_cap: u32,
    out_len: *mut u32,
) -> u32 {
    if dst_utf8.is_null() || out_len.is_null() || dst_cap < 4 {
        return 1;
    }
    // SAFETY: `dst_utf8` holds >= 4 bytes and `out_len` holds one `u32`.
    unsafe {
        *dst_utf8 = b'a';
        *dst_utf8.add(1) = 0;
        *dst_utf8.add(2) = b'b';
        *out_len = 3;
    }
    PN_HOST_OK
}

#[test]
fn repeated_post_call_glyph_and_clipboard_faults_trip_circuit_breakers() {
    let mut vt = PnOsLeafVtableV1::empty(ptr::null_mut());
    vt.rasterize_glyph = Some(ok_but_oversized_glyph);
    vt.read_clipboard_sanitized = Some(ok_but_nul_clipboard);
    let Ok((mut bridge, _)) = OsLeafBridgeV1::new(vt, 0) else {
        panic!("valid vtable must initialize bridge");
    };

    let mut glyph_buf = [0u8; 16];
    for t in [10u64, 20, 30] {
        assert_eq!(
            bridge.rasterize_glyph(u32::from(b'A'), 256, 256, &mut glyph_buf, t),
            Err(FfiFaultKind::BufferTooSmall)
        );
    }
    assert!(bridge.fault_ring().is_breaker_open(LEAF_GLYPH));
    assert_eq!(
        bridge.rasterize_glyph(u32::from(b'A'), 256, 256, &mut glyph_buf, 40),
        Err(FfiFaultKind::HostError)
    );

    let mut clip_buf = [0u8; 16];
    for t in [10u64, 20, 30] {
        assert_eq!(
            bridge.read_clipboard_sanitized(&mut clip_buf, t),
            Err(FfiFaultKind::InvalidUtf8)
        );
    }
    assert!(bridge.fault_ring().is_breaker_open(LEAF_CLIPBOARD));
    assert_eq!(
        bridge.read_clipboard_sanitized(&mut clip_buf, 40),
        Err(FfiFaultKind::HostError)
    );
}

#[test]
fn pn_assure_04_ffi_boundary_caps_reject_oversized_ops_dims_and_r8_atlas_into_fault_ring() {
    let mut ring = FfiFaultRing::new();
    assert_eq!(
        validate_display_list_cap(MAX_FFI_DISPLAY_OPS, &mut ring, 1),
        Ok(())
    );
    assert_eq!(
        validate_display_list_cap(MAX_FFI_DISPLAY_OPS + 1, &mut ring, 2),
        Err(FfiBoundaryError::DisplayListTooLarge {
            ops: MAX_FFI_DISPLAY_OPS + 1,
            max: MAX_FFI_DISPLAY_OPS,
        })
    );
    assert_eq!(
        validate_surface_dims_rgba(1920, 1080, &mut ring, 3),
        Ok(1920 * 1080 * 4)
    );
    assert_eq!(
        validate_surface_dims_rgba(0, 1080, &mut ring, 4),
        Err(FfiBoundaryError::SurfaceDimInvalid {
            width_px: 0,
            height_px: 1080,
        })
    );
    assert_eq!(
        validate_surface_dims_rgba(MAX_FFI_SURFACE_DIM_PX + 1, 10, &mut ring, 5),
        Err(FfiBoundaryError::SurfaceDimInvalid {
            width_px: MAX_FFI_SURFACE_DIM_PX + 1,
            height_px: 10,
        })
    );
    assert!(ring.is_breaker_open(LEAF_PRESENT));

    assert_eq!(
        validate_glyph_atlas_upload_r8(256, 256, 65_536, &mut ring, 6),
        Ok(65_536)
    );
    assert_eq!(
        validate_glyph_atlas_upload_r8(8192, 4096, 0, &mut ring, 7),
        Err(FfiBoundaryError::GlyphAtlasTooLarge {
            bytes: 33_554_432,
            max: MAX_FFI_GLYPH_ATLAS_BYTES,
        })
    );
    assert_eq!(
        validate_glyph_atlas_upload_r8(64, 64, 128, &mut ring, 8),
        Err(FfiBoundaryError::GlyphAtlasLenMismatch {
            expected: 4096,
            actual: 128,
        })
    );
    assert_eq!(ring.format_telemetry_tail(16).len(), 5);
}

#[test]
#[allow(unsafe_code)]
fn m28_read_clipboard_sanitized_enforces_cap_and_pn_assure_03_filter() {
    use core::sync::atomic::{AtomicUsize, Ordering};

    static CALL_COUNT: AtomicUsize = AtomicUsize::new(0);
    static PAYLOAD_IDX: AtomicUsize = AtomicUsize::new(0);
    const BAD_PAYLOADS: [&[u8]; 4] = [
        b"\x1b[200~hi",
        "a\u{202E}b".as_bytes(),
        "a\u{0600}b".as_bytes(),
        "a\u{1BCA0}b".as_bytes(),
    ];

    unsafe extern "C" fn bad_clipboard(
        _ctx: *mut c_void,
        dst: *mut u8,
        cap: u32,
        out_len: *mut u32,
    ) -> u32 {
        CALL_COUNT.fetch_add(1, Ordering::SeqCst);
        let idx = PAYLOAD_IDX.load(Ordering::SeqCst) % BAD_PAYLOADS.len();
        let bytes = BAD_PAYLOADS[idx];
        if dst.is_null() || out_len.is_null() || (cap as usize) < bytes.len() {
            return 1;
        }
        // SAFETY: caller passes valid buffer of `cap` bytes and live `out_len`.
        unsafe {
            core::ptr::copy_nonoverlapping(bytes.as_ptr(), dst, bytes.len());
            *out_len = bytes.len() as u32;
        }
        PN_HOST_OK
    }

    unsafe extern "C" fn good_clipboard(
        _ctx: *mut c_void,
        dst: *mut u8,
        cap: u32,
        out_len: *mut u32,
    ) -> u32 {
        let bytes = "ok\n\t\u{FE0F}!".as_bytes();
        if dst.is_null() || out_len.is_null() || (cap as usize) < bytes.len() {
            return 1;
        }
        // SAFETY: caller passes valid buffer of `cap` bytes and live `out_len`.
        unsafe {
            core::ptr::copy_nonoverlapping(bytes.as_ptr(), dst, bytes.len());
            *out_len = bytes.len() as u32;
        }
        PN_HOST_OK
    }

    let mut good_vt = PnOsLeafVtableV1::empty(ptr::null_mut());
    good_vt.read_clipboard_sanitized = Some(good_clipboard);
    let Ok((mut good_bridge, _)) = OsLeafBridgeV1::new(good_vt, 0) else {
        panic!("valid vtable must construct bridge");
    };
    let mut ok_buf = [0u8; 64];
    assert_eq!(
        good_bridge.read_clipboard_sanitized(&mut ok_buf, 1),
        Ok("ok\n\t\u{FE0F}!".len())
    );

    CALL_COUNT.store(0, Ordering::SeqCst);
    let mut bad_vt = PnOsLeafVtableV1::empty(ptr::null_mut());
    bad_vt.read_clipboard_sanitized = Some(bad_clipboard);
    let Ok((mut bad_bridge, _)) = OsLeafBridgeV1::new(bad_vt, 0) else {
        panic!("valid vtable must construct bridge");
    };
    let mut huge = vec![0u8; MAX_HOST_CLIPBOARD_BYTES + 1];
    assert_eq!(
        bad_bridge.read_clipboard_sanitized(&mut huge, 2),
        Err(FfiFaultKind::BufferTooSmall)
    );
    assert_eq!(CALL_COUNT.load(Ordering::SeqCst), 0);

    // Fresh bridge so the 3-in-5s breaker trips strictly from the 3 PN-ASSURE-03 faults.
    let Ok((mut bad_filter_bridge, _)) = OsLeafBridgeV1::new(bad_vt, 0) else {
        panic!("valid vtable must construct bridge");
    };
    let mut buf = [0u8; 64];
    for (i, t) in [10u64, 20, 30].into_iter().enumerate() {
        PAYLOAD_IDX.store(i, Ordering::SeqCst);
        assert_eq!(
            bad_filter_bridge.read_clipboard_sanitized(&mut buf, t),
            Err(FfiFaultKind::InvalidUtf8)
        );
    }
    assert!(
        bad_filter_bridge
            .fault_ring()
            .is_breaker_open(LEAF_CLIPBOARD)
    );
}
