use super::*;

// ---------------------------------------------------------------------------
// wave3/pn_seam
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFrameSlab4096 {
    pub arena_id: u32,
    pub cursor: u32,
    pub peak: u32,
    pub resets: u32,
    pub oom_rejects: u32,
    pub buf: SrxArrU8_4096,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFrameSlice {
    pub arena_id: u32,
    pub offset: u32,
    pub len: u32,
    pub reserved: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxObserverTable64 {
    pub workspace: u32,
    pub live_count: u32,
    pub total_reclaimed: u64,
    pub panes: SrxArrU32_64,
    pub gens: SrxArrU32_64,
    pub live: SrxArrU8_64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxIntentItem {
    pub op_tag: u32,
    pub payload: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxIntentRing256 {
    pub ops: SrxArrU32_256,
    pub payloads: SrxArrU32_256,
    pub head: u32,
    pub tail: u32,
    pub len: u32,
    pub draining: u8,
    pub total_pushed: u64,
    pub total_drained: u64,
    pub rejected_full: u64,
    pub rejected_reentrant: u64,
}

define_sn_result!(
    SrxResFrameSliceArenaErr,
    SrxResFrameSliceArenaErrData,
    SrxFrameSlice
);
define_sn_result!(SrxResU32ArenaErr, SrxResU32ArenaErrData, u32);
define_sn_result!(SrxResU8ArenaErr, SrxResU8ArenaErrData, u8);
define_sn_result!(SrxResHandleU64EpochErr, SrxResHandleU64EpochErrData, u64);
define_sn_result!(SrxResU32IntentErr, SrxResU32IntentErrData, u32);
define_sn_result!(
    SrxResIntentItemIntentErr,
    SrxResIntentItemIntentErrData,
    SrxIntentItem
);
