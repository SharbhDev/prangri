#include <cstdint>
#include <cstdio>

#include "pn_shell.h"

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
    srx_posture__PostureState_t ps = sn_posture__posture_new();
    (void)sn_posture__posture_set_egress(&ps, 1u);
    (void)sn_posture__posture_set_radio(&ps, 1u);
    const srx_posture__DtnSpoolHudPod_t dtn_ovf = {UINT32_MAX, UINT32_MAX, 1u, 0u, 1u};
    const srx_posture__DtnSpoolHudPod_t ovf_res = sn_posture__posture_set_dtn(&ps, dtn_ovf);
    const srx_posture__DtnSpoolHudPod_t dtn_bad = {5u, 2u, 3u, 0u, 99u};
    const srx_posture__DtnSpoolHudPod_t bad_res = sn_posture__posture_set_dtn(&ps, dtn_bad);
    if (ovf_res.transport != 0u || ovf_res.queued_bundles != 0u || bad_res.transport != 0u) {
        std::fprintf(stderr, "C++23 DTN overflow/tag fail-closed mismatch\n");
        return 1;
    }
    const srx_gates__GateSuiteState_t forged = {0x7FFFFFFFu, 0x7FFFFFFFu, (1u << 31), 99u};
    const srx_gates__GateSuiteVerdict_t fv = sn_gates__gate_suite_verdict(&forged);
    if (fv.total_gates != 31u || fv.passed_count != 31u || fv.failed_count != 0u ||
        fv.hard_fail_breached != 0u || fv.all_passed == 0u) {
        std::fprintf(stderr, "C++23 forged gate suite verdict mismatch\n");
        return 1;
    }
    std::printf("OK wave3/pn_shell C++23 UBSan interop passed\n");
    return 0;
}
