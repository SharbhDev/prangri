use super::*;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxC8Palette256 {
    pub len: u32,
    pub entries: SrxArrU32_256,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxRgb8Pod {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub pad: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxPaletteSlotOut {
    pub slot: u8,
    pub status: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxG14SamplePod {
    pub idle_rss_bytes: u64,
    pub width: u32,
    pub height: u32,
    pub dormant_cpu_millipct: u32,
    pub idle_timers: u32,
    pub busy_write_rejects: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxG14VerdictPod {
    pub within_probe_rss_target: u8,
    pub within_dormant_cpu_target: u8,
    pub within_1080p_cap: u8,
    pub stop_loss_triggered: u8,
    pub passed: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSbcSwapState {
    pub frames_presented: u32,
    pub busy_write_rejects: u32,
    pub front_slot: u8,
    pub slot0_busy: u8,
    pub slot1_busy: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxDirtyGrid64 {
    pub origin_x: u32,
    pub origin_y: u32,
    pub cols: u32,
    pub rows: u32,
    pub cur_x0: SrxArrU32_64,
    pub cur_x1: SrxArrU32_64,
    pub prev_x0: SrxArrU32_64,
    pub prev_x1: SrxArrU32_64,
    pub cur_dirty: SrxArrU8_64,
    pub prev_dirty: SrxArrU8_64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxGridDamageRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub valid: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFocusRing8 {
    pub len: u32,
    pub index: u32,
    pub panes: SrxArrU32_8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxAnsiBuf64 {
    pub len: u32,
    pub bytes: SrxArrU8_64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxAnsiKeyList32 {
    pub len: u32,
    pub codes: SrxArrU32_32,
    pub kinds: SrxArrU8_32,
}
