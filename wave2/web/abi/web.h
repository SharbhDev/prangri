#ifndef SRX_ABI_WEB_H
#define SRX_ABI_WEB_H

#include <stddef.h>
#include <stdint.h>

#define SRX_ABI_VERSION 1u

#ifndef SRX_STATIC_ASSERT
#if defined(__cplusplus) || (defined(__STDC_VERSION__) && __STDC_VERSION__ >= 202311L)
#define SRX_STATIC_ASSERT(cond, msg) static_assert(cond, msg)
#else
#define SRX_STATIC_ASSERT(cond, msg) _Static_assert(cond, msg)
#endif
#endif

#ifndef SRX_ZERO_INIT
#if defined(__cplusplus) || (defined(__STDC_VERSION__) && __STDC_VERSION__ >= 202311L)
#define SRX_ZERO_INIT {}
#else
#define SRX_ZERO_INIT {0}
#endif
#endif

#ifndef SRX_SLICE_LIT
#ifdef __cplusplus
#define SRX_SLICE_LIT(len_u) srx_slice_t{0u, 0u, (len_u), 0u}
#else
#define SRX_SLICE_LIT(len_u) (srx_slice_t){0u, 0u, (len_u), 0u}
#endif
#endif

#ifdef __cplusplus
extern "C" {
#endif

#ifndef SRX_SLICE_T_DEFINED
#define SRX_SLICE_T_DEFINED
typedef struct srx_slice {
    uint32_t arena_id;
    uint32_t offset;
    uint32_t len;
    uint32_t reserved;
} srx_slice_t;
SRX_STATIC_ASSERT(sizeof(srx_slice_t) == 16u, "srx_slice_t size");
SRX_STATIC_ASSERT(offsetof(srx_slice_t, offset) == 4u, "srx_slice_t offset");
#endif

enum srx_WebErrorCode {
    SRX_WEBERRORCODE_WEBOK = 0u,
    SRX_WEBERRORCODE_WEBORIGINISOLATIONMISSING = 1u,
    SRX_WEBERRORCODE_WEBPAIRINGTICKETREJECTED = 2u,
    SRX_WEBERRORCODE_WEBRELAYCONNECTBLOCKED = 3u,
    SRX_WEBERRORCODE_WEBINNERE2EEFAILED = 4u,
    SRX_WEBERRORCODE_WEBCAMERAACCESSABORTED = 5u
};

typedef struct srx_BrowserCapsPod {
    uint8_t cross_origin_isolated;
    uint8_t web_crypto;
    uint8_t has_navigator_gpu;
    uint8_t airgap_local;
} srx_BrowserCapsPod_t;
SRX_STATIC_ASSERT(sizeof(srx_BrowserCapsPod_t) == 4u, "srx_BrowserCapsPod_t size");
SRX_STATIC_ASSERT(offsetof(srx_BrowserCapsPod_t, cross_origin_isolated) == 0u, "srx_BrowserCapsPod_t.cross_origin_isolated");
SRX_STATIC_ASSERT(offsetof(srx_BrowserCapsPod_t, web_crypto) == 1u, "srx_BrowserCapsPod_t.web_crypto");
SRX_STATIC_ASSERT(offsetof(srx_BrowserCapsPod_t, has_navigator_gpu) == 2u, "srx_BrowserCapsPod_t.has_navigator_gpu");
SRX_STATIC_ASSERT(offsetof(srx_BrowserCapsPod_t, airgap_local) == 3u, "srx_BrowserCapsPod_t.airgap_local");

typedef struct srx_WebBundleMetricsPod {
    uint32_t gzip_bytes;
    uint8_t contains_wgpu;
    uint8_t contains_naga;
    uint8_t contains_font_binaries;
    uint8_t pad0;
} srx_WebBundleMetricsPod_t;
SRX_STATIC_ASSERT(sizeof(srx_WebBundleMetricsPod_t) == 8u, "srx_WebBundleMetricsPod_t size");
SRX_STATIC_ASSERT(offsetof(srx_WebBundleMetricsPod_t, gzip_bytes) == 0u, "srx_WebBundleMetricsPod_t.gzip_bytes");
SRX_STATIC_ASSERT(offsetof(srx_WebBundleMetricsPod_t, contains_wgpu) == 4u, "srx_WebBundleMetricsPod_t.contains_wgpu");
SRX_STATIC_ASSERT(offsetof(srx_WebBundleMetricsPod_t, contains_naga) == 5u, "srx_WebBundleMetricsPod_t.contains_naga");
SRX_STATIC_ASSERT(offsetof(srx_WebBundleMetricsPod_t, contains_font_binaries) == 6u, "srx_WebBundleMetricsPod_t.contains_font_binaries");
SRX_STATIC_ASSERT(offsetof(srx_WebBundleMetricsPod_t, pad0) == 7u, "srx_WebBundleMetricsPod_t.pad0");

typedef struct srx_CameraGuardState {
    uint32_t active_tracks;
    uint32_t stopped_tracks;
    uint8_t explicit_user_click;
    uint8_t pad0;
    uint16_t pad1;
} srx_CameraGuardState_t;
SRX_STATIC_ASSERT(sizeof(srx_CameraGuardState_t) == 12u, "srx_CameraGuardState_t size");
SRX_STATIC_ASSERT(offsetof(srx_CameraGuardState_t, active_tracks) == 0u, "srx_CameraGuardState_t.active_tracks");
SRX_STATIC_ASSERT(offsetof(srx_CameraGuardState_t, stopped_tracks) == 4u, "srx_CameraGuardState_t.stopped_tracks");
SRX_STATIC_ASSERT(offsetof(srx_CameraGuardState_t, explicit_user_click) == 8u, "srx_CameraGuardState_t.explicit_user_click");
SRX_STATIC_ASSERT(offsetof(srx_CameraGuardState_t, pad0) == 9u, "srx_CameraGuardState_t.pad0");
SRX_STATIC_ASSERT(offsetof(srx_CameraGuardState_t, pad1) == 10u, "srx_CameraGuardState_t.pad1");

typedef struct srx_CameraRequestResult {
    srx_CameraGuardState_t state;
    uint32_t error_code;
    uint32_t pad0;
} srx_CameraRequestResult_t;
SRX_STATIC_ASSERT(sizeof(srx_CameraRequestResult_t) == 20u, "srx_CameraRequestResult_t size");
SRX_STATIC_ASSERT(offsetof(srx_CameraRequestResult_t, state) == 0u, "srx_CameraRequestResult_t.state");
SRX_STATIC_ASSERT(offsetof(srx_CameraRequestResult_t, error_code) == 12u, "srx_CameraRequestResult_t.error_code");
SRX_STATIC_ASSERT(offsetof(srx_CameraRequestResult_t, pad0) == 16u, "srx_CameraRequestResult_t.pad0");

typedef struct srx_ImeCaretState {
    int32_t x_px;
    int32_t y_px;
    uint32_t height_px;
    uint32_t utf16_start;
    uint32_t utf16_end;
    uint8_t focused;
    uint8_t preedit_active;
    uint16_t pad0;
} srx_ImeCaretState_t;
SRX_STATIC_ASSERT(sizeof(srx_ImeCaretState_t) == 24u, "srx_ImeCaretState_t size");
SRX_STATIC_ASSERT(offsetof(srx_ImeCaretState_t, x_px) == 0u, "srx_ImeCaretState_t.x_px");
SRX_STATIC_ASSERT(offsetof(srx_ImeCaretState_t, y_px) == 4u, "srx_ImeCaretState_t.y_px");
SRX_STATIC_ASSERT(offsetof(srx_ImeCaretState_t, height_px) == 8u, "srx_ImeCaretState_t.height_px");
SRX_STATIC_ASSERT(offsetof(srx_ImeCaretState_t, utf16_start) == 12u, "srx_ImeCaretState_t.utf16_start");
SRX_STATIC_ASSERT(offsetof(srx_ImeCaretState_t, utf16_end) == 16u, "srx_ImeCaretState_t.utf16_end");
SRX_STATIC_ASSERT(offsetof(srx_ImeCaretState_t, focused) == 20u, "srx_ImeCaretState_t.focused");
SRX_STATIC_ASSERT(offsetof(srx_ImeCaretState_t, preedit_active) == 21u, "srx_ImeCaretState_t.preedit_active");
SRX_STATIC_ASSERT(offsetof(srx_ImeCaretState_t, pad0) == 22u, "srx_ImeCaretState_t.pad0");

typedef struct srx_AriaLiveState {
    uint64_t seq;
    uint64_t announcements;
} srx_AriaLiveState_t;
SRX_STATIC_ASSERT(sizeof(srx_AriaLiveState_t) == 16u, "srx_AriaLiveState_t size");
SRX_STATIC_ASSERT(offsetof(srx_AriaLiveState_t, seq) == 0u, "srx_AriaLiveState_t.seq");
SRX_STATIC_ASSERT(offsetof(srx_AriaLiveState_t, announcements) == 8u, "srx_AriaLiveState_t.announcements");

uint32_t sn_web_validate_origin_isolation(srx_BrowserCapsPod_t sn_v_caps);
uint32_t sn_web_validate_pairing_ticket_meta(uint64_t sn_v_age_secs, uint8_t sn_v_replayed, uint8_t sn_v_rate_limited, uint32_t sn_v_slug_len, uint8_t sn_v_slug_chars_ok);
uint32_t sn_web_validate_relay_policy(uint8_t sn_v_airgap_local, uint8_t sn_v_origin_allowed, uint8_t sn_v_has_forbidden_chars);
uint8_t sn_web_check_w5_bundle_budget(srx_WebBundleMetricsPod_t sn_v_metrics);
uint8_t sn_web_check_tv_soak_slope(uint64_t sn_v_rss_start_bytes, uint64_t sn_v_rss_end_bytes, uint32_t sn_v_elapsed_hours);
srx_CameraGuardState_t sn_web_camera_init(void);
srx_CameraGuardState_t sn_web_camera_stop_all(srx_CameraGuardState_t sn_v_state);
srx_CameraRequestResult_t sn_web_camera_request_track(srx_CameraGuardState_t sn_v_state, uint8_t sn_v_user_clicked, uint8_t sn_v_permission_granted);
srx_ImeCaretState_t sn_web_ime_init(void);
srx_ImeCaretState_t sn_web_ime_sync_selection(srx_ImeCaretState_t sn_v_state, int32_t sn_v_x_px, int32_t sn_v_y_px, uint32_t sn_v_height_px, uint32_t sn_v_utf16_a, uint32_t sn_v_utf16_b);
srx_ImeCaretState_t sn_web_ime_set_focus(srx_ImeCaretState_t sn_v_state, uint8_t sn_v_focused);
srx_ImeCaretState_t sn_web_ime_set_preedit(srx_ImeCaretState_t sn_v_state, uint8_t sn_v_active);
srx_AriaLiveState_t sn_web_aria_init(void);
srx_AriaLiveState_t sn_web_aria_announce(srx_AriaLiveState_t sn_v_state);

#ifdef __cplusplus
}
#endif

#endif /* SRX_ABI_WEB_H */
