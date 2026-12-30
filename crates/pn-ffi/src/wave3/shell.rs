use super::*;

#[allow(unsafe_code)]
unsafe extern "C" {
    // wave3/pn_shell
    fn sn_gates__gate_suite_new(total_gates: u32) -> SrxGateSuiteState;
    fn sn_gates__gate_suite_record(
        st: *mut SrxGateSuiteState,
        gate_idx: u32,
        passed: u8,
        is_hard_fail: u8,
    ) -> u8;
    fn sn_gates__gate_suite_verdict(st: *const SrxGateSuiteState) -> SrxGateSuiteVerdict;

    fn sn_modals__shell_modals_new(width: u32, height: u32) -> SrxShellModalState;
    fn sn_modals__shell_modal_safety_bounds(width: u32, height: u32) -> SrxModalBoundsPod;
    fn sn_modals__shell_modal_palette_bounds(width: u32, height: u32) -> SrxModalBoundsPod;
    fn sn_modals__shell_modals_is_safety_active(st: *const SrxShellModalState) -> u8;
    fn sn_modals__shell_modals_clipboard_allowed(st: *const SrxShellModalState) -> u8;
    fn sn_modals__shell_modals_open_optical(
        st: *mut SrxShellModalState,
        ws_non_empty: u8,
        head_non_empty: u8,
        frame_count: u8,
        sig_verified: u8,
        is_airgap_local: u8,
    ) -> u8;
    fn sn_modals__shell_modals_dismiss_optical(st: *mut SrxShellModalState) -> u8;
    fn sn_modals__shell_modals_open_lane_b(st: *mut SrxShellModalState, hazards_stripped: u8)
    -> u8;
    fn sn_modals__shell_modals_resolve_lane_b(st: *mut SrxShellModalState, decision: u8) -> u8;
    fn sn_modals__shell_modals_open_proximity_pairing(
        st: *mut SrxShellModalState,
        is_airgap_local: u8,
        foreground_manual_only: u8,
    ) -> u8;
    fn sn_modals__shell_modals_open_receipt(st: *mut SrxShellModalState) -> u8;

    fn sn_posture__posture_new() -> SrxPostureState;
    fn sn_posture__posture_set_egress(st: *mut SrxPostureState, egress_state: u8) -> u8;
    fn sn_posture__posture_set_radio(st: *mut SrxPostureState, radio_active: u8) -> u8;
    fn sn_posture__posture_set_dtn(
        st: *mut SrxPostureState,
        hud: SrxDtnSpoolHudPod,
    ) -> SrxDtnSpoolHudPod;
    fn sn_posture__posture_badges(
        st: *const SrxPostureState,
        foreground_manual_only: u8,
    ) -> SrxPostureBadgeFlags;

    fn sn_workbench__workbench_new(width: u32, height: u32, workspace: u8) -> SrxWorkbenchState;
    fn sn_workbench__workbench_pane_rect(
        width: u32,
        height: u32,
        workspace: u8,
        pane: u8,
    ) -> SrxPaneRectPod;
    fn sn_workbench__workbench_mark_pane_dirty(wb: *mut SrxWorkbenchState, pane: u8) -> u8;
    fn sn_workbench__workbench_record_edit(wb: *mut SrxWorkbenchState, pane: u8) -> u64;
    fn sn_workbench__workbench_set_ime_preedit(wb: *mut SrxWorkbenchState, active: u8) -> u64;
    fn sn_workbench__workbench_morph_workspace(wb: *mut SrxWorkbenchState, next_ws: u8) -> u32;
    fn sn_workbench__workbench_cycle_focus(wb: *mut SrxWorkbenchState, forward: u8) -> u8;
    fn sn_workbench__workbench_step_frame(wb: *mut SrxWorkbenchState) -> SrxFrameStepOut;
    fn sn_workbench__workbench_settle(wb: *mut SrxWorkbenchState, max_ticks: u32) -> SrxSettleOut;

    fn sn_shell_posture_verify() -> u32;
    fn sn_shell_modals_verify() -> u32;
    fn sn_shell_workbench_verify() -> u32;
    fn sn_shell_gates_verify() -> u32;
}

pub fn gate_suite_new(total_gates: u32) -> SrxGateSuiteState {
    // SAFETY: Pure value constructor matching `pn_shell.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_gates__gate_suite_new(total_gates)
    }
}

pub fn gate_suite_record(
    st: &mut SrxGateSuiteState,
    gate_idx: u32,
    passed: bool,
    is_hard_fail: bool,
) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_gates__gate_suite_record(st, gate_idx, u8::from(passed), u8::from(is_hard_fail)) != 0
    }
}

pub fn gate_suite_verdict(st: &SrxGateSuiteState) -> SrxGateSuiteVerdict {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_gates__gate_suite_verdict(st)
    }
}

pub fn modals_new(width: u32, height: u32) -> SrxShellModalState {
    // SAFETY: Pure value constructor matching `pn_shell.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_modals__shell_modals_new(width, height)
    }
}

pub fn modal_safety_bounds(width: u32, height: u32) -> SrxModalBoundsPod {
    // SAFETY: Pure scalar function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_modals__shell_modal_safety_bounds(width, height)
    }
}

pub fn modal_palette_bounds(width: u32, height: u32) -> SrxModalBoundsPod {
    // SAFETY: Pure scalar function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_modals__shell_modal_palette_bounds(width, height)
    }
}

pub fn modals_is_safety_active(st: &SrxShellModalState) -> bool {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_modals__shell_modals_is_safety_active(st) != 0
    }
}

pub fn modals_clipboard_allowed(st: &SrxShellModalState) -> bool {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_modals__shell_modals_clipboard_allowed(st) != 0
    }
}

pub fn modals_open_optical(
    st: &mut SrxShellModalState,
    ws_non_empty: bool,
    head_non_empty: bool,
    frame_count: u8,
    sig_verified: bool,
    is_airgap_local: bool,
) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_modals__shell_modals_open_optical(
            st,
            u8::from(ws_non_empty),
            u8::from(head_non_empty),
            frame_count,
            u8::from(sig_verified),
            u8::from(is_airgap_local),
        ) != 0
    }
}

pub fn modals_dismiss_optical(st: &mut SrxShellModalState) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_modals__shell_modals_dismiss_optical(st) != 0
    }
}

pub fn modals_open_lane_b(st: &mut SrxShellModalState, hazards_stripped: bool) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_modals__shell_modals_open_lane_b(st, u8::from(hazards_stripped)) != 0
    }
}

pub fn modals_resolve_lane_b(st: &mut SrxShellModalState, decision: u8) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_modals__shell_modals_resolve_lane_b(st, decision) != 0
    }
}

pub fn modals_open_proximity_pairing(
    st: &mut SrxShellModalState,
    is_airgap_local: bool,
    foreground_manual_only: bool,
) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_modals__shell_modals_open_proximity_pairing(
            st,
            u8::from(is_airgap_local),
            u8::from(foreground_manual_only),
        ) != 0
    }
}

pub fn modals_open_receipt(st: &mut SrxShellModalState) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_modals__shell_modals_open_receipt(st) != 0
    }
}

pub fn posture_new() -> SrxPostureState {
    // SAFETY: Pure value constructor matching `pn_shell.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_posture__posture_new()
    }
}

pub fn posture_set_egress(st: &mut SrxPostureState, egress_state: u8) -> u8 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_posture__posture_set_egress(st, egress_state)
    }
}

pub fn posture_set_radio(st: &mut SrxPostureState, radio_active: bool) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_posture__posture_set_radio(st, u8::from(radio_active)) != 0
    }
}

pub fn posture_set_dtn(st: &mut SrxPostureState, hud: SrxDtnSpoolHudPod) -> SrxDtnSpoolHudPod {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_posture__posture_set_dtn(st, hud)
    }
}

pub fn posture_badges(st: &SrxPostureState, foreground_manual_only: bool) -> SrxPostureBadgeFlags {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_posture__posture_badges(st, u8::from(foreground_manual_only))
    }
}

pub fn workbench_new(width: u32, height: u32, workspace: u8) -> SrxWorkbenchState {
    // SAFETY: Pure value constructor matching `pn_shell.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_workbench__workbench_new(width, height, workspace)
    }
}

pub fn workbench_pane_rect(width: u32, height: u32, workspace: u8, pane: u8) -> SrxPaneRectPod {
    // SAFETY: Pure scalar function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_workbench__workbench_pane_rect(width, height, workspace, pane)
    }
}

pub fn workbench_mark_pane_dirty(wb: &mut SrxWorkbenchState, pane: u8) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_workbench__workbench_mark_pane_dirty(wb, pane) != 0
    }
}

pub fn workbench_record_edit(wb: &mut SrxWorkbenchState, pane: u8) -> u64 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_workbench__workbench_record_edit(wb, pane)
    }
}

pub fn workbench_set_ime_preedit(wb: &mut SrxWorkbenchState, active: bool) -> u64 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_workbench__workbench_set_ime_preedit(wb, u8::from(active))
    }
}

pub fn workbench_morph_workspace(wb: &mut SrxWorkbenchState, next_ws: u8) -> u32 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_workbench__workbench_morph_workspace(wb, next_ws)
    }
}

pub fn workbench_cycle_focus(wb: &mut SrxWorkbenchState, forward: bool) -> u8 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_workbench__workbench_cycle_focus(wb, u8::from(forward))
    }
}

pub fn workbench_step_frame(wb: &mut SrxWorkbenchState) -> SrxFrameStepOut {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_workbench__workbench_step_frame(wb)
    }
}

pub fn workbench_settle(wb: &mut SrxWorkbenchState, max_ticks: u32) -> SrxSettleOut {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_workbench__workbench_settle(wb, max_ticks)
    }
}

pub fn posture_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_shell_posture_verify()
    }
}

pub fn modals_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_shell_modals_verify()
    }
}

pub fn workbench_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_shell_workbench_verify()
    }
}

pub fn gates_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_shell_gates_verify()
    }
}
