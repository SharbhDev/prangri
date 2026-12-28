#include <cstdint>
#include <cstdio>

#ifndef _Static_assert
#define _Static_assert static_assert
#endif
extern "C" {
#include "pn_layout.h"
}
#undef _Static_assert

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
    std::printf("OK wave3/pn_layout C++23 UBSan interop passed\n");
    return 0;
}
