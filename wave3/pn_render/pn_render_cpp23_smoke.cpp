#include <cstdint>
#include <cstdio>

#ifndef _Static_assert
#define _Static_assert static_assert
#endif
extern "C" {
#include "pn_render.h"
}
#undef _Static_assert

static_assert(sizeof(srx_cache__TileCache32_t) == 424u, "TileCache32 ABI size");
static_assert(sizeof(srx_failover__WebGpuFailoverState_t) == 32u, "WebGpuFailoverState ABI size");
static_assert(sizeof(srx_pacer__FramePacerState_t) == 16u, "FramePacerState ABI size");
static_assert(sizeof(srx_pacer__NativeFramePacerState_t) == 16u, "NativeFramePacerState ABI size");

int main() {
    if (sn_render_pacer_verify() != 1u ||
        sn_render_native_pacer_verify() != 1u ||
        sn_render_failover_verify() != 1u ||
        sn_render_tile_cache_verify() != 1u) {
        std::fprintf(stderr, "C++23 pn_render verify entry failed\n");
        return 1;
    }
    std::printf("OK wave3/pn_render C++23 UBSan interop passed\n");
    return 0;
}
