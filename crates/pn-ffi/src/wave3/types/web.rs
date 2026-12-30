use super::*;

// ---------------------------------------------------------------------------
// wave3/pn_web
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxCameraGuard32 {
    pub active_count: u32,
    pub stopped_tracks: u64,
    pub explicit_user_click: u8,
    pub tracks: SrxArrU64_32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxDomBridge256 {
    pub focused: u8,
    pub preedit_active: u8,
    pub caret_x_px: i32,
    pub caret_y_px: i32,
    pub caret_h_px: u32,
    pub sel_u16_start: u32,
    pub sel_u16_end: u32,
    pub aria_seq: u64,
    pub last_aria_len: u32,
    pub buf_len: u32,
    pub buf: SrxArrU8_256,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFindStats {
    pub count: u32,
    pub first_start: u32,
    pub first_end: u32,
    pub found: u8,
}
