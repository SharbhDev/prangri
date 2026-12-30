use super::*;

#[allow(unsafe_code)]
unsafe extern "C" {
    // wave3/pn_platform
    fn sn_clipboard__clip_buf_new() -> SrxClipBuf256;
    fn sn_clipboard__clip_buf_push(b: *mut SrxClipBuf256, byte: u8) -> u8;
    fn sn_clipboard__clip_quarantine_text(raw: *const SrxClipBuf256) -> SrxClipTextResult;
    fn sn_clipboard__clip_quarantine_image_magic(
        mime_kind: u8,
        header16: SrxArrU8_16,
        byte_len: u32,
    ) -> u8;

    fn sn_keymap__keymap_new() -> SrxKeymapTable32;
    fn sn_keymap__keymap_bind(
        km: *mut SrxKeymapTable32,
        context: u8,
        chord: SrxKeyChordPod,
        action: u8,
    ) -> u8;
    fn sn_keymap__keymap_with_defaults() -> SrxKeymapTable32;
    fn sn_keymap__keymap_resolve(
        km: *const SrxKeymapTable32,
        context: u8,
        chord: SrxKeyChordPod,
    ) -> u8;

    fn sn_recovery__recovery_new(initial_backend: u8) -> SrxGpuRecovery16;
    fn sn_recovery__recovery_on_device_lost(
        r: *mut SrxGpuRecovery16,
        now_ms: u64,
        caps: SrxHostCapsPod,
    ) -> SrxRecoveryStepOut;

    fn sn_shm__shm_payload_new() -> SrxShmPayload64;
    fn sn_shm__shm_payload_push(p: *mut SrxShmPayload64, byte: u8) -> u8;
    fn sn_shm__shm_viewport_fnv1a64(cols: u16, rows: u16, payload: *const SrxShmPayload64) -> u64;
    fn sn_shm__shm_reader_new() -> SrxShmReaderState;
    fn sn_shm__shm_reader_begin(st: *mut SrxShmReaderState) -> u32;
    fn sn_shm__shm_reader_step(
        st: *mut SrxShmReaderState,
        expected_mapping_bytes: u32,
        gen_before: u64,
        gen_after: u64,
        hdr: SrxShmFrameHeader,
        payload: *const SrxShmPayload64,
    ) -> u8;

    fn sn_platform_recovery_verify() -> u32;
    fn sn_platform_shm_verify() -> u32;
    fn sn_platform_clipboard_verify() -> u32;
    fn sn_platform_keymap_verify() -> u32;
}

pub fn clip_buf_new() -> SrxClipBuf256 {
    // SAFETY: Pure value constructor matching `pn_platform.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_clipboard__clip_buf_new()
    }
}

pub fn clip_buf_push(b: &mut SrxClipBuf256, byte: u8) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_clipboard__clip_buf_push(b, byte) != 0
    }
}

pub fn clip_quarantine_text(raw: &SrxClipBuf256) -> SrxClipTextResult {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_clipboard__clip_quarantine_text(raw)
    }
}

pub fn clip_quarantine_image_magic(mime_kind: u8, header16: SrxArrU8_16, byte_len: u32) -> u8 {
    // SAFETY: Pure value function matching `pn_platform.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_clipboard__clip_quarantine_image_magic(mime_kind, header16, byte_len)
    }
}

pub fn keymap_new() -> SrxKeymapTable32 {
    // SAFETY: Pure value constructor matching `pn_platform.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_keymap__keymap_new()
    }
}

pub fn keymap_bind(
    km: &mut SrxKeymapTable32,
    context: u8,
    chord: SrxKeyChordPod,
    action: u8,
) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_keymap__keymap_bind(km, context, chord, action) != 0
    }
}

pub fn keymap_with_defaults() -> SrxKeymapTable32 {
    // SAFETY: Pure value constructor matching `pn_platform.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_keymap__keymap_with_defaults()
    }
}

pub fn keymap_resolve(km: &SrxKeymapTable32, context: u8, chord: SrxKeyChordPod) -> u8 {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_keymap__keymap_resolve(km, context, chord)
    }
}

pub fn recovery_new(initial_backend: u8) -> SrxGpuRecovery16 {
    // SAFETY: Pure value constructor matching `pn_platform.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_recovery__recovery_new(initial_backend)
    }
}

pub fn recovery_on_device_lost(
    r: &mut SrxGpuRecovery16,
    now_ms: u64,
    caps: SrxHostCapsPod,
) -> SrxRecoveryStepOut {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_recovery__recovery_on_device_lost(r, now_ms, caps)
    }
}

pub fn shm_payload_new() -> SrxShmPayload64 {
    // SAFETY: Pure value constructor matching `pn_platform.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_shm__shm_payload_new()
    }
}

pub fn shm_payload_push(p: &mut SrxShmPayload64, byte: u8) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_shm__shm_payload_push(p, byte) != 0
    }
}

pub fn shm_viewport_fnv1a64(cols: u16, rows: u16, payload: &SrxShmPayload64) -> u64 {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_shm__shm_viewport_fnv1a64(cols, rows, payload)
    }
}

pub fn shm_reader_new() -> SrxShmReaderState {
    // SAFETY: Pure value constructor matching `pn_platform.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_shm__shm_reader_new()
    }
}

pub fn shm_reader_begin(st: &mut SrxShmReaderState) -> u32 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_shm__shm_reader_begin(st)
    }
}

pub fn shm_reader_step(
    st: &mut SrxShmReaderState,
    expected_mapping_bytes: u32,
    gen_before: u64,
    gen_after: u64,
    hdr: SrxShmFrameHeader,
    payload: &SrxShmPayload64,
) -> u8 {
    // SAFETY: Shared/exclusive references are non-null, aligned, and valid.
    #[allow(unsafe_code)]
    unsafe {
        sn_shm__shm_reader_step(
            st,
            expected_mapping_bytes,
            gen_before,
            gen_after,
            hdr,
            payload,
        )
    }
}

pub fn recovery_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_platform_recovery_verify()
    }
}

pub fn shm_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_platform_shm_verify()
    }
}

pub fn clipboard_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_platform_clipboard_verify()
    }
}

pub fn keymap_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_platform_keymap_verify()
    }
}
