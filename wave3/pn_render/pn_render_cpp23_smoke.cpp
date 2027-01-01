#include <cstdint>
#include <cstdio>

#include "pn_render.h"

static_assert(sizeof(srx_cache__TileCache32_t) == 424u, "TileCache32 ABI size");
static_assert(sizeof(srx_failover__WebGpuFailoverState_t) == 32u, "WebGpuFailoverState ABI size");
static_assert(sizeof(srx_pacer__FramePacerState_t) == 16u, "FramePacerState ABI size");
static_assert(sizeof(srx_pacer__NativeFramePacerState_t) == 16u, "NativeFramePacerState ABI size");
static_assert(sizeof(srx_sdf__SdfRectPod_t) == 16u, "SdfRectPod ABI size");
static_assert(sizeof(srx_sdf__SdfInsetOut_t) == 20u, "SdfInsetOut ABI size");
static_assert(sizeof(srx_sdf__SdfBlendOut_t) == 8u, "SdfBlendOut ABI size");
static_assert(sizeof(srx_glyph_atlas__GlyphPageShelf_t) == 24u, "GlyphPageShelf ABI size");
static_assert(sizeof(srx_glyph_atlas__GlyphShelfAllocOut_t) == 8u, "GlyphShelfAllocOut ABI size");
static_assert(sizeof(srx_glyph_atlas__GlyphAtlasPlanOut_t) == 16u, "GlyphAtlasPlanOut ABI size");
static_assert(sizeof(srx_glyph_atlas__GlyphAtlasState_t) == 120u, "GlyphAtlasState ABI size");
static_assert(sizeof(srx_optical__OpticalScissorOut_t) == 20u, "OpticalScissorOut ABI size");
static_assert(sizeof(srx_optical__OpticalFootprintOut_t) == 32u, "OpticalFootprintOut ABI size");
static_assert(sizeof(srx_optical__OpticalPipelineState_t) == 120u, "OpticalPipelineState ABI size");
static_assert(sizeof(srx_optical__OpticalPassPlanOut_t) == 56u, "OpticalPassPlanOut ABI size");

int main() {
    if (sn_render_pacer_verify() != 1u ||
        sn_render_native_pacer_verify() != 1u ||
        sn_render_failover_verify() != 1u ||
        sn_render_tile_cache_verify() != 1u ||
        sn_render_sdf_verify() != 1u ||
        sn_render_glyph_atlas_verify() != 1u ||
        sn_render_optical_verify() != 1u) {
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
    srx_sdf__SdfRectPod_t sdf_panel{0, 0, 3840u, 2160u};
    srx_sdf__SdfBlendOut_t sdf_px = sn_sdf__sdf_blend_fill_and_border_pixel(
        0u, 0u, 0u, 255u, 10, 10, srx_sdf__SdfRectPod_t{2, 2, 20u, 20u},
        0u, 0x800000FFu, 2u, 0xFFFF0000u, 255u, 1u);
    if (sn_sdf__sdf_rounded_rect_q8(1920, 1080, sdf_panel, 192u) >= 0 ||
        sdf_px.painted != 1u || sdf_px.b != 128u || sdf_px.a != 255u) {
        std::fprintf(stderr, "C++23 sdf check failed\n");
        return 1;
    }
    srx_glyph_atlas__GlyphAtlasState_t ga = sn_glyph_atlas__glyph_atlas_new(4u);
    srx_glyph_atlas__GlyphAtlasPlanOut_t ga_pin =
        sn_glyph_atlas__glyph_atlas_plan_insert(&ga, 65u, 8u, 16u, 128u, 0u, 0u, 255u, 0u);
    if (ga_pin.status != 0u || ga_pin.page != 0u || ga_pin.pinned != 1u ||
        sn_glyph_atlas__glyph_atlas_allocated_bytes(&ga) != 262144u) {
        std::fprintf(stderr, "C++23 glyph_atlas check failed\n");
        return 1;
    }
    std::printf("OK wave3/pn_render C++23 UBSan interop passed\n");
    return 0;
}
