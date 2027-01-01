use super::*;

// ---------------------------------------------------------------------------
// wave3/pn_core
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxOverlayStack32 {
    pub ids: SrxArrU64_32,
    pub orders: SrxArrU64_32,
    pub layers: SrxArrU8_32,
    pub traps_focus: SrxArrU8_32,
    pub len: u32,
    pub next_order: u64,
    pub xs: SrxArrI32_32,
    pub ys: SrxArrI32_32,
    pub ws: SrxArrU32_32,
    pub hs: SrxArrU32_32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxSignalGraph64 {
    pub owners: SrxArrU32_64,
    pub values: SrxArrU64_64,
    pub live: SrxArrU8_64,
    pub dep_mask: SrxArrU64_64,
    pub parent_mask: SrxArrU64_64,
    pub live_count: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxTvGrid16 {
    pub cols: u8,
    pub rows: u8,
    pub count: u32,
    pub has_focus: u8,
    pub focused_id: u32,
    pub ids: SrxArrU32_16,
    pub tx: SrxArrU8_16,
    pub ty: SrxArrU8_16,
    pub cw: SrxArrU8_16,
    pub ch: SrxArrU8_16,
    pub stale: SrxArrU8_16,
    pub occ: SrxArrU8_64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxLocalEditGuardPod {
    pub expected_rev: u64,
    pub current_rev: u64,
    pub expected_gen: u64,
    pub current_gen: u64,
    pub utf8_bytes: u32,
    pub is_focused: u8,
    pub is_enabled: u8,
    pub is_readonly: u8,
    pub safety_modal_active: u8,
    pub ime_preedit_active: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxTextFoldOut {
    pub c0: u32,
    pub c1: u32,
    pub c2: u32,
    pub len: u8,
    pub pad0: u8,
    pub pad1: u8,
    pub pad2: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SrxOklabQ16Pod {
    pub l: i32,
    pub a: i32,
    pub b: i32,
    pub pad: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SrxThemeU128Pair {
    pub sn_f_hi: u64,
    pub sn_f_lo: u64,
}

define_sn_result!(SrxResU32OverlayErr, SrxResU32OverlayErrData, u32);
define_sn_result!(SrxResU64OverlayErr, SrxResU64OverlayErrData, u64);
define_sn_result!(SrxResU32SignalErr, SrxResU32SignalErrData, u32);
define_sn_result!(SrxResU64SignalErr, SrxResU64SignalErrData, u64);
define_sn_result!(SrxResTvGrid16TvErr, SrxResTvGrid16TvErrData, SrxTvGrid16);
define_sn_result!(SrxResU32TvErr, SrxResU32TvErrData, u32);

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU16_32 {
    pub data: [u16; 32],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU8_10 {
    pub data: [u8; 10],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU16_10 {
    pub data: [u16; 10],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxArrU64_10 {
    pub data: [u64; 10],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SrxVramHeadroomPod {
    pub has_budget: u8,
    pub has_usage: u8,
    pub budget_bytes: u64,
    pub usage_bytes: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFidelitySnapshotPod {
    pub min_tier: u8,
    pub max_tier: u8,
    pub refresh_mhz: u32,
    pub adapter_kind: u8,
    pub power_source: u8,
    pub thermal_level: u8,
    pub remote_kind: u8,
    pub probe_ok: u8,
    pub backdrop_mode: u8,
    pub theme_index: u8,
    pub reduced_motion: u8,
    pub reduced_transparency: u8,
    pub high_contrast: u8,
    pub true_black_oled: u8,
    pub memory_pressure: u8,
    pub software_fallback: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFidelityPressurePod {
    pub has_host_ceiling: u8,
    pub host_max_tier: u8,
    pub software_fallback: u8,
    pub memory_pressure: u8,
    pub has_thermal: u8,
    pub thermal_level: u8,
    pub has_power: u8,
    pub power_source: u8,
    pub pressure_active: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFidelityStateOut {
    pub mode: u8,
    pub requested: u8,
    pub effective: u8,
    pub clamp_mask: u16,
    pub latched_backdrop: u8,
    pub backdrop_opaque: u8,
    pub scrim_min_bps: u16,
    pub oscillation_level: u8,
    pub session_latched: u8,
    pub ewma_p95_us: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxFidelityPolicyState {
    pub min_tier: u8,
    pub max_tier: u8,
    pub refresh_mhz: u32,
    pub adapter_kind: u8,
    pub power_source: u8,
    pub thermal_level: u8,
    pub remote_kind: u8,
    pub probe_ok: u8,
    pub backdrop_mode: u8,
    pub theme_index: u8,
    pub reduced_motion: u8,
    pub reduced_transparency: u8,
    pub high_contrast: u8,
    pub true_black_oled: u8,
    pub memory_pressure: u8,
    pub software_fallback: u8,
    pub mode: u8,
    pub pinned_tier: u8,
    pub effective: u8,
    pub budget_tier: u8,
    pub clamp_mask: u16,
    pub has_host_ceiling: u8,
    pub host_max_tier: u8,
    pub latched_backdrop: u8,
    pub ewma_initialized: u8,
    pub oscillation_level: u8,
    pub session_latched: u8,
    pub window_start_ms: u64,
    pub ewma_p95_us: u64,
    pub last_timestamp_ms: u64,
    pub last_transition_ms: u64,
    pub quiescent_wall_ms: u64,
    pub clean_active_ms: u64,
    pub clean_active_frames: u32,
    pub active_cooldown_ms: u64,
    pub bins: SrxArrU16_32,
    pub tx_from: SrxArrU8_10,
    pub tx_to: SrxArrU8_10,
    pub tx_mask: SrxArrU16_10,
    pub tx_ts: SrxArrU64_10,
    pub tx_head: u32,
    pub tx_len: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SrxThemePackHeaderOut {
    pub fnv1a64: u64,
    pub payload_len: u32,
    pub version: u16,
    pub flags: u16,
    pub err_code: u8,
    pub polarity: u8,
    pub pad0: u8,
    pub pad1: u8,
    pub pad2: u8,
    pub pad3: u8,
    pub pad4: u8,
    pub pad5: u8,
}
