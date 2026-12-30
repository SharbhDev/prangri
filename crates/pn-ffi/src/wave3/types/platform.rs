use super::*;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxClipBuf256 {
    pub len: u32,
    pub bytes: SrxArrU8_256,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxClipTextResult {
    pub status: u8,
    pub out: SrxClipBuf256,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxKeyChordPod {
    pub key_code: u32,
    pub ctrl: u8,
    pub alt: u8,
    pub shift: u8,
    pub meta: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxKeymapTable32 {
    pub count: u32,
    pub contexts: SrxArrU8_32,
    pub key_codes: SrxArrU32_32,
    pub mods: SrxArrU8_32,
    pub actions: SrxArrU8_32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxHostCapsPod {
    pub has_display: u8,
    pub has_tty: u8,
    pub software_fallback_ok: u8,
    pub is_windows: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxRecoveryStepOut {
    pub outcome: u8,
    pub active_backend: u8,
    pub exit_code: i32,
    pub recent_resets: u32,
    pub wal_flushes: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxGpuRecovery16 {
    pub active_backend: u8,
    pub wal_flushes: u64,
    pub reset_count: u32,
    pub timestamps: SrxArrU64_16,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxShmPayload64 {
    pub len: u32,
    pub bytes: SrxArrU8_64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxShmFrameHeader {
    pub magic: u32,
    pub version: u16,
    pub generation: u64,
    pub cols: u16,
    pub rows: u16,
    pub payload_len: u32,
    pub fnv1a64: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SrxShmReaderState {
    pub has_good: u8,
    pub last_generation: u64,
    pub last_fnv1a64: u64,
    pub dropped_stale_frames: u64,
    pub attempt: u32,
}
