#include <cstdint>
#include <cstdio>

#include "pn_render.h"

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
    srx_cache__TileCache32_t c = sn_cache__tile_cache_new(2u, 100u);
    c.used_bytes = UINT32_MAX;
    c.hits = UINT64_MAX;
    c.misses = UINT64_MAX;
    c.evictions = UINT64_MAX;
    if (sn_cache__tile_cache_insert(&c, 1u, 40u) == 0u || c.used_bytes != 40u ||
        sn_cache__tile_cache_get(&c, 1u) == 0u || c.hits != UINT64_MAX ||
        sn_cache__tile_cache_get(&c, 99u) != 0u || c.misses != UINT64_MAX ||
        sn_cache__tile_cache_insert(&c, 2u, 40u) == 0u ||
        sn_cache__tile_cache_insert(&c, 3u, 40u) == 0u || c.evictions != UINT64_MAX) {
        std::fprintf(stderr, "C++23 tile_cache saturation/forged check failed\n");
        return 1;
    }
    std::printf("OK wave3/pn_render C++23 UBSan interop passed\n");
    return 0;
}
