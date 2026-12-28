#include <cstdint>
#include <cstdio>

#ifndef _Static_assert
#define _Static_assert static_assert
#endif
extern "C" {
#include "pn_seam.h"
}
#undef _Static_assert

static_assert(sizeof(srx_intent__IntentRing256_t) == 2096u, "IntentRing256 ABI size");

int main() {
    if (sn_seam_g11_ring_fifo_verify() != 1u ||
        sn_seam_slab_rw_verify() != 1u ||
        sn_seam_w4_morph_50_verify() != 1u) {
        std::fprintf(stderr, "C++23 pn_seam verify entry failed\n");
        return 1;
    }
    std::printf("OK wave3/pn_seam C++23 UBSan interop passed\n");
    return 0;
}
