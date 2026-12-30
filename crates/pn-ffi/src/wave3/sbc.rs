use super::*;

#[allow(unsafe_code)]
unsafe extern "C" {
    // wave3/pn_sbc
    fn sn_color__sbc_pack_rgb565(r: u8, g: u8, b: u8) -> u16;
    fn sn_color__sbc_unpack_rgb565(pixel: u16) -> SrxRgb8Pod;
    fn sn_color__c8_palette_new(bg_canvas_argb: u32) -> SrxC8Palette256;
    fn sn_color__c8_palette_has(p: *const SrxC8Palette256, index: u8) -> u8;
    fn sn_color__c8_palette_get(p: *const SrxC8Palette256, index: u8) -> u32;
    fn sn_color__c8_palette_push(p: *mut SrxC8Palette256, argb: u32) -> SrxPaletteSlotOut;
    fn sn_color__c8_palette_find_exact(p: *const SrxC8Palette256, argb: u32) -> SrxPaletteSlotOut;
    fn sn_color__c8_palette_find_or_insert(p: *mut SrxC8Palette256, argb: u32)
    -> SrxPaletteSlotOut;
    fn sn_color__c8_palette_find_nearest(p: *const SrxC8Palette256, argb: u32) -> u8;

    fn sn_display__g14_evaluate_budget(sample: SrxG14SamplePod) -> SrxG14VerdictPod;
    fn sn_display__swap_state_new() -> SrxSbcSwapState;
    fn sn_display__swap_can_write(st: *const SrxSbcSwapState, slot: u8) -> u8;
    fn sn_display__swap_acquire_back(st: *const SrxSbcSwapState) -> u8;
    fn sn_display__swap_present(st: *mut SrxSbcSwapState, slot: u8) -> u8;
    fn sn_display__swap_release(st: *mut SrxSbcSwapState, slot: u8) -> u8;

    fn sn_grid__dirty_grid_new(
        origin_x: u32,
        origin_y: u32,
        cols: u32,
        rows: u32,
    ) -> SrxDirtyGrid64;
    fn sn_grid__dirty_grid_mark_span(
        g: *mut SrxDirtyGrid64,
        row: u32,
        col_start: u32,
        col_count: u32,
    ) -> u8;
    fn sn_grid__dirty_grid_mark_all(g: *mut SrxDirtyGrid64) -> u32;
    fn sn_grid__dirty_grid_dirty_row_count(g: *const SrxDirtyGrid64) -> u32;
    fn sn_grid__dirty_grid_has_pending_damage(g: *const SrxDirtyGrid64) -> u8;
    fn sn_grid__dirty_grid_row_damage(g: *const SrxDirtyGrid64, row: u32) -> SrxGridDamageRect;
    fn sn_grid__dirty_grid_commit_flush(g: *mut SrxDirtyGrid64) -> u32;

    fn sn_input__focus_ring_new() -> SrxFocusRing8;
    fn sn_input__focus_ring_push(r: *mut SrxFocusRing8, pane_id: u32) -> u8;
    fn sn_input__focus_ring_active(r: *const SrxFocusRing8) -> u32;
    fn sn_input__focus_ring_next(r: *mut SrxFocusRing8) -> u32;
    fn sn_input__focus_ring_prev(r: *mut SrxFocusRing8) -> u32;
    fn sn_input__focus_ring_focus(r: *mut SrxFocusRing8, pane_id: u32) -> u8;
    fn sn_input__focus_ring_verify_scc(r: *const SrxFocusRing8) -> u8;
    fn sn_input__ansi_buf_new() -> SrxAnsiBuf64;
    fn sn_input__ansi_buf_push(b: *mut SrxAnsiBuf64, byte: u8) -> u8;
    fn sn_input__ansi_decode_keys(buf: *const SrxAnsiBuf64) -> SrxAnsiKeyList32;

    fn sn_sbc_color_verify() -> u32;
    fn sn_sbc_grid_verify() -> u32;
    fn sn_sbc_input_verify() -> u32;
    fn sn_sbc_display_verify() -> u32;
}

pub fn pack_rgb565(r: u8, g: u8, b: u8) -> u16 {
    // SAFETY: Pure scalar function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_color__sbc_pack_rgb565(r, g, b)
    }
}

pub fn unpack_rgb565(pixel: u16) -> SrxRgb8Pod {
    // SAFETY: Pure scalar function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_color__sbc_unpack_rgb565(pixel)
    }
}

pub fn c8_palette_new(bg_canvas_argb: u32) -> SrxC8Palette256 {
    // SAFETY: Pure value constructor matching `pn_sbc.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_color__c8_palette_new(bg_canvas_argb)
    }
}

pub fn c8_palette_has(p: &SrxC8Palette256, index: u8) -> bool {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_color__c8_palette_has(p, index) != 0
    }
}

pub fn c8_palette_get(p: &SrxC8Palette256, index: u8) -> u32 {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_color__c8_palette_get(p, index)
    }
}

pub fn c8_palette_push(p: &mut SrxC8Palette256, argb: u32) -> SrxPaletteSlotOut {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_color__c8_palette_push(p, argb)
    }
}

pub fn c8_palette_find_exact(p: &SrxC8Palette256, argb: u32) -> SrxPaletteSlotOut {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_color__c8_palette_find_exact(p, argb)
    }
}

pub fn c8_palette_find_or_insert(p: &mut SrxC8Palette256, argb: u32) -> SrxPaletteSlotOut {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_color__c8_palette_find_or_insert(p, argb)
    }
}

pub fn c8_palette_find_nearest(p: &SrxC8Palette256, argb: u32) -> u8 {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_color__c8_palette_find_nearest(p, argb)
    }
}

pub fn g14_evaluate_budget(sample: SrxG14SamplePod) -> SrxG14VerdictPod {
    // SAFETY: Pure value function matching `pn_sbc.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_display__g14_evaluate_budget(sample)
    }
}

pub fn swap_state_new() -> SrxSbcSwapState {
    // SAFETY: Pure value constructor matching `pn_sbc.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_display__swap_state_new()
    }
}

pub fn swap_can_write(st: &SrxSbcSwapState, slot: u8) -> bool {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_display__swap_can_write(st, slot) != 0
    }
}

pub fn swap_acquire_back(st: &SrxSbcSwapState) -> u8 {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_display__swap_acquire_back(st)
    }
}

pub fn swap_present(st: &mut SrxSbcSwapState, slot: u8) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_display__swap_present(st, slot) != 0
    }
}

pub fn swap_release(st: &mut SrxSbcSwapState, slot: u8) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_display__swap_release(st, slot) != 0
    }
}

pub fn dirty_grid_new(origin_x: u32, origin_y: u32, cols: u32, rows: u32) -> SrxDirtyGrid64 {
    // SAFETY: Pure value constructor matching `pn_sbc.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_grid__dirty_grid_new(origin_x, origin_y, cols, rows)
    }
}

pub fn dirty_grid_mark_span(
    g: &mut SrxDirtyGrid64,
    row: u32,
    col_start: u32,
    col_count: u32,
) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_grid__dirty_grid_mark_span(g, row, col_start, col_count) != 0
    }
}

pub fn dirty_grid_mark_all(g: &mut SrxDirtyGrid64) -> u32 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_grid__dirty_grid_mark_all(g)
    }
}

pub fn dirty_grid_dirty_row_count(g: &SrxDirtyGrid64) -> u32 {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_grid__dirty_grid_dirty_row_count(g)
    }
}

pub fn dirty_grid_has_pending_damage(g: &SrxDirtyGrid64) -> bool {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_grid__dirty_grid_has_pending_damage(g) != 0
    }
}

pub fn dirty_grid_row_damage(g: &SrxDirtyGrid64, row: u32) -> SrxGridDamageRect {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_grid__dirty_grid_row_damage(g, row)
    }
}

pub fn dirty_grid_commit_flush(g: &mut SrxDirtyGrid64) -> u32 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_grid__dirty_grid_commit_flush(g)
    }
}

pub fn focus_ring_new() -> SrxFocusRing8 {
    // SAFETY: Pure value constructor matching `pn_sbc.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_input__focus_ring_new()
    }
}

pub fn focus_ring_push(r: &mut SrxFocusRing8, pane_id: u32) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_input__focus_ring_push(r, pane_id) != 0
    }
}

pub fn focus_ring_active(r: &SrxFocusRing8) -> u32 {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_input__focus_ring_active(r)
    }
}

pub fn focus_ring_next(r: &mut SrxFocusRing8) -> u32 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_input__focus_ring_next(r)
    }
}

pub fn focus_ring_prev(r: &mut SrxFocusRing8) -> u32 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_input__focus_ring_prev(r)
    }
}

pub fn focus_ring_focus(r: &mut SrxFocusRing8, pane_id: u32) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_input__focus_ring_focus(r, pane_id) != 0
    }
}

pub fn focus_ring_verify_scc(r: &SrxFocusRing8) -> bool {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_input__focus_ring_verify_scc(r) != 0
    }
}

pub fn ansi_buf_new() -> SrxAnsiBuf64 {
    // SAFETY: Pure value constructor matching `pn_sbc.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_input__ansi_buf_new()
    }
}

pub fn ansi_buf_push(b: &mut SrxAnsiBuf64, byte: u8) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_input__ansi_buf_push(b, byte) != 0
    }
}

pub fn ansi_decode_keys(buf: &SrxAnsiBuf64) -> SrxAnsiKeyList32 {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_input__ansi_decode_keys(buf)
    }
}

pub fn color_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_sbc_color_verify()
    }
}

pub fn grid_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_sbc_grid_verify()
    }
}

pub fn input_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_sbc_input_verify()
    }
}

pub fn display_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_sbc_display_verify()
    }
}
