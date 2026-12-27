//! Zero-`wgpu`, zero-`naga` `wasm32` `WebSurfaceHost` bundle and failover probe.

use std::sync::Mutex;

use pn_core::{DisplayOp, Rect, RenderBand, SrxDisplayList, WebRenderBackend};
use pn_layout::ByteOffset;
use pn_sbc::{GLYPH_HEIGHT, GLYPH_WIDTH, RiskTier, SbcThemeId};
use pn_web::{
    ASCII_GLYPH_ROM_BYTES, BrowserCapabilities, CameraGuard, CaretOverlayRect, DOCUMENT_COEP,
    DOCUMENT_COOP, DOCUMENT_CSP, DOCUMENT_XFO, FONT_ATLAS_HEIGHT_PX, FONT_ATLAS_WIDTH_PX,
    GLYPH_GRID_WGSL, OpticalQrFrameCollector, WebErrorCode, WebHostError, WebSessionState,
    WebSurfaceHost, document_headers, render_dtn_spool_hud_html, unpack_ascii_atlas_r8unorm,
    validate_optical_frontier_qr_frame, validate_relay_dial, validate_wgsl_static_contract,
    virtualized_find, worker_csp,
};
use pn_widgets::SafetyCapsuleCard;

const SCRATCH_CAP: usize = 4096;

static HOST: Mutex<Option<WebSurfaceHost>> = Mutex::new(None);
static SCRATCH: Mutex<[u8; SCRATCH_CAP]> = Mutex::new([0u8; SCRATCH_CAP]);

fn lock_host() -> std::sync::MutexGuard<'static, Option<WebSurfaceHost>> {
    match HOST.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    }
}

fn lock_scratch() -> std::sync::MutexGuard<'static, [u8; SCRATCH_CAP]> {
    match SCRATCH.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    }
}

/// Initializes the singleton `WebSurfaceHost` after checking origin isolation.
///
/// Returns `0` on success, `1` on security error, or `2` on render error.
// SAFETY: Exports a flat scalar-only C ABI symbol with zero pointer arguments.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn pn_web_init(
    width: u32,
    height: u32,
    has_gpu: u32,
    cross_origin_isolated: u32,
    web_crypto: u32,
    auth_hash: u64,
) -> u32 {
    let caps = BrowserCapabilities {
        cross_origin_isolated: cross_origin_isolated != 0,
        web_crypto: web_crypto != 0,
        has_navigator_gpu: has_gpu != 0,
        airgap_local: false,
    };
    let session = WebSessionState {
        auth_token_hash: auth_hash,
        manifest_id: 1,
        tv_mode: false,
    };
    lock_scratch().fill(0);
    match WebSurfaceHost::init(&caps, width, height, session, 0) {
        Ok(host) => {
            *lock_host() = Some(host);
            0
        }
        Err(WebHostError::Security(_)) => {
            *lock_host() = None;
            1
        }
        Err(WebHostError::Render(_)) => {
            *lock_host() = None;
            2
        }
    }
}

/// Returns active backend (`0` = `WebGpu`, `1` = `Canvas2dFallback`, `u32::MAX` = uninit).
// SAFETY: Exports a flat scalar-only C ABI symbol with zero pointer arguments.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn pn_web_backend() -> u32 {
    let guard = lock_host();
    match guard.as_ref().map(|h| h.failover().backend()) {
        Some(WebRenderBackend::WebGpu) => 0,
        Some(WebRenderBackend::Canvas2dFallback) => 1,
        None => u32::MAX,
    }
}

/// Returns recorded `GPUDevice.lost` count (`u32::MAX` if uninitialized).
// SAFETY: Exports a flat scalar-only C ABI symbol with zero pointer arguments.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn pn_web_losses() -> u32 {
    lock_host()
        .as_ref()
        .map_or(u32::MAX, |h| h.failover().losses())
}

/// Returns atlas rebuild count (`u32::MAX` if uninitialized).
// SAFETY: Exports a flat scalar-only C ABI symbol with zero pointer arguments.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn pn_web_atlas_rebuilds() -> u32 {
    lock_host()
        .as_ref()
        .map_or(u32::MAX, |h| h.failover().atlas_rebuilds())
}

/// Returns preserved session auth token hash (`0` if uninitialized).
// SAFETY: Exports a flat scalar-only C ABI symbol with zero pointer arguments.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn pn_web_session_hash() -> u64 {
    lock_host()
        .as_ref()
        .map_or(0, |h| h.session().auth_token_hash)
}

/// Injects a `GPUDevice.lost` event and returns the resulting backend tag.
// SAFETY: Exports a flat scalar-only C ABI symbol with zero pointer arguments.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn pn_web_inject_gpu_loss(now_ms: u64, recovery_ms: u64) -> u32 {
    let mut guard = lock_host();
    let Some(host) = guard.as_mut() else {
        return u32::MAX;
    };
    match host.inject_gpu_loss(now_ms, recovery_ms) {
        WebRenderBackend::WebGpu => 0,
        WebRenderBackend::Canvas2dFallback => 1,
    }
}

/// Submits a 3-band display list and returns instance bytes (`WebGpu`) or op count (`Canvas2D`).
// SAFETY: Exports a flat scalar-only C ABI symbol with zero pointer arguments.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn pn_web_submit_sample_frame() -> u32 {
    let mut guard = lock_host();
    let Some(host) = guard.as_mut() else {
        return 0;
    };
    let mut list = SrxDisplayList::new();
    let full = Rect::new(0, 0, 640, 360);
    if list
        .push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: full,
                color_argb: 0xFF05_1925,
                radius_px: 0,
                border_width_px: 0,
                border_argb: 0,
            },
        )
        .is_err()
    {
        return 0;
    }
    if list
        .push(
            RenderBand::GlyphGrid,
            DisplayOp::GlyphSlab {
                rect: Rect::new(8, 8, 320, GLYPH_HEIGHT as u32),
                cols: 40,
                rows: 1,
                cell_w: GLYPH_WIDTH as u16,
                cell_h: GLYPH_HEIGHT as u16,
                fg_argb: 0xFFEB_F3F9,
                bg_argb: 0xFF05_1925,
                glyph_offset: 0,
                glyph_len: 12,
            },
        )
        .is_err()
    {
        return 0;
    }
    let card = SafetyCapsuleCard::new(1, "Approve", "Write file", RiskTier::High, true);
    if card
        .paint(
            Rect::new(20, 20, 240, 80),
            SbcThemeId::PrangriDark,
            &mut list,
        )
        .is_err()
    {
        return 0;
    }
    match host.submit_display_list(&list, &[full]) {
        Ok(out) => match out.backend {
            WebRenderBackend::WebGpu => out.instance_bytes.len().min(u32::MAX as usize) as u32,
            WebRenderBackend::Canvas2dFallback => {
                out.canvas_ops_emitted.min(u32::MAX as usize) as u32
            }
        },
        Err(_) => 0,
    }
}

/// Returns the scratch buffer byte capacity (`4096`).
// SAFETY: Exports a flat scalar-only C ABI symbol with zero pointer arguments.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn pn_web_scratch_cap() -> u32 {
    SCRATCH_CAP as u32
}

/// Writes one byte into the scratch buffer (`1` on success, `0` if out of bounds).
// SAFETY: Exports a flat scalar-only C ABI symbol with zero pointer arguments.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn pn_web_scratch_write_byte(idx: u32, byte: u8) -> u32 {
    let mut scratch = lock_scratch();
    let Some(slot) = scratch.get_mut(idx as usize) else {
        return 0;
    };
    *slot = byte;
    1
}

/// Synchronizes hidden IME textarea UTF-16 selection from scratch buffer UTF-8 bytes.
///
/// Packs `(utf16_start << 32) | utf16_end`, or returns `u64::MAX` on error.
// SAFETY: Exports a flat scalar-only C ABI symbol with zero pointer arguments.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn pn_web_dom_sync_utf16(
    len: u32,
    byte_start: u32,
    byte_end: u32,
    caret_x: i32,
    caret_y: i32,
    caret_h: u32,
) -> u64 {
    let n = len as usize;
    if n > SCRATCH_CAP {
        return u64::MAX;
    }
    let scratch = lock_scratch();
    let Some(bytes) = scratch.get(..n) else {
        return u64::MAX;
    };
    let Ok(text) = core::str::from_utf8(bytes) else {
        return u64::MAX;
    };
    let mut guard = lock_host();
    let Some(host) = guard.as_mut() else {
        return u64::MAX;
    };
    let caret = CaretOverlayRect {
        x_px: caret_x,
        y_px: caret_y,
        height_px: caret_h,
    };
    let Some(state) = host.dom_mut().sync_caret_selection(
        text,
        ByteOffset(byte_start as usize),
        ByteOffset(byte_end as usize),
        caret,
    ) else {
        return u64::MAX;
    };
    let (Ok(start_u32), Ok(end_u32)) = (
        u32::try_from(state.selection_utf16_start.0),
        u32::try_from(state.selection_utf16_end.0),
    ) else {
        return u64::MAX;
    };
    (u64::from(start_u32) << 32) | u64::from(end_u32)
}

/// Emits a counter-keyed ARIA live announcement from scratch buffer UTF-8 bytes.
///
/// Returns the monotonic sequence number, or `0` on error.
// SAFETY: Exports a flat scalar-only C ABI symbol with zero pointer arguments.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn pn_web_dom_announce_aria(len: u32) -> u64 {
    let n = len as usize;
    if n > SCRATCH_CAP {
        return 0;
    }
    let scratch = lock_scratch();
    let Some(bytes) = scratch.get(..n) else {
        return 0;
    };
    let Ok(text) = core::str::from_utf8(bytes) else {
        return 0;
    };
    let mut guard = lock_host();
    let Some(host) = guard.as_mut() else {
        return 0;
    };
    host.dom_mut().announce_live(text).seq
}

/// Runs virtualized `Cmd+F` search over newline-delimited scratch buffer bytes.
///
/// Returns match count, or `u32::MAX` on invalid bounds or UTF-8.
// SAFETY: Exports a flat scalar-only C ABI symbol with zero pointer arguments.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn pn_web_virtualized_find(
    hay_len: u32,
    q_off: u32,
    q_len: u32,
    max_matches: u32,
) -> u32 {
    let h_len = hay_len as usize;
    let qo = q_off as usize;
    let ql = q_len as usize;
    let Some(q_end) = qo.checked_add(ql) else {
        return u32::MAX;
    };
    if h_len > SCRATCH_CAP || q_end > SCRATCH_CAP {
        return u32::MAX;
    }
    let scratch = lock_scratch();
    let (Some(hay_bytes), Some(q_bytes)) = (scratch.get(..h_len), scratch.get(qo..q_end)) else {
        return u32::MAX;
    };
    let (Ok(hay), Ok(query)) = (
        core::str::from_utf8(hay_bytes),
        core::str::from_utf8(q_bytes),
    ) else {
        return u32::MAX;
    };
    let lines: Vec<&str> = hay.split('\n').collect();
    virtualized_find(&lines, query, max_matches as usize)
        .len()
        .min(u32::MAX as usize) as u32
}

/// Verifies Document/Worker CSP headers, static WGSL contract, and camera teardown.
///
/// Returns `1` when all checks pass and `0` otherwise.
// SAFETY: Exports a flat scalar-only C ABI symbol with zero pointer arguments.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn pn_web_verify_contracts() -> u32 {
    let headers = document_headers();
    let headers_ok = headers[0] == ("Cross-Origin-Opener-Policy", DOCUMENT_COOP)
        && headers[1] == ("Cross-Origin-Embedder-Policy", DOCUMENT_COEP)
        && headers[2] == ("X-Frame-Options", DOCUMENT_XFO)
        && headers[3] == ("Content-Security-Policy", DOCUMENT_CSP);
    let csp_ok = worker_csp(&["https://relay.sharbh.dev"]).is_ok()
        && worker_csp(&["https://bad.example/*"]).is_err();
    let wgsl_ok = validate_wgsl_static_contract(GLYPH_GRID_WGSL);
    let mut cam = CameraGuard::new();
    let cam_ok = cam.request_track(1, true, true).is_ok()
        && cam.request_track(2, true, false) == Err(WebErrorCode::CameraAccessAborted)
        && cam.active_track_count() == 0
        && cam.stopped_tracks() == 1;
    if headers_ok && csp_ok && wgsl_ok && cam_ok {
        1
    } else {
        0
    }
}

/// Returns the pixel width of the unpacked `r8unorm` clean-room `8x16` font atlas (`128`).
// SAFETY: Exports a flat scalar-only C ABI symbol with zero pointer arguments.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn pn_web_atlas_width() -> u32 {
    FONT_ATLAS_WIDTH_PX
}

/// Returns the pixel height of the unpacked `r8unorm` clean-room `8x16` font atlas (`96`).
// SAFETY: Exports a flat scalar-only C ABI symbol with zero pointer arguments.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn pn_web_atlas_height() -> u32 {
    FONT_ATLAS_HEIGHT_PX
}

/// Returns the packed 1-bit monochrome ROM byte size (`1,536 B < 2 KiB`).
// SAFETY: Exports a flat scalar-only C ABI symbol with zero pointer arguments.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn pn_web_atlas_rom_bytes() -> u32 {
    ASCII_GLYPH_ROM_BYTES as u32
}

/// Unpacks the clean-room `r8unorm` `8x16` font atlas and returns its FNV-1a 64-bit digest.
///
/// Returns `0` if dimensions or ink coverage fail validation.
// SAFETY: Exports a flat scalar-only C ABI symbol with zero pointer arguments.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn pn_web_atlas_checksum_fnv1a64() -> u64 {
    let tex = unpack_ascii_atlas_r8unorm();
    let expected = (FONT_ATLAS_WIDTH_PX as usize).saturating_mul(FONT_ATLAS_HEIGHT_PX as usize);
    if tex.len() != expected || !tex.contains(&0xFF) || !tex.contains(&0x00) {
        return 0;
    }
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &b in &tex {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3u64);
    }
    hash
}

/// Verifies optical Base45 QR camera guard, collector ordering, DTN HUD air-gap, and relay dial.
///
/// Returns `1` when all checks pass and `0` otherwise.
// SAFETY: Exports a flat scalar-only C ABI symbol with zero pointer arguments.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "C" fn pn_web_verify_optical_qr_and_airgap(airgap_local: u32) -> u32 {
    let f1 = "SRX-FRONTIER-V1:1/2:ABCD12";
    let f2 = "SRX-FRONTIER-V1:2/2:EFGH52";
    let frame_ok = validate_optical_frontier_qr_frame(f1) == Ok((1, 2))
        && validate_optical_frontier_qr_frame("BAD:1/2:ZZ").is_err();

    let mut cam = CameraGuard::new();
    let mut collector = OpticalQrFrameCollector::new();
    let scan2_ok = cam.request_track(1, true, true).is_ok()
        && collector.ingest_scanned_frame(&mut cam, f2) == Ok((1, 2, false))
        && cam.active_track_count() == 0;
    let scan1_ok = cam.request_track(2, true, true).is_ok()
        && collector.ingest_scanned_frame(&mut cam, f1) == Ok((2, 2, true))
        && cam.active_track_count() == 0;
    let ordered_ok = matches!(
        collector.take_ordered_frames(),
        Ok(frames) if frames.len() == 2 && frames[0] == f1 && frames[1] == f2
    );

    let airgap = airgap_local != 0;
    let hud_ok = if airgap {
        render_dtn_spool_hud_html(true, true, Some("GATT"), 2, 1, 1, 0).is_empty()
    } else {
        !render_dtn_spool_hud_html(false, true, Some("GATT"), 2, 1, 1, 0).is_empty()
            && render_dtn_spool_hud_html(false, true, Some("<script>"), 2, 1, 1, 0).is_empty()
    };

    let allowlist = ["https://relay.sharbh.dev"];
    let dial_ok = if airgap {
        validate_relay_dial("https://relay.sharbh.dev", &allowlist, true).is_err()
    } else {
        validate_relay_dial("https://relay.sharbh.dev", &allowlist, false).is_ok()
            && validate_relay_dial("https://127.0.0.1", &allowlist, false).is_err()
            && validate_relay_dial("https://user:pass@relay.sharbh.dev", &allowlist, false).is_err()
            && validate_relay_dial("https://relay.sharbh.dev\\evil", &allowlist, false).is_err()
    };

    if frame_ok && scan2_ok && scan1_ok && ordered_ok && hud_ok && dial_ok {
        1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_reinit_clears_previous_host_and_zeroizes_scratch() {
        assert_eq!(pn_web_init(640, 360, 1, 1, 1, 0xABCD_EF01), 0);
        assert_eq!(pn_web_session_hash(), 0xABCD_EF01);
        assert_eq!(pn_web_scratch_write_byte(0, b'A'), 1);

        // Failed re-init (missing crossOriginIsolated) must clear prior host and scratch.
        assert_eq!(pn_web_init(640, 360, 1, 0, 1, 0x1111), 1);
        assert_eq!(pn_web_backend(), u32::MAX);
        assert_eq!(pn_web_session_hash(), 0);
        assert_eq!(lock_scratch()[0], 0);

        // Re-init with invalid render dimensions must also clear prior host.
        assert_eq!(pn_web_init(640, 360, 1, 1, 1, 0x2222), 0);
        assert_eq!(pn_web_scratch_write_byte(0, b'B'), 1);
        assert_eq!(pn_web_init(0, 360, 1, 1, 1, 0x3333), 2);
        assert_eq!(pn_web_backend(), u32::MAX);
        assert_eq!(pn_web_session_hash(), 0);
        assert_eq!(lock_scratch()[0], 0);
    }
}
