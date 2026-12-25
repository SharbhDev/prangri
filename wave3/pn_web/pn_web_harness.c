#include <stdio.h>
#include "pn_web.h"

int main(void) {
    if (sn_web_camera_verify() != 1u) {
        fprintf(stderr, "web_camera_verify failed\n");
        return 1;
    }
    if (sn_web_dom_verify() != 1u) {
        fprintf(stderr, "web_dom_verify failed\n");
        return 1;
    }
    if (sn_web_security_verify() != 1u) {
        fprintf(stderr, "web_security_verify failed\n");
        return 1;
    }

    srx_camera__CameraGuard32_t g = sn_camera__camera_new();
    if (sn_camera__camera_request_track(&g, 7u, 1u, 1u) != 0u ||
        sn_camera__camera_active_count(&g) != 1u ||
        sn_camera__camera_stop_all(&g) != 1u ||
        sn_camera__camera_stopped_total(&g) != 1u) {
        fprintf(stderr, "camera direct check failed\n");
        return 1;
    }

    srx_dom__DomBridge256_t d = sn_dom__dom_new();
    if (sn_dom__dom_sync_selection(&d, 4, 8, 16u, 9u, 3u) != 6u ||
        d.sel_u16_start != 3u || d.sel_u16_end != 9u ||
        sn_dom__dom_announce_live(&d, 4u) != 1u) {
        fprintf(stderr, "dom direct check failed\n");
        return 1;
    }

    /* Relay URL validator must reject CSP delimiters, quotes, angle brackets, and non-ASCII bytes. */
    const uint8_t bad_bytes[] = {',', '"', '\'', '<', '>', '\\', 0x80u, 0xE2u};
    for (uint32_t i = 0u; i < 8u; ++i) {
        srx_arr_u8_128_t u = {{0}};
        u.data[0] = 'h';
        u.data[1] = bad_bytes[i];
        if (sn_security__security_validate_relay(u, 2u, 0u, 1u) != 3u) {
            fprintf(stderr, "security_validate_relay accepted unsafe byte 0x%02x\n", bad_bytes[i]);
            return 1;
        }
    }

    printf("OK wave3/pn_web C11 UBSan parity passed\n");
    return 0;
}
