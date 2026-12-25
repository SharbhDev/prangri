/*
 * Wave 2 Prangri Web CSP, camera guard, IME caret, and ARIA parity harness (strict ISO C11).
 * Verifies wave2/web/web.sn generated C11 under -fsanitize=undefined
 * against the Rust bootstrap oracle (pn-web).
 */

#include "web.h"

#include <stdint.h>
#include <stdio.h>

_Static_assert(SRX_ABI_VERSION == 1u, "SRX_ABI_VERSION mismatch");
_Static_assert(sizeof(srx_BrowserCapsPod_t) == 4u, "BrowserCapsPod size");
_Static_assert(sizeof(srx_WebBundleMetricsPod_t) == 8u, "WebBundleMetricsPod size");
_Static_assert(sizeof(srx_CameraGuardState_t) == 12u, "CameraGuardState size");
_Static_assert(sizeof(srx_ImeCaretState_t) == 24u, "ImeCaretState size");
_Static_assert(sizeof(srx_AriaLiveState_t) == 16u, "AriaLiveState size");

static int check_origin_and_ticket_policies(void) {
    srx_BrowserCapsPod_t ok_caps = { 1u, 1u, 1u, 0u };
    srx_BrowserCapsPod_t no_iso = { 0u, 1u, 1u, 0u };
    srx_BrowserCapsPod_t no_crypto = { 1u, 0u, 1u, 0u };
    if (sn_web_validate_origin_isolation(ok_caps) != SRX_WEBERRORCODE_WEBOK
        || sn_web_validate_origin_isolation(no_iso) != SRX_WEBERRORCODE_WEBORIGINISOLATIONMISSING
        || sn_web_validate_origin_isolation(no_crypto) != SRX_WEBERRORCODE_WEBORIGINISOLATIONMISSING) {
        fprintf(stderr, "origin isolation policy mismatch\n");
        return 1;
    }

    if (sn_web_validate_pairing_ticket_meta(120u, 0u, 0u, 12u, 1u) != SRX_WEBERRORCODE_WEBOK
        || sn_web_validate_pairing_ticket_meta(121u, 0u, 0u, 12u, 1u) != SRX_WEBERRORCODE_WEBPAIRINGTICKETREJECTED
        || sn_web_validate_pairing_ticket_meta(10u, 1u, 0u, 12u, 1u) != SRX_WEBERRORCODE_WEBPAIRINGTICKETREJECTED
        || sn_web_validate_pairing_ticket_meta(10u, 0u, 1u, 12u, 1u) != SRX_WEBERRORCODE_WEBPAIRINGTICKETREJECTED
        || sn_web_validate_pairing_ticket_meta(10u, 0u, 0u, 0u, 1u) != SRX_WEBERRORCODE_WEBPAIRINGTICKETREJECTED
        || sn_web_validate_pairing_ticket_meta(10u, 0u, 0u, 65u, 1u) != SRX_WEBERRORCODE_WEBPAIRINGTICKETREJECTED
        || sn_web_validate_pairing_ticket_meta(10u, 0u, 0u, 8u, 0u) != SRX_WEBERRORCODE_WEBPAIRINGTICKETREJECTED) {
        fprintf(stderr, "pairing ticket policy mismatch\n");
        return 1;
    }

    if (sn_web_validate_relay_policy(0u, 1u, 0u) != SRX_WEBERRORCODE_WEBOK
        || sn_web_validate_relay_policy(1u, 1u, 0u) != SRX_WEBERRORCODE_WEBRELAYCONNECTBLOCKED
        || sn_web_validate_relay_policy(0u, 0u, 0u) != SRX_WEBERRORCODE_WEBRELAYCONNECTBLOCKED
        || sn_web_validate_relay_policy(0u, 1u, 1u) != SRX_WEBERRORCODE_WEBRELAYCONNECTBLOCKED) {
        fprintf(stderr, "relay policy mismatch\n");
        return 1;
    }
    return 0;
}

static int check_budgets(void) {
    srx_WebBundleMetricsPod_t ok = { 2097152u, 0u, 0u, 0u, 0u };
    srx_WebBundleMetricsPod_t over = { 2097153u, 0u, 0u, 0u, 0u };
    srx_WebBundleMetricsPod_t wgpu = { 1024u, 1u, 0u, 0u, 0u };
    srx_WebBundleMetricsPod_t naga = { 1024u, 0u, 1u, 0u, 0u };
    srx_WebBundleMetricsPod_t fonts = { 1024u, 0u, 0u, 1u, 0u };
    if (sn_web_check_w5_bundle_budget(ok) != 1u
        || sn_web_check_w5_bundle_budget(over) != 0u
        || sn_web_check_w5_bundle_budget(wgpu) != 0u
        || sn_web_check_w5_bundle_budget(naga) != 0u
        || sn_web_check_w5_bundle_budget(fonts) != 0u) {
        fprintf(stderr, "W5 bundle budget mismatch\n");
        return 1;
    }

    uint64_t cap = 120u * 1024u * 1024u;
    if (sn_web_check_tv_soak_slope(100u, 100u + cap, 72u) != 1u
        || sn_web_check_tv_soak_slope(100u, 101u + cap, 72u) != 0u
        || sn_web_check_tv_soak_slope(100u, 100u, 71u) != 0u
        || sn_web_check_tv_soak_slope(500u, 100u, 72u) != 1u) {
        fprintf(stderr, "TV soak slope check mismatch\n");
        return 1;
    }
    return 0;
}

static int check_camera_guard(void) {
    srx_CameraGuardState_t cam = sn_web_camera_init();
    srx_CameraRequestResult_t r1 = sn_web_camera_request_track(cam, 1u, 1u);
    if (r1.error_code != SRX_WEBERRORCODE_WEBOK || r1.state.active_tracks != 1u || r1.state.stopped_tracks != 0u) {
        fprintf(stderr, "camera grant mismatch\n");
        return 1;
    }
    srx_CameraRequestResult_t r2 = sn_web_camera_request_track(r1.state, 1u, 1u);
    if (r2.error_code != SRX_WEBERRORCODE_WEBOK || r2.state.active_tracks != 2u) {
        fprintf(stderr, "camera second grant mismatch\n");
        return 1;
    }
    srx_CameraRequestResult_t denied = sn_web_camera_request_track(r2.state, 1u, 0u);
    if (denied.error_code != SRX_WEBERRORCODE_WEBCAMERAACCESSABORTED
        || denied.state.active_tracks != 0u
        || denied.state.stopped_tracks != 2u) {
        fprintf(stderr, "camera deny teardown mismatch\n");
        return 1;
    }
    srx_CameraRequestResult_t noclick = sn_web_camera_request_track(r1.state, 0u, 1u);
    if (noclick.error_code != SRX_WEBERRORCODE_WEBCAMERAACCESSABORTED
        || noclick.state.active_tracks != 0u
        || noclick.state.stopped_tracks != 1u) {
        fprintf(stderr, "camera no-click teardown mismatch\n");
        return 1;
    }
    /* Regression: camera counters must saturate instead of wrapping U32 before U64 widening */
    srx_CameraGuardState_t sat_cam = { 4294967295u, 4294967290u, 1u, 0u, 0u };
    srx_CameraRequestResult_t sat_req = sn_web_camera_request_track(sat_cam, 1u, 1u);
    if (sat_req.error_code != SRX_WEBERRORCODE_WEBOK || sat_req.state.active_tracks != 4294967295u) {
        fprintf(stderr, "camera active_tracks wrapped instead of saturating\n");
        return 1;
    }
    srx_CameraGuardState_t sat_stopped = sn_web_camera_stop_all(sat_cam);
    if (sat_stopped.active_tracks != 0u || sat_stopped.stopped_tracks != 4294967295u) {
        fprintf(stderr, "camera stopped_tracks wrapped instead of saturating\n");
        return 1;
    }
    return 0;
}

static int check_ime_and_aria(void) {
    srx_ImeCaretState_t ime = sn_web_ime_init();
    ime = sn_web_ime_set_focus(ime, 1u);
    ime = sn_web_ime_set_preedit(ime, 1u);
    ime = sn_web_ime_sync_selection(ime, -12, 24, 16u, 9u, 3u);
    if (ime.x_px != -12 || ime.y_px != 24 || ime.height_px != 16u
        || ime.utf16_start != 3u || ime.utf16_end != 9u
        || ime.focused != 1u || ime.preedit_active != 1u) {
        fprintf(stderr, "IME caret normalization mismatch\n");
        return 1;
    }

    srx_AriaLiveState_t aria = sn_web_aria_init();
    aria = sn_web_aria_announce(aria);
    aria = sn_web_aria_announce(aria);
    if (aria.seq != 2u || aria.announcements != 2u) {
        fprintf(stderr, "ARIA monotonic counter mismatch\n");
        return 1;
    }
    return 0;
}

int main(void) {
    if (check_origin_and_ticket_policies() != 0) { return 1; }
    if (check_budgets() != 0) { return 1; }
    if (check_camera_guard() != 0) { return 1; }
    if (check_ime_and_aria() != 0) { return 1; }
    printf("OK wave2/web C11 UBSan parity passed\n");
    return 0;
}
