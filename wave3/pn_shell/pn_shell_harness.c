#include <stdint.h>
#include <stdio.h>
#include "pn_shell.h"

_Static_assert(sizeof(srx_workbench__SettleOut_t) == 24u, "SettleOut ABI size");

int main(void) {
    if (sn_shell_posture_verify() != 1u) {
        fprintf(stderr, "shell_posture_verify failed\n");
        return 1;
    }
    if (sn_shell_modals_verify() != 1u) {
        fprintf(stderr, "shell_modals_verify failed\n");
        return 1;
    }
    if (sn_shell_workbench_verify() != 1u) {
        fprintf(stderr, "shell_workbench_verify failed\n");
        return 1;
    }
    if (sn_shell_gates_verify() != 1u) {
        fprintf(stderr, "shell_gates_verify failed\n");
        return 1;
    }

    srx_posture__PostureState_t ps = sn_posture__posture_new();
    srx_posture__DtnSpoolHudPod_t dtn = {10u, 2u, 3u, 1u, 1u};
    srx_posture__DtnSpoolHudPod_t res = sn_posture__posture_set_dtn(&ps, dtn);
    if (res.transport != 0u || res.queued_bundles != 0u) {
        fprintf(stderr, "airgap DTN fail-closed check failed\n");
        return 1;
    }

    /* Regression: DTN u32 overflow and invalid transport/egress tags fail closed */
    (void)sn_posture__posture_set_egress(&ps, 1u);
    (void)sn_posture__posture_set_radio(&ps, 1u);
    srx_posture__DtnSpoolHudPod_t dtn_ovf = {UINT32_MAX, UINT32_MAX, 1u, 3u, 1u};
    srx_posture__DtnSpoolHudPod_t ovf_res = sn_posture__posture_set_dtn(&ps, dtn_ovf);
    if (ovf_res.transport != 0u || ovf_res.queued_bundles != 0u ||
        ovf_res.control_bundles != 0u || ovf_res.bulk_bundles != 0u || ovf_res.tombstones != 0u) {
        fprintf(stderr, "DTN overflow did not fail closed\n");
        return 1;
    }
    srx_posture__DtnSpoolHudPod_t dtn_bad_tx = {5u, 2u, 3u, 0u, 99u};
    if (sn_posture__posture_set_dtn(&ps, dtn_bad_tx).transport != 0u) {
        fprintf(stderr, "DTN invalid transport did not fail closed\n");
        return 1;
    }
    srx_posture__DtnSpoolHudPod_t dtn_max = {1u, UINT32_MAX - 5u, 5u, 0u, 2u};
    srx_posture__DtnSpoolHudPod_t max_res = sn_posture__posture_set_dtn(&ps, dtn_max);
    if (max_res.transport != 2u || max_res.queued_bundles != UINT32_MAX) {
        fprintf(stderr, "DTN exact UINT32_MAX boundary mismatch\n");
        return 1;
    }
    if (sn_posture__posture_set_egress(&ps, 99u) != 0u || ps.radio_active != 0u || ps.dtn.transport != 0u) {
        fprintf(stderr, "invalid egress tag did not clamp to airgap\n");
        return 1;
    }

    srx_modals__ModalBoundsPod_t sb = sn_modals__shell_modal_safety_bounds(1280u, 720u);
    if (sb.w != 853u || sb.h != 360u || sb.x != 213 || sb.y != 180) {
        fprintf(stderr, "safety modal bounds mismatch\n");
        return 1;
    }

    srx_workbench__PaneRectPod_t ed = sn_workbench__workbench_pane_rect(1280u, 720u, 1u, 1u);
    if (ed.visible != 1u || ed.x != 256 || ed.y != 16 || ed.w != 512u || ed.h != 471u) {
        fprintf(stderr, "editor pane rect mismatch\n");
        return 1;
    }

    srx_gates__GateSuiteState_t gs = sn_gates__gate_suite_new(22u);
    for (uint32_t i = 0u; i < 22u; ++i) {
        (void)sn_gates__gate_suite_record(&gs, i, i != 2u, 0u);
    }
    srx_gates__GateSuiteVerdict_t v = sn_gates__gate_suite_verdict(&gs);
    if (v.all_passed != 0u || v.hard_fail_breached != 0u || v.failed_count != 1u) {
        fprintf(stderr, "gate suite non-hard-fail mismatch\n");
        return 1;
    }
    srx_gates__GateSuiteState_t forged = {0x7FFFFFFFu, 0x7FFFFFFFu, (1u << 31), 99u};
    srx_gates__GateSuiteVerdict_t fv = sn_gates__gate_suite_verdict(&forged);
    if (fv.total_gates != 31u || fv.passed_count != 31u || fv.failed_count != 0u ||
        fv.hard_fail_breached != 0u || fv.all_passed == 0u) {
        fprintf(stderr, "forged gate suite verdict mismatch\n");
        return 1;
    }

    /* Regression: large viewport dimensions must saturate pane x/y to INT32_MAX instead of wrapping */
    srx_workbench__PaneRectPod_t diff_big = sn_workbench__workbench_pane_rect(4000000000u, 3500000000u, 1u, 2u);
    srx_workbench__PaneRectPod_t term_big = sn_workbench__workbench_pane_rect(4000000000u, 3500000000u, 1u, 3u);
    if (diff_big.visible != 1u || diff_big.x != 2147483647 || term_big.visible != 1u || term_big.y != 2147483647) {
        fprintf(stderr, "workbench_pane_rect saturation regression: diff.x=%d term.y=%d\n", diff_big.x, term_big.y);
        return 1;
    }

    srx_workbench__WorkbenchState_t wb = sn_workbench__workbench_new(1280u, 720u, 1u);
    srx_workbench__SettleOut_t s0 = sn_workbench__workbench_settle(&wb, 0u);
    if (s0.settled != 0u || s0.ticks_executed != 0u || s0.frames_painted != 0u) {
        fprintf(stderr, "workbench_settle max_ticks=0 mismatch\n");
        return 1;
    }
    srx_workbench__SettleOut_t s2 = sn_workbench__workbench_settle(&wb, 2u);
    if (s2.settled != 0u || s2.ticks_executed != 2u || s2.frames_painted != 1u) {
        fprintf(stderr, "workbench_settle max_ticks=2 mismatch\n");
        return 1;
    }
    srx_workbench__SettleOut_t sc = sn_workbench__workbench_settle(&wb, 8u);
    if (sc.settled == 0u || sc.ticks_executed != 2u || sc.frames_painted != 1u) {
        fprintf(stderr, "workbench_settle clean mismatch\n");
        return 1;
    }
    srx_workbench__WorkbenchState_t wb_dirty = sn_workbench__workbench_new(1280u, 720u, 1u);
    srx_workbench__SettleOut_t sd = sn_workbench__workbench_settle(&wb_dirty, 8u);
    if (sd.settled == 0u || sd.ticks_executed != 3u || sd.frames_painted != 1u) {
        fprintf(stderr, "workbench_settle dirty mismatch\n");
        return 1;
    }

    printf("OK wave3/pn_shell C23 UBSan parity passed\n");
    return 0;
}
