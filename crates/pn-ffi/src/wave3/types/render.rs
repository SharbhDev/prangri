use super::*;

// ---------------------------------------------------------------------------
// wave3/pn_render
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxDeadlineResult {
    pub has_deadline: u8,
    pub deadline_us: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFramePacerState {
    pub mode: u8,
    pub has_last_present: u8,
    pub last_present_us: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxNativeDeadlineResult {
    pub has_deadline: u8,
    pub deadline_ns: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxNativeFramePacerState {
    pub mode: u8,
    pub has_last_present: u8,
    pub refresh_mhz: u32,
    pub last_present_ns: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxWebGpuFailoverState {
    pub backend: u8,
    pub losses: u32,
    pub atlas_rebuilds: u32,
    pub fallback_reason: u8,
    pub has_failover_ms: u8,
    pub last_failover_ms: u64,
    pub session_intact: u8,
    pub over_budget: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxTileCache32 {
    pub max_tiles: u32,
    pub max_bytes: u32,
    pub count: u32,
    pub used_bytes: u32,
    pub hits: u64,
    pub misses: u64,
    pub evictions: u64,
    pub hashes: SrxArrU64_32,
    pub sizes: SrxArrU32_32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSdfRectPod {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSdfInsetOut {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub valid: u8,
    pub pad0: u8,
    pub pad1: u8,
    pub pad2: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSdfBlendOut {
    pub painted: u8,
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
    pub pad0: u8,
    pub pad1: u8,
    pub pad2: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSdfU128Pair {
    pub sn_f_hi: u64,
    pub sn_f_lo: u64,
}
