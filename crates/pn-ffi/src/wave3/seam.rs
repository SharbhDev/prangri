use super::*;

#[allow(unsafe_code)]
unsafe extern "C" {
    // wave3/pn_seam
    fn sn_arena__frame_slab_new(arena_id: u32) -> SrxFrameSlab4096;
    fn sn_arena__frame_slab_remaining(a: *const SrxFrameSlab4096) -> u32;
    fn sn_arena__frame_slab_alloc_zeroed(
        a: *mut SrxFrameSlab4096,
        len: u32,
    ) -> SrxResFrameSliceArenaErr;
    fn sn_arena__frame_slab_write_u8(
        a: *mut SrxFrameSlab4096,
        s: SrxFrameSlice,
        idx: u32,
        val: u8,
    ) -> SrxResU32ArenaErr;
    fn sn_arena__frame_slab_read_u8(
        a: *const SrxFrameSlab4096,
        s: SrxFrameSlice,
        idx: u32,
    ) -> SrxResU8ArenaErr;
    fn sn_arena__frame_slab_reset(a: *mut SrxFrameSlab4096);

    fn sn_epoch__observer_table_new(workspace: u32) -> SrxObserverTable64;
    fn sn_epoch__observer_register(
        t: *mut SrxObserverTable64,
        pane: u32,
    ) -> SrxResHandleU64EpochErr;
    fn sn_epoch__observer_is_live(t: *const SrxObserverTable64, h: u64) -> u8;
    fn sn_epoch__observer_invalidate_pane(t: *mut SrxObserverTable64, pane: u32) -> u32;
    fn sn_epoch__observer_morph_workspace(t: *mut SrxObserverTable64, next_workspace: u32) -> u32;

    fn sn_intent__intent_ring_new() -> SrxIntentRing256;
    fn sn_intent__intent_ring_len(q: *const SrxIntentRing256) -> u32;
    fn sn_intent__intent_ring_push(
        q: *mut SrxIntentRing256,
        op_tag: u32,
        payload: u32,
    ) -> SrxResU32IntentErr;
    fn sn_intent__intent_ring_begin_drain(q: *mut SrxIntentRing256) -> SrxResU32IntentErr;
    fn sn_intent__intent_ring_pop(q: *mut SrxIntentRing256) -> SrxResIntentItemIntentErr;
    fn sn_intent__intent_ring_finish_drain(q: *mut SrxIntentRing256) -> u32;

    fn sn_seam_g11_ring_fifo_verify() -> u32;
    fn sn_seam_slab_rw_verify() -> u32;
    fn sn_seam_w4_morph_50_verify() -> u32;
}

pub fn frame_slab_new(arena_id: u32) -> SrxFrameSlab4096 {
    // SAFETY: Pure value constructor matching `pn_seam.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_arena__frame_slab_new(arena_id)
    }
}

pub fn frame_slab_remaining(slab: &SrxFrameSlab4096) -> u32 {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_arena__frame_slab_remaining(slab)
    }
}

pub fn frame_slab_alloc_zeroed(
    slab: &mut SrxFrameSlab4096,
    len: u32,
) -> Result<SrxFrameSlice, u64> {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe { sn_arena__frame_slab_alloc_zeroed(slab, len) }.into_result()
}

pub fn frame_slab_write_u8(
    slab: &mut SrxFrameSlab4096,
    slice: SrxFrameSlice,
    idx: u32,
    val: u8,
) -> Result<u32, u64> {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe { sn_arena__frame_slab_write_u8(slab, slice, idx, val) }.into_result()
}

pub fn frame_slab_read_u8(
    slab: &SrxFrameSlab4096,
    slice: SrxFrameSlice,
    idx: u32,
) -> Result<u8, u64> {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe { sn_arena__frame_slab_read_u8(slab, slice, idx) }.into_result()
}

pub fn frame_slab_reset(slab: &mut SrxFrameSlab4096) {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_arena__frame_slab_reset(slab);
    }
}

pub fn observer_table_new(workspace: u32) -> SrxObserverTable64 {
    // SAFETY: Pure value constructor matching `pn_seam.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_epoch__observer_table_new(workspace)
    }
}

pub fn observer_register(table: &mut SrxObserverTable64, pane: u32) -> Result<u64, u64> {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe { sn_epoch__observer_register(table, pane) }.into_result()
}

pub fn observer_is_live(table: &SrxObserverTable64, handle: u64) -> bool {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_epoch__observer_is_live(table, handle) != 0
    }
}

pub fn observer_invalidate_pane(table: &mut SrxObserverTable64, pane: u32) -> u32 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_epoch__observer_invalidate_pane(table, pane)
    }
}

pub fn observer_morph_workspace(table: &mut SrxObserverTable64, next_workspace: u32) -> u32 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_epoch__observer_morph_workspace(table, next_workspace)
    }
}

pub fn intent_ring_new() -> SrxIntentRing256 {
    // SAFETY: Pure value constructor matching `pn_seam.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_intent__intent_ring_new()
    }
}

pub fn intent_ring_len(ring: &SrxIntentRing256) -> u32 {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_intent__intent_ring_len(ring)
    }
}

pub fn intent_ring_push(
    ring: &mut SrxIntentRing256,
    op_tag: u32,
    payload: u32,
) -> Result<u32, u64> {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe { sn_intent__intent_ring_push(ring, op_tag, payload) }.into_result()
}

pub fn intent_ring_begin_drain(ring: &mut SrxIntentRing256) -> Result<u32, u64> {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe { sn_intent__intent_ring_begin_drain(ring) }.into_result()
}

pub fn intent_ring_pop(ring: &mut SrxIntentRing256) -> Result<SrxIntentItem, u64> {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe { sn_intent__intent_ring_pop(ring) }.into_result()
}

pub fn intent_ring_finish_drain(ring: &mut SrxIntentRing256) -> u32 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_intent__intent_ring_finish_drain(ring)
    }
}

pub fn g11_ring_fifo_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_seam_g11_ring_fifo_verify()
    }
}

pub fn slab_rw_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_seam_slab_rw_verify()
    }
}

pub fn w4_morph_50_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_seam_w4_morph_50_verify()
    }
}
