#include <cstdint>
#include <cstdio>

#ifndef _Static_assert
#define _Static_assert static_assert
#endif
extern "C" {
#include "pn_sbc.h"
}
#undef _Static_assert

static_assert(sizeof(srx_input__FocusRing8_t) == 40u, "FocusRing8 ABI size");
static_assert(sizeof(srx_input__AnsiBuf64_t) == 68u, "AnsiBuf64 ABI size");
static_assert(sizeof(srx_input__AnsiKeyList32_t) == 164u, "AnsiKeyList32 ABI size");

int main() {
    if (sn_sbc_color_verify() != 1u ||
        sn_sbc_grid_verify() != 1u ||
        sn_sbc_input_verify() != 1u ||
        sn_sbc_display_verify() != 1u) {
        std::fprintf(stderr, "C++23 pn_sbc verify entry failed\n");
        return 1;
    }
    std::printf("OK wave3/pn_sbc C++23 UBSan interop passed\n");
    return 0;
}
