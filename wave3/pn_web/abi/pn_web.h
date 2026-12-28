#ifndef SRX_ABI_PN_WEB_H
#define SRX_ABI_PN_WEB_H

#include <stddef.h>
#include <stdint.h>

#define SRX_ABI_VERSION 1u

typedef struct srx_slice {
    uint32_t arena_id;
    uint32_t offset;
    uint32_t len;
    uint32_t reserved;
} srx_slice_t;
_Static_assert(sizeof(srx_slice_t) == 16u, "srx_slice_t size");
_Static_assert(offsetof(srx_slice_t, offset) == 4u, "srx_slice_t offset");

typedef struct srx_arr_u64_32 {
    uint64_t data[32u];
} srx_arr_u64_32_t;
_Static_assert(sizeof(srx_arr_u64_32_t) == 256u, "srx_arr_u64_32_t size");

typedef struct srx_camera__CameraGuard32 {
    uint32_t active_count;
    uint64_t stopped_tracks;
    uint8_t explicit_user_click;
    srx_arr_u64_32_t tracks;
} srx_camera__CameraGuard32_t;
_Static_assert(sizeof(srx_camera__CameraGuard32_t) == 280u, "srx_camera__CameraGuard32_t size");
_Static_assert(offsetof(srx_camera__CameraGuard32_t, active_count) == 0u, "srx_camera__CameraGuard32_t.active_count");
_Static_assert(offsetof(srx_camera__CameraGuard32_t, stopped_tracks) == 8u, "srx_camera__CameraGuard32_t.stopped_tracks");
_Static_assert(offsetof(srx_camera__CameraGuard32_t, explicit_user_click) == 16u, "srx_camera__CameraGuard32_t.explicit_user_click");
_Static_assert(offsetof(srx_camera__CameraGuard32_t, tracks) == 24u, "srx_camera__CameraGuard32_t.tracks");

typedef struct srx_arr_u8_256 {
    uint8_t data[256u];
} srx_arr_u8_256_t;
_Static_assert(sizeof(srx_arr_u8_256_t) == 256u, "srx_arr_u8_256_t size");

typedef struct srx_dom__DomBridge256 {
    uint8_t focused;
    uint8_t preedit_active;
    int32_t caret_x_px;
    int32_t caret_y_px;
    uint32_t caret_h_px;
    uint32_t sel_u16_start;
    uint32_t sel_u16_end;
    uint64_t aria_seq;
    uint32_t last_aria_len;
    uint32_t buf_len;
    srx_arr_u8_256_t buf;
} srx_dom__DomBridge256_t;
_Static_assert(sizeof(srx_dom__DomBridge256_t) == 296u, "srx_dom__DomBridge256_t size");
_Static_assert(offsetof(srx_dom__DomBridge256_t, focused) == 0u, "srx_dom__DomBridge256_t.focused");
_Static_assert(offsetof(srx_dom__DomBridge256_t, preedit_active) == 1u, "srx_dom__DomBridge256_t.preedit_active");
_Static_assert(offsetof(srx_dom__DomBridge256_t, caret_x_px) == 4u, "srx_dom__DomBridge256_t.caret_x_px");
_Static_assert(offsetof(srx_dom__DomBridge256_t, caret_y_px) == 8u, "srx_dom__DomBridge256_t.caret_y_px");
_Static_assert(offsetof(srx_dom__DomBridge256_t, caret_h_px) == 12u, "srx_dom__DomBridge256_t.caret_h_px");
_Static_assert(offsetof(srx_dom__DomBridge256_t, sel_u16_start) == 16u, "srx_dom__DomBridge256_t.sel_u16_start");
_Static_assert(offsetof(srx_dom__DomBridge256_t, sel_u16_end) == 20u, "srx_dom__DomBridge256_t.sel_u16_end");
_Static_assert(offsetof(srx_dom__DomBridge256_t, aria_seq) == 24u, "srx_dom__DomBridge256_t.aria_seq");
_Static_assert(offsetof(srx_dom__DomBridge256_t, last_aria_len) == 32u, "srx_dom__DomBridge256_t.last_aria_len");
_Static_assert(offsetof(srx_dom__DomBridge256_t, buf_len) == 36u, "srx_dom__DomBridge256_t.buf_len");
_Static_assert(offsetof(srx_dom__DomBridge256_t, buf) == 40u, "srx_dom__DomBridge256_t.buf");

typedef struct srx_dom__FindStats {
    uint32_t count;
    uint32_t first_start;
    uint32_t first_end;
    uint8_t found;
} srx_dom__FindStats_t;
_Static_assert(sizeof(srx_dom__FindStats_t) == 16u, "srx_dom__FindStats_t size");
_Static_assert(offsetof(srx_dom__FindStats_t, count) == 0u, "srx_dom__FindStats_t.count");
_Static_assert(offsetof(srx_dom__FindStats_t, first_start) == 4u, "srx_dom__FindStats_t.first_start");
_Static_assert(offsetof(srx_dom__FindStats_t, first_end) == 8u, "srx_dom__FindStats_t.first_end");
_Static_assert(offsetof(srx_dom__FindStats_t, found) == 12u, "srx_dom__FindStats_t.found");

srx_camera__CameraGuard32_t sn_camera__camera_new(void);
uint32_t sn_camera__camera_stop_all(srx_camera__CameraGuard32_t * sn_v_g);
uint32_t sn_camera__camera_request_track(srx_camera__CameraGuard32_t * sn_v_g, uint64_t sn_v_track_id, uint8_t sn_v_user_clicked, uint8_t sn_v_permission_granted);
uint32_t sn_camera__camera_active_count(const srx_camera__CameraGuard32_t * sn_v_g);
uint64_t sn_camera__camera_stopped_total(const srx_camera__CameraGuard32_t * sn_v_g);
srx_dom__DomBridge256_t sn_dom__dom_new(void);
uint8_t sn_dom__dom_set_focus(srx_dom__DomBridge256_t * sn_v_d, uint8_t sn_v_focused);
uint8_t sn_dom__dom_set_preedit(srx_dom__DomBridge256_t * sn_v_d, uint8_t sn_v_active);
uint32_t sn_dom__dom_sync_selection(srx_dom__DomBridge256_t * sn_v_d, int32_t sn_v_x_px, int32_t sn_v_y_px, uint32_t sn_v_height_px, uint32_t sn_v_u16_a, uint32_t sn_v_u16_b);
uint64_t sn_dom__dom_announce_live(srx_dom__DomBridge256_t * sn_v_d, uint32_t sn_v_msg_len);
void sn_dom__dom_buf_clear(srx_dom__DomBridge256_t * sn_v_d);
uint8_t sn_dom__dom_buf_push(srx_dom__DomBridge256_t * sn_v_d, uint8_t sn_v_byte);
typedef struct srx_arr_u8_32 {
    uint8_t data[32u];
} srx_arr_u8_32_t;
_Static_assert(sizeof(srx_arr_u8_32_t) == 32u, "srx_arr_u8_32_t size");

srx_dom__FindStats_t sn_dom__dom_find_needle(const srx_dom__DomBridge256_t * sn_v_d, srx_arr_u8_32_t sn_v_needle, uint32_t sn_v_nlen, uint32_t sn_v_max_matches);
uint32_t sn_security__security_validate_origin(uint8_t sn_v_cross_origin_isolated, uint8_t sn_v_web_crypto);
typedef struct srx_arr_u8_64 {
    uint8_t data[64u];
} srx_arr_u8_64_t;
_Static_assert(sizeof(srx_arr_u8_64_t) == 64u, "srx_arr_u8_64_t size");

uint32_t sn_security__security_validate_pairing(uint64_t sn_v_age_secs, uint8_t sn_v_replayed, uint8_t sn_v_rate_limited, srx_arr_u8_64_t sn_v_slug, uint32_t sn_v_slug_len);
typedef struct srx_arr_u8_128 {
    uint8_t data[128u];
} srx_arr_u8_128_t;
_Static_assert(sizeof(srx_arr_u8_128_t) == 128u, "srx_arr_u8_128_t size");

uint32_t sn_security__security_validate_relay(srx_arr_u8_128_t sn_v_url, uint32_t sn_v_url_len, uint8_t sn_v_airgap_local, uint8_t sn_v_origin_allowed);
uint8_t sn_security__security_validate_no_inline_style(srx_arr_u8_256_t sn_v_html, uint32_t sn_v_html_len);
uint8_t sn_security__security_check_bundle_budget(uint32_t sn_v_gzip_bytes, uint8_t sn_v_has_wgpu, uint8_t sn_v_has_naga, uint8_t sn_v_has_fonts);
uint8_t sn_security__security_check_tv_slope(uint64_t sn_v_rss_start, uint64_t sn_v_rss_end, uint32_t sn_v_elapsed_hours);
uint32_t sn_web_camera_verify(void);
uint32_t sn_web_dom_verify(void);
uint32_t sn_web_security_verify(void);

#endif /* SRX_ABI_PN_WEB_H */
