#include <cstdint>
#include <cstdio>

#include "pn_platform.h"

static_assert(sizeof(srx_shm__ShmFrameHeader_t) == 32u, "ShmFrameHeader ABI size");
static_assert(sizeof(srx_shm__ShmReaderState_t) == 40u, "ShmReaderState ABI size");
static_assert(sizeof(srx_clipboard__ClipTextResult_t) == 264u, "ClipTextResult ABI size");

int main() {
    if (sn_platform_recovery_verify() != 1u ||
        sn_platform_shm_verify() != 1u ||
        sn_platform_clipboard_verify() != 1u ||
        sn_platform_keymap_verify() != 1u) {
        std::fprintf(stderr, "C++23 pn_platform verify entry failed\n");
        return 1;
    }
    std::printf("OK wave3/pn_platform C++23 UBSan interop passed\n");
    return 0;
}
