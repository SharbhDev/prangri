use super::*;

#[allow(unsafe_code)]
unsafe extern "C" {
    // wave3/pn_web
    fn sn_camera__camera_new() -> SrxCameraGuard32;
    fn sn_camera__camera_stop_all(g: *mut SrxCameraGuard32) -> u32;
    fn sn_camera__camera_request_track(
        g: *mut SrxCameraGuard32,
        track_id: u64,
        user_clicked: u8,
        permission_granted: u8,
    ) -> u32;
    fn sn_camera__camera_active_count(g: *const SrxCameraGuard32) -> u32;
    fn sn_camera__camera_stopped_total(g: *const SrxCameraGuard32) -> u64;

    fn sn_dom__dom_new() -> SrxDomBridge256;
    fn sn_dom__dom_set_focus(d: *mut SrxDomBridge256, focused: u8) -> u8;
    fn sn_dom__dom_set_preedit(d: *mut SrxDomBridge256, active: u8) -> u8;
    fn sn_dom__dom_sync_selection(
        d: *mut SrxDomBridge256,
        x_px: i32,
        y_px: i32,
        height_px: u32,
        u16_a: u32,
        u16_b: u32,
    ) -> u32;
    fn sn_dom__dom_announce_live(d: *mut SrxDomBridge256, msg_len: u32) -> u64;
    fn sn_dom__dom_buf_clear(d: *mut SrxDomBridge256);
    fn sn_dom__dom_buf_push(d: *mut SrxDomBridge256, byte: u8) -> u8;
    fn sn_dom__dom_find_needle(
        d: *const SrxDomBridge256,
        needle: SrxArrU8_32,
        nlen: u32,
        max_matches: u32,
    ) -> SrxFindStats;

    fn sn_security__security_validate_origin(cross_origin_isolated: u8, web_crypto: u8) -> u32;
    fn sn_security__security_validate_pairing(
        age_secs: u64,
        replayed: u8,
        rate_limited: u8,
        slug: SrxArrU8_64,
        slug_len: u32,
    ) -> u32;
    fn sn_security__security_validate_relay(
        url: SrxArrU8_128,
        url_len: u32,
        airgap_local: u8,
        origin_allowed: u8,
    ) -> u32;
    fn sn_security__security_validate_no_inline_style(html: SrxArrU8_256, html_len: u32) -> u8;
    fn sn_security__security_check_bundle_budget(
        gzip_bytes: u32,
        has_wgpu: u8,
        has_naga: u8,
        has_fonts: u8,
    ) -> u8;
    fn sn_security__security_check_tv_slope(rss_start: u64, rss_end: u64, elapsed_hours: u32)
    -> u8;

    fn sn_web_camera_verify() -> u32;
    fn sn_web_dom_verify() -> u32;
    fn sn_web_security_verify() -> u32;
}

pub fn camera_new() -> SrxCameraGuard32 {
    // SAFETY: Pure value constructor matching `pn_web.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_camera__camera_new()
    }
}

pub fn camera_stop_all(g: &mut SrxCameraGuard32) -> u32 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_camera__camera_stop_all(g)
    }
}

pub fn camera_request_track(
    g: &mut SrxCameraGuard32,
    track_id: u64,
    user_clicked: bool,
    permission_granted: bool,
) -> u32 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_camera__camera_request_track(
            g,
            track_id,
            u8::from(user_clicked),
            u8::from(permission_granted),
        )
    }
}

pub fn camera_active_count(g: &SrxCameraGuard32) -> u32 {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_camera__camera_active_count(g)
    }
}

pub fn camera_stopped_total(g: &SrxCameraGuard32) -> u64 {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_camera__camera_stopped_total(g)
    }
}

pub fn dom_new() -> SrxDomBridge256 {
    // SAFETY: Pure value constructor matching `pn_web.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_dom__dom_new()
    }
}

pub fn dom_set_focus(d: &mut SrxDomBridge256, focused: bool) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_dom__dom_set_focus(d, u8::from(focused)) != 0
    }
}

pub fn dom_set_preedit(d: &mut SrxDomBridge256, active: bool) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_dom__dom_set_preedit(d, u8::from(active)) != 0
    }
}

pub fn dom_sync_selection(
    d: &mut SrxDomBridge256,
    x_px: i32,
    y_px: i32,
    height_px: u32,
    u16_a: u32,
    u16_b: u32,
) -> u32 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_dom__dom_sync_selection(d, x_px, y_px, height_px, u16_a, u16_b)
    }
}

pub fn dom_announce_live(d: &mut SrxDomBridge256, msg_len: u32) -> u64 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_dom__dom_announce_live(d, msg_len)
    }
}

pub fn dom_buf_clear(d: &mut SrxDomBridge256) {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_dom__dom_buf_clear(d);
    }
}

pub fn dom_buf_push(d: &mut SrxDomBridge256, byte: u8) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_dom__dom_buf_push(d, byte) != 0
    }
}

pub fn dom_find_needle(
    d: &SrxDomBridge256,
    needle: SrxArrU8_32,
    nlen: u32,
    max_matches: u32,
) -> SrxFindStats {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_dom__dom_find_needle(d, needle, nlen, max_matches)
    }
}

pub fn security_validate_origin(cross_origin_isolated: bool, web_crypto: bool) -> u32 {
    // SAFETY: Pure value function matching `pn_web.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_security__security_validate_origin(u8::from(cross_origin_isolated), u8::from(web_crypto))
    }
}

pub fn security_validate_pairing(
    age_secs: u64,
    replayed: bool,
    rate_limited: bool,
    slug: SrxArrU8_64,
    slug_len: u32,
) -> u32 {
    // SAFETY: Pure value function matching `pn_web.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_security__security_validate_pairing(
            age_secs,
            u8::from(replayed),
            u8::from(rate_limited),
            slug,
            slug_len,
        )
    }
}

pub fn security_validate_relay(
    url: SrxArrU8_128,
    url_len: u32,
    airgap_local: bool,
    origin_allowed: bool,
) -> u32 {
    // SAFETY: Pure value function matching `pn_web.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_security__security_validate_relay(
            url,
            url_len,
            u8::from(airgap_local),
            u8::from(origin_allowed),
        )
    }
}

pub fn security_validate_no_inline_style(html: SrxArrU8_256, html_len: u32) -> bool {
    // SAFETY: Pure value function matching `pn_web.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_security__security_validate_no_inline_style(html, html_len) != 0
    }
}

pub fn security_check_bundle_budget(
    gzip_bytes: u32,
    has_wgpu: bool,
    has_naga: bool,
    has_fonts: bool,
) -> bool {
    // SAFETY: Pure value function matching `pn_web.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_security__security_check_bundle_budget(
            gzip_bytes,
            u8::from(has_wgpu),
            u8::from(has_naga),
            u8::from(has_fonts),
        ) != 0
    }
}

pub fn security_check_tv_slope(rss_start: u64, rss_end: u64, elapsed_hours: u32) -> bool {
    // SAFETY: Pure value function matching `pn_web.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_security__security_check_tv_slope(rss_start, rss_end, elapsed_hours) != 0
    }
}

pub fn web_camera_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_web_camera_verify()
    }
}

pub fn web_dom_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_web_dom_verify()
    }
}

pub fn web_security_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_web_security_verify()
    }
}
