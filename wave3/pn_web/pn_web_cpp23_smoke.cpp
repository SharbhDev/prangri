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
    std::printf("OK wave3/pn_web C++23 UBSan interop passed\n");
    return 0;
}
