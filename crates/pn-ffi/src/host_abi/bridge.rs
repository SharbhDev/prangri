//! Safe bridge over a validated OS leaf vtable.

use super::*;

impl OsLeafBridgeV1 {
    /// Validates `vtable` and constructs a bridge backed by a fresh [`FfiFaultRing`].
    pub fn new(
        vtable: PnOsLeafVtableV1,
        now_ms: u64,
    ) -> Result<(Self, FfiFaultRing), FfiFaultKind> {
        let mut ring = FfiFaultRing::new();
        validate_vtable(&vtable, &mut ring, now_ms)?;
        Ok((
            Self {
                vtable,
                ring: FfiFaultRing::new(),
            },
            ring,
        ))
    }

    /// Borrows the bridge's [`FfiFaultRing`].
    #[must_use]
    pub const fn fault_ring(&self) -> &FfiFaultRing {
        &self.ring
    }

    /// Mutably borrows the bridge's [`FfiFaultRing`].
    pub fn fault_ring_mut(&mut self) -> &mut FfiFaultRing {
        &mut self.ring
    }

    /// Copies the validated vtable.
    #[must_use]
    pub const fn vtable(&self) -> PnOsLeafVtableV1 {
        self.vtable
    }

    /// Validates a display-list operation count fail-closed (`PN-ASSURE-04`).
    pub fn validate_display_list_ops(
        &mut self,
        op_count: usize,
        now_ms: u64,
    ) -> Result<(), FfiFaultKind> {
        if op_count > MAX_HOST_DISPLAY_OPS {
            self.ring.record(
                LEAF_PRESENT,
                FfiFaultKind::BufferTooSmall,
                u32::try_from(op_count).unwrap_or(u32::MAX),
                MAX_HOST_DISPLAY_OPS as u32,
                now_ms,
            );
            return Err(FfiFaultKind::BufferTooSmall);
        }
        Ok(())
    }

    /// Validates one `R8` glyph atlas page upload fail-closed (`PN-ASSURE-04`).
    pub fn validate_glyph_atlas_upload(
        &mut self,
        width_px: u16,
        height_px: u16,
        r8_bytes: usize,
        now_ms: u64,
    ) -> Result<(), FfiFaultKind> {
        let expected = usize::from(width_px).saturating_mul(usize::from(height_px));
        if width_px == 0
            || height_px == 0
            || width_px > MAX_HOST_GLYPH_ATLAS_PAGE_DIM
            || height_px > MAX_HOST_GLYPH_ATLAS_PAGE_DIM
            || expected != r8_bytes
            || r8_bytes > MAX_HOST_GLYPH_UPLOAD_BYTES
        {
            self.ring.record(
                LEAF_GLYPH,
                FfiFaultKind::BufferTooSmall,
                u32::try_from(r8_bytes).unwrap_or(u32::MAX),
                MAX_HOST_GLYPH_UPLOAD_BYTES as u32,
                now_ms,
            );
            return Err(FfiFaultKind::BufferTooSmall);
        }
        Ok(())
    }

    /// Validates cumulative `R8` glyph atlas storage fail-closed (`PN-ASSURE-04`).
    pub fn validate_glyph_atlas_total_bytes(
        &mut self,
        total_bytes: usize,
        now_ms: u64,
    ) -> Result<(), FfiFaultKind> {
        if total_bytes > MAX_HOST_GLYPH_ATLAS_BYTES {
            self.ring.record(
                LEAF_GLYPH,
                FfiFaultKind::BufferTooSmall,
                u32::try_from(total_bytes).unwrap_or(u32::MAX),
                MAX_HOST_GLYPH_ATLAS_BYTES as u32,
                now_ms,
            );
            return Err(FfiFaultKind::BufferTooSmall);
        }
        Ok(())
    }

    /// Calls `present_rgba` if wired and `LEAF_PRESENT` breaker is closed.
    #[allow(unsafe_code)]
    pub fn present_rgba(
        &mut self,
        rgba: &[u8],
        stride: u32,
        now_ms: u64,
    ) -> Result<(), FfiFaultKind> {
        if self.ring.is_breaker_open(LEAF_PRESENT) {
            return Err(FfiFaultKind::HostError);
        }
        let Some(cb) = self.vtable.present_rgba else {
            self.ring
                .record(LEAF_PRESENT, FfiFaultKind::NullPointer, 0, 0, now_ms);
            return Err(FfiFaultKind::NullPointer);
        };
        let stride_usize = stride as usize;
        let max_stride = MAX_HOST_SURFACE_WIDTH_PX.saturating_mul(4);
        if rgba.is_empty()
            || rgba.len() > MAX_HOST_SURFACE_RGBA_BYTES
            || stride == 0
            || !stride.is_multiple_of(4)
            || stride > max_stride
            || !rgba.len().is_multiple_of(stride_usize)
            || (rgba.len() / stride_usize) > (MAX_HOST_SURFACE_HEIGHT_PX as usize)
        {
            self.ring.record(
                LEAF_PRESENT,
                FfiFaultKind::BufferTooSmall,
                u32::try_from(rgba.len()).unwrap_or(u32::MAX),
                stride,
                now_ms,
            );
            return Err(FfiFaultKind::BufferTooSmall);
        }
        let Ok(len_u32) = u32::try_from(rgba.len()) else {
            self.ring
                .record(LEAF_PRESENT, FfiFaultKind::BufferTooSmall, 0, 0, now_ms);
            return Err(FfiFaultKind::BufferTooSmall);
        };
        let ctx = self.vtable.user_ctx;
        let ptr = rgba.as_ptr();
        let status = invoke_host_callback(&mut self.ring, LEAF_PRESENT, now_ms, || {
            // SAFETY: `ptr` borrows `rgba` for `len_u32` bytes strictly during this synchronous call.
            unsafe { cb(ctx, ptr, len_u32, stride) }
        });
        status_to_result(status)
    }

    /// Calls `request_wake` if wired and `LEAF_WAKE` breaker is closed.
    #[allow(unsafe_code)]
    pub fn request_wake(&mut self, deadline_us: u64, now_ms: u64) -> Result<(), FfiFaultKind> {
        if self.ring.is_breaker_open(LEAF_WAKE) {
            return Err(FfiFaultKind::HostError);
        }
        let Some(cb) = self.vtable.request_wake else {
            self.ring
                .record(LEAF_WAKE, FfiFaultKind::NullPointer, 0, 0, now_ms);
            return Err(FfiFaultKind::NullPointer);
        };
        let ctx = self.vtable.user_ctx;
        let status = invoke_host_callback(&mut self.ring, LEAF_WAKE, now_ms, || {
            // SAFETY: Host callback receives its own opaque `ctx` and scalar `deadline_us`.
            unsafe { cb(ctx, deadline_us) }
        });
        status_to_result(status)
    }

    /// Calls `query_ime_rect` if wired and `LEAF_IME` breaker is closed.
    #[allow(unsafe_code)]
    pub fn query_ime_rect(&mut self, now_ms: u64) -> Result<[i32; 4], FfiFaultKind> {
        if self.ring.is_breaker_open(LEAF_IME) {
            return Err(FfiFaultKind::HostError);
        }
        let Some(cb) = self.vtable.query_ime_rect else {
            self.ring
                .record(LEAF_IME, FfiFaultKind::NullPointer, 0, 0, now_ms);
            return Err(FfiFaultKind::NullPointer);
        };
        let ctx = self.vtable.user_ctx;
        let mut xywh = [0i32; 4];
        let out_ptr = xywh.as_mut_ptr();
        let status = invoke_host_callback(&mut self.ring, LEAF_IME, now_ms, || {
            // SAFETY: `out_ptr` points to a 4-element `i32` stack buffer valid for the call.
            unsafe { cb(ctx, out_ptr) }
        });
        status_to_result(status)?;
        Ok(xywh)
    }

    /// Calls `push_a11y_update` if wired and `LEAF_A11Y` breaker is closed.
    #[allow(unsafe_code)]
    pub fn push_a11y_update(&mut self, utf8_json: &str, now_ms: u64) -> Result<(), FfiFaultKind> {
        if self.ring.is_breaker_open(LEAF_A11Y) {
            return Err(FfiFaultKind::HostError);
        }
        let Some(cb) = self.vtable.push_a11y_update else {
            self.ring
                .record(LEAF_A11Y, FfiFaultKind::NullPointer, 0, 0, now_ms);
            return Err(FfiFaultKind::NullPointer);
        };
        if utf8_json.len() > MAX_HOST_A11Y_UPDATE_BYTES {
            self.ring.record(
                LEAF_A11Y,
                FfiFaultKind::BufferTooSmall,
                u32::try_from(utf8_json.len()).unwrap_or(u32::MAX),
                MAX_HOST_A11Y_UPDATE_BYTES as u32,
                now_ms,
            );
            return Err(FfiFaultKind::BufferTooSmall);
        }
        let Ok(len_u32) = u32::try_from(utf8_json.len()) else {
            self.ring
                .record(LEAF_A11Y, FfiFaultKind::BufferTooSmall, 0, 0, now_ms);
            return Err(FfiFaultKind::BufferTooSmall);
        };
        let ctx = self.vtable.user_ctx;
        let ptr = utf8_json.as_ptr();
        let status = invoke_host_callback(&mut self.ring, LEAF_A11Y, now_ms, || {
            // SAFETY: `ptr` borrows valid UTF-8 `utf8_json` for `len_u32` bytes during this call.
            unsafe { cb(ctx, ptr, len_u32) }
        });
        status_to_result(status)
    }

    /// Calls `rasterize_glyph` into caller-owned `dst_r8` and validates returned dimensions.
    #[allow(unsafe_code)]
    pub fn rasterize_glyph(
        &mut self,
        codepoint: u32,
        px_q4: u16,
        scale_q8: u16,
        dst_r8: &mut [u8],
        now_ms: u64,
    ) -> Result<[u16; 4], FfiFaultKind> {
        if self.ring.is_breaker_open(LEAF_GLYPH) {
            return Err(FfiFaultKind::HostError);
        }
        let Some(cb) = self.vtable.rasterize_glyph else {
            self.ring
                .record(LEAF_GLYPH, FfiFaultKind::NullPointer, 0, 0, now_ms);
            return Err(FfiFaultKind::NullPointer);
        };
        if dst_r8.len() > MAX_HOST_GLYPH_UPLOAD_BYTES {
            self.ring.record(
                LEAF_GLYPH,
                FfiFaultKind::BufferTooSmall,
                u32::try_from(dst_r8.len()).unwrap_or(u32::MAX),
                MAX_HOST_GLYPH_UPLOAD_BYTES as u32,
                now_ms,
            );
            return Err(FfiFaultKind::BufferTooSmall);
        }
        let Ok(cap_u32) = u32::try_from(dst_r8.len()) else {
            self.ring
                .record(LEAF_GLYPH, FfiFaultKind::BufferTooSmall, 0, 0, now_ms);
            return Err(FfiFaultKind::BufferTooSmall);
        };
        let ctx = self.vtable.user_ctx;
        let dst_ptr = dst_r8.as_mut_ptr();
        let mut wh4 = [0u16; 4];
        let wh_ptr = wh4.as_mut_ptr();
        let status = invoke_host_callback_raw(&mut self.ring, LEAF_GLYPH, now_ms, || {
            // SAFETY: `dst_ptr` is writable for `cap_u32` bytes and `wh_ptr` for 4 `u16` values.
            unsafe { cb(ctx, codepoint, px_q4, scale_q8, dst_ptr, cap_u32, wh_ptr) }
        });
        status_to_result(status)?;
        let needed = usize::from(wh4[0]).saturating_mul(usize::from(wh4[1]));
        if wh4[0] > MAX_HOST_GLYPH_ATLAS_PAGE_DIM
            || wh4[1] > MAX_HOST_GLYPH_ATLAS_PAGE_DIM
            || needed > dst_r8.len()
            || needed > MAX_HOST_GLYPH_UPLOAD_BYTES
        {
            self.ring.record(
                LEAF_GLYPH,
                FfiFaultKind::BufferTooSmall,
                u32::try_from(needed).unwrap_or(u32::MAX),
                dst_r8.len() as u32,
                now_ms,
            );
            return Err(FfiFaultKind::BufferTooSmall);
        }
        self.ring.record_success(LEAF_GLYPH);
        Ok(wh4)
    }

    /// Calls `read_clipboard_sanitized` and validates UTF-8 and returned byte length.
    #[allow(unsafe_code)]
    pub fn read_clipboard_sanitized(
        &mut self,
        dst_utf8: &mut [u8],
        now_ms: u64,
    ) -> Result<usize, FfiFaultKind> {
        if self.ring.is_breaker_open(LEAF_CLIPBOARD) {
            return Err(FfiFaultKind::HostError);
        }
        let Some(cb) = self.vtable.read_clipboard_sanitized else {
            self.ring
                .record(LEAF_CLIPBOARD, FfiFaultKind::NullPointer, 0, 0, now_ms);
            return Err(FfiFaultKind::NullPointer);
        };
        if dst_utf8.len() > MAX_HOST_CLIPBOARD_BYTES {
            self.ring.record(
                LEAF_CLIPBOARD,
                FfiFaultKind::BufferTooSmall,
                u32::try_from(dst_utf8.len()).unwrap_or(u32::MAX),
                MAX_HOST_CLIPBOARD_BYTES as u32,
                now_ms,
            );
            return Err(FfiFaultKind::BufferTooSmall);
        }
        let Ok(cap_u32) = u32::try_from(dst_utf8.len()) else {
            self.ring
                .record(LEAF_CLIPBOARD, FfiFaultKind::BufferTooSmall, 0, 0, now_ms);
            return Err(FfiFaultKind::BufferTooSmall);
        };
        let ctx = self.vtable.user_ctx;
        let dst_ptr = dst_utf8.as_mut_ptr();
        let mut out_len = 0u32;
        let out_ptr = &mut out_len as *mut u32;
        let status = invoke_host_callback_raw(&mut self.ring, LEAF_CLIPBOARD, now_ms, || {
            // SAFETY: `dst_ptr` is writable for `cap_u32` bytes and `out_ptr` points to one `u32`.
            unsafe { cb(ctx, dst_ptr, cap_u32, out_ptr) }
        });
        status_to_result(status)?;
        let len = out_len as usize;
        if len > dst_utf8.len() {
            self.ring.record(
                LEAF_CLIPBOARD,
                FfiFaultKind::BufferTooSmall,
                out_len,
                dst_utf8.len() as u32,
                now_ms,
            );
            return Err(FfiFaultKind::BufferTooSmall);
        }
        if dst_utf8[..len].contains(&0) {
            self.ring.record(
                LEAF_CLIPBOARD,
                FfiFaultKind::InvalidUtf8,
                out_len,
                0,
                now_ms,
            );
            return Err(FfiFaultKind::InvalidUtf8);
        }
        let Ok(text) = core::str::from_utf8(&dst_utf8[..len]) else {
            self.ring.record(
                LEAF_CLIPBOARD,
                FfiFaultKind::InvalidUtf8,
                out_len,
                0,
                now_ms,
            );
            return Err(FfiFaultKind::InvalidUtf8);
        };
        if text.chars().any(is_disallowed_clipboard_char) {
            self.ring.record(
                LEAF_CLIPBOARD,
                FfiFaultKind::InvalidUtf8,
                out_len,
                1,
                now_ms,
            );
            return Err(FfiFaultKind::InvalidUtf8);
        }
        self.ring.record_success(LEAF_CLIPBOARD);
        Ok(len)
    }
}
