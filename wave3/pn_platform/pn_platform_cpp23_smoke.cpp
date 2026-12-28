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
    srx_recovery__GpuRecovery16_t r_skew = sn_recovery__recovery_new(1u);
    srx_recovery__HostCapsPod_t caps = {0u, 1u, 0u, 0u};
    (void)sn_recovery__recovery_on_device_lost(&r_skew, 500000u, caps);
    srx_recovery__RecoveryStepOut_t pruned = sn_recovery__recovery_on_device_lost(&r_skew, 10000u, caps);
    if (pruned.recent_resets != 1u || pruned.outcome != 0u) {
        std::fprintf(stderr, "C++23 recovery clock-regression prune failed\n");
        return 1;
    }
    srx_recovery__GpuRecovery16_t r_sat = sn_recovery__recovery_new(1u);
    r_sat.wal_flushes = UINT64_MAX;
    srx_recovery__RecoveryStepOut_t sat = sn_recovery__recovery_on_device_lost(&r_sat, 1000u, caps);
    if (sat.wal_flushes != UINT64_MAX) {
        std::fprintf(stderr, "C++23 recovery wal_flushes saturation failed\n");
        return 1;
    }
    std::printf("OK wave3/pn_platform C++23 UBSan interop passed\n");
    return 0;
}
