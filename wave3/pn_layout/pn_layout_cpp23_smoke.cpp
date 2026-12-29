#include <cstdint>
#include <cstdio>

#include "pn_layout.h"

static_assert(sizeof(srx_text__Utf8Line256_t) == 260u, "Utf8Line256 ABI size");
static_assert(sizeof(srx_text__WrapSpans32_t) == 260u, "WrapSpans32 ABI size");
static_assert(sizeof(srx_heights__LineRange_t) == 8u, "LineRange ABI size");

int main() {
    if (sn_layout_ver_surf_36_text_verify() != 1u ||
        sn_layout_ver_surf_36_heights_verify() != 1u ||
        sn_layout_g12_flex_split_verify() != 1u) {
        std::fprintf(stderr, "C++23 pn_layout verify entry failed\n");
        return 1;
    }
    srx_heights__HeightIndex128_t sat = sn_heights__height_index_new();
    if (sn_heights__height_index_push(&sat, 2147483647u) == 0u ||
        sn_heights__height_index_push(&sat, 2147483647u) == 0u ||
        sn_heights__height_index_push(&sat, 1u) == 0u ||
        sn_heights__height_index_push(&sat, 100u) == 0u) {
        std::fprintf(stderr, "C++23 saturated height_index_push failed\n");
        return 1;
    }
    srx_heights__LineRange_t vr = sn_heights__height_index_visible_range(&sat, 0u, UINT32_MAX);
    if (vr.start != 0u || vr.end != 4u) {
        std::fprintf(stderr, "C++23 saturated height_index_visible_range failed\n");
        return 1;
    }
    const uint32_t cf_cps[9] = {
        0x0600u, 0x06DDu, 0x070Fu, 0x0890u, 0x08E2u, 0x180Bu, 0xFFF9u, 0x1BCA0u, 0x1D173u
    };
    for (uint32_t i = 0u; i < 9u; ++i) {
        if (sn_text__display_cell_width(cf_cps[i]) != 0u) {
            std::fprintf(stderr, "C++23 PN-ASSURE-03 Cf codepoint 0x%X not zero width\n", cf_cps[i]);
            return 1;
        }
    }
    srx_text__Utf8Line256_t cf_line = sn_text__line_new();
    const uint8_t cf_utf8[6] = {'a', 0xF0u, 0x9Bu, 0xB2u, 0xA0u, 'b'};
    for (uint32_t i = 0u; i < 6u; ++i) {
        (void)sn_text__line_push_byte(&cf_line, cf_utf8[i]);
    }
    if (sn_text__classify_line(&cf_line) != 1u) {
        std::fprintf(stderr, "C++23 PN-ASSURE-03 Cf line not ShapedComplex\n");
        return 1;
    }
    std::printf("OK wave3/pn_layout C++23 UBSan interop passed\n");
    return 0;
}
