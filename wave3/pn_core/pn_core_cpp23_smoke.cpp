#include <cstdint>
#include <cstdio>

#ifndef _Static_assert
#define _Static_assert static_assert
#endif
extern "C" {
#include "pn_core.h"
}
#undef _Static_assert

static_assert(sizeof(srx_text_fold__TextFoldOut_t) == 16u, "TextFoldOut ABI size");

int main() {
    if (sn_core_text_fold_verify() != 1u) {
        std::fprintf(stderr, "C++23 core_text_fold_verify failed\n");
        return 1;
    }
    const srx_text_fold__TextFoldOut_t out = sn_text_fold__text_fold_scalar(0xFB03u);
    if (out.len != 3u || out.c0 != 'f' || out.c1 != 'f' || out.c2 != 'i') {
        std::fprintf(stderr, "C++23 text_fold_scalar(0xFB03) mismatch\n");
        return 1;
    }
    std::printf("OK wave3/pn_core C++23 UBSan interop passed\n");
    return 0;
}
