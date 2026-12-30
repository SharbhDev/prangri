#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxGateSuiteState {
    pub recorded_mask: u32,
    pub passed_mask: u32,
    pub hard_fail_mask: u32,
    pub total_gates: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxGateSuiteVerdict {
    pub total_gates: u32,
    pub passed_count: u32,
    pub failed_count: u32,
    pub tier0_pass: u8,
    pub hard_fail_breached: u8,
    pub all_passed: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxModalBoundsPod {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxShellModalState {
    pub width: u32,
    pub height: u32,
    pub active_safety_mask: u8,
    pub palette_open: u8,
    pub lane_b_active: u8,
    pub lane_b_hazards_stripped: u8,
    pub optical_active: u8,
    pub optical_frames: u8,
    pub optical_sig_verified: u8,
    pub optical_airgap_enforced: u8,
    pub receipt_pending: u8,
    pub pairing_pending: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxDtnSpoolHudPod {
    pub queued_bundles: u32,
    pub control_bundles: u32,
    pub bulk_bundles: u32,
    pub tombstones: u32,
    pub transport: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxPostureState {
    pub dtn: SrxDtnSpoolHudPod,
    pub egress_state: u8,
    pub radio_active: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxPostureBadgeFlags {
    pub show_airgap: u8,
    pub show_proximity: u8,
    pub show_dtn_hud: u8,
    pub pairing_allowed: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxPaneRectPod {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
    pub visible: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxWorkbenchState {
    pub buffer_rev: u64,
    pub frames_painted: u64,
    pub width: u32,
    pub height: u32,
    pub workspace: u8,
    pub focused: u8,
    pub dirty_rail: u8,
    pub dirty_editor: u8,
    pub dirty_diff: u8,
    pub dirty_term: u8,
    pub chrome_dirty: u8,
    pub overlay_dirty: u8,
    pub ime_preedit: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFrameStepOut {
    pub buffer_rev: u64,
    pub dirty_panes: u32,
    pub untouched_panes: u32,
    pub visible_panes: u32,
    pub painted: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSettleOut {
    pub frames_painted: u64,
    pub buffer_rev: u64,
    pub ticks_executed: u32,
    pub settled: u8,
}
