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
static_assert(sizeof(srx_posture__PostureState_t) == 24u, "PostureState ABI size");

int main() {
    if (sn_shell_posture_verify() != 1u ||
        sn_shell_modals_verify() != 1u ||
        sn_shell_workbench_verify() != 1u ||
        sn_shell_gates_verify() != 1u) {
        std::fprintf(stderr, "C++23 pn_shell verify entry failed\n");
        return 1;
    }
    std::printf("OK wave3/pn_shell C++23 UBSan interop passed\n");
    return 0;
}
