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

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxGlyphPageShelf {
    pub last_used_epoch: u64,
    pub entry_count: u32,
    pub cursor_x: u16,
    pub row_y: u16,
    pub shelf_h: u16,
    pub allocated: u8,
    pub pinned: u8,
    pub pad0: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxGlyphShelfAllocOut {
    pub x: u16,
    pub y: u16,
    pub ok: u8,
    pub pad0: u8,
    pub pad1: u8,
    pub pad2: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxGlyphAtlasPlanOut {
    pub x: u16,
    pub y: u16,
    pub status: u8,
    pub action: u8,
    pub page: u8,
    pub pinned: u8,
    pub evicted_page: u8,
    pub pad0: u8,
    pub pad1: u8,
    pub pad2: u8,
    pub expected_bytes: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxGlyphAtlasState {
    pub page0: SrxGlyphPageShelf,
    pub page1: SrxGlyphPageShelf,
    pub page2: SrxGlyphPageShelf,
    pub page3: SrxGlyphPageShelf,
    pub epoch: u64,
    pub evictions: u64,
    pub max_pages: u8,
    pub pad0: u8,
    pub pad1: u8,
    pub pad2: u8,
    pub pad3: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxOpticalScissorOut {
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
pub struct SrxOpticalFootprintOut {
    pub total_bytes: u64,
    pub half_w: u32,
    pub half_h: u32,
    pub quarter_w: u32,
    pub quarter_h: u32,
    pub ok: u8,
    pub pad0: u8,
    pub pad1: u8,
    pub pad2: u8,
    pub pad3: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxOpticalPipelineState {
    pub allocated_bytes: u64,
    pub peak_bytes: u64,
    pub tripped_at_ms: u64,
    pub passes_executed: u64,
    pub passes_skipped_sealed_safety: u64,
    pub passes_skipped_policy: u64,
    pub passes_skipped_apca: u64,
    pub passes_skipped_breaker: u64,
    pub bytes_reclaimed_total: u64,
    pub reclaim_count: u32,
    pub breaker_fault_count: u32,
    pub faults_recorded: u32,
    pub dormant_purges: u32,
    pub vram_yield_purges: u32,
    pub half_w: u32,
    pub half_h: u32,
    pub quarter_w: u32,
    pub quarter_h: u32,
    pub phase_b_enabled: u8,
    pub breaker_tripped: u8,
    pub breaker_faulted_pass: u8,
    pub has_tripped_at: u8,
    pub vram_yield_active: u8,
    pub wgsl_verified: u8,
    pub pad0: u8,
    pub pad1: u8,
    pub pad2: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxOpticalPassPlanOut {
    pub scratch_bytes: u64,
    pub reclaimed_bytes: u64,
    pub scissor_x: i32,
    pub scissor_y: i32,
    pub scissor_w: u32,
    pub scissor_h: u32,
    pub half_w: u32,
    pub half_h: u32,
    pub quarter_w: u32,
    pub quarter_h: u32,
    pub outcome: u8,
    pub skip_reason: u8,
    pub error_code: u8,
    pub pass_id: u8,
    pub fallback_profile: u8,
    pub apca_lc: u8,
    pub pad0: u8,
    pub pad1: u8,
}
