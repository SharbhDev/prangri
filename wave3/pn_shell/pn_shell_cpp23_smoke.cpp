#include <cstdint>
#include <cstdio>

#ifndef _Static_assert
#define _Static_assert static_assert
#endif
extern "C" {
#include "pn_shell.h"
}
#undef _Static_assert

static_assert(sizeof(srx_workbench__WorkbenchState_t) == 40u, "WorkbenchState ABI size");
static_assert(sizeof(srx_workbench__FrameStepOut_t) == 24u, "FrameStepOut ABI size");
static_assert(sizeof(srx_workbench__SettleOut_t) == 24u, "SettleOut ABI size");
static_assert(sizeof(srx_posture__PostureState_t) == 24u, "PostureState ABI size");

int main() {
    if (sn_shell_posture_verify() != 1u ||
        sn_shell_modals_verify() != 1u ||
        sn_shell_workbench_verify() != 1u ||
        sn_shell_gates_verify() != 1u) {
        std::fprintf(stderr, "C++23 pn_shell verify entry failed\n");
        return 1;
    }
    srx_workbench__WorkbenchState_t wb = sn_workbench__workbench_new(1280u, 720u, 1u);
    const srx_workbench__SettleOut_t s0 = sn_workbench__workbench_settle(&wb, 0u);
    const srx_workbench__SettleOut_t sd = sn_workbench__workbench_settle(&wb, 8u);
    const srx_workbench__SettleOut_t sc = sn_workbench__workbench_settle(&wb, 8u);
    if (s0.settled != 0u || s0.ticks_executed != 0u ||
        sd.settled == 0u || sd.ticks_executed != 3u || sd.frames_painted != 1u ||
        sc.settled == 0u || sc.ticks_executed != 2u || sc.frames_painted != 1u) {
        std::fprintf(stderr, "C++23 workbench_settle mismatch\n");
        return 1;
    }
    std::printf("OK wave3/pn_shell C++23 UBSan interop passed\n");
    return 0;
}
