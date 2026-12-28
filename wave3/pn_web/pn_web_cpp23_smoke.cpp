#include <cstdint>
#include <cstdio>

#ifndef _Static_assert
#define _Static_assert static_assert
#endif
extern "C" {
#include "pn_web.h"
}
#undef _Static_assert

static_assert(sizeof(srx_camera__CameraGuard32_t) == 280u, "CameraGuard32 ABI size");
static_assert(sizeof(srx_dom__DomBridge256_t) == 296u, "DomBridge256 ABI size");
static_assert(sizeof(srx_dom__FindStats_t) == 16u, "FindStats ABI size");

int main() {
    if (sn_web_camera_verify() != 1u ||
        sn_web_dom_verify() != 1u ||
        sn_web_security_verify() != 1u) {
        std::fprintf(stderr, "C++23 pn_web verify entry failed\n");
        return 1;
    }
    const uint8_t bad_relay[2] = {'#', '@'};
    for (uint8_t b : bad_relay) {
        srx_arr_u8_128_t u = {{0}};
        u.data[0] = 'h';
        u.data[1] = b;
        if (sn_security__security_validate_relay(u, 2u, 0u, 1u) != 3u) {
            std::fprintf(stderr, "C++23 security_validate_relay accepted 0x%02x\n", b);
            return 1;
        }
    }
    const char *bad_cmt = "<!-- don't --><div style=\"color:red\">x</div>";
    const char *ok_cmt = "<!-- don't --><div class=\"pn-sr-only\">ok</div>";
    srx_arr_u8_256_t hb = {{0}};
    srx_arr_u8_256_t ho = {{0}};
    uint32_t nb = 0u;
    uint32_t no = 0u;
    while (bad_cmt[nb] != '\0') {
        hb.data[nb] = static_cast<uint8_t>(bad_cmt[nb]);
        nb++;
    }
    while (ok_cmt[no] != '\0') {
        ho.data[no] = static_cast<uint8_t>(ok_cmt[no]);
        no++;
    }
    if (sn_security__security_validate_no_inline_style(hb, nb) != 0u ||
        sn_security__security_validate_no_inline_style(ho, no) == 0u) {
        std::fprintf(stderr, "C++23 security_validate_no_inline_style mismatch\n");
        return 1;
    }
    std::printf("OK wave3/pn_web C++23 UBSan interop passed\n");
    return 0;
}
