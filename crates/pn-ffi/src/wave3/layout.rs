use super::*;

#[allow(unsafe_code)]
unsafe extern "C" {
    // wave3/pn_layout
    fn sn_flex__split_pane_rects_8(
        container: SrxSplitRect,
        is_col: u8,
        weights: SrxArrU32_8,
        count: u32,
        gap_px: u32,
    ) -> SrxSplitOut8;

    fn sn_heights__height_index_new() -> SrxHeightIndex128;
    fn sn_heights__height_index_push(idx: *mut SrxHeightIndex128, height_px: u32) -> u8;
    fn sn_heights__height_index_total(idx: *const SrxHeightIndex128) -> u32;
    fn sn_heights__height_index_y_of_line(
        idx: *const SrxHeightIndex128,
        line: u32,
    ) -> SrxHeightOffset;
    fn sn_heights__height_index_line_at_y(
        idx: *const SrxHeightIndex128,
        y_px: u32,
    ) -> SrxLineAtYResult;
    fn sn_heights__height_index_visible_range(
        idx: *const SrxHeightIndex128,
        scroll_y_px: u32,
        viewport_h_px: u32,
    ) -> SrxLineRange;

    fn sn_text__line_new() -> SrxUtf8Line256;
    fn sn_text__line_push_byte(l: *mut SrxUtf8Line256, b: u8) -> u8;
    fn sn_text__decode_utf8_at(l: *const SrxUtf8Line256, byte_idx: u32) -> SrxUtf8Step;
    fn sn_text__byte_to_char_offset(l: *const SrxUtf8Line256, byte_off: u32) -> SrxOffsetResult;
    fn sn_text__char_to_byte_offset(l: *const SrxUtf8Line256, char_off: u32) -> SrxOffsetResult;
    fn sn_text__byte_to_utf16_offset(l: *const SrxUtf8Line256, byte_off: u32) -> SrxOffsetResult;
    fn sn_text__utf16_to_byte_offset(l: *const SrxUtf8Line256, u16_off: u32) -> SrxOffsetResult;
    fn sn_text__display_cell_width(code: u32) -> u32;
    fn sn_text__classify_line(l: *const SrxUtf8Line256) -> u32;
    fn sn_text__wrap_line_cells(l: *const SrxUtf8Line256, max_cols: u32) -> SrxWrapSpans32;

    fn sn_layout_ver_surf_36_text_verify() -> u32;
    fn sn_layout_ver_surf_36_heights_verify() -> u32;
    fn sn_layout_g12_flex_split_verify() -> u32;
}

pub fn split_pane_rects_8(
    container: SrxSplitRect,
    is_col: bool,
    weights: SrxArrU32_8,
    count: u32,
    gap_px: u32,
) -> SrxSplitOut8 {
    // SAFETY: Pure value function matching `pn_layout.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_flex__split_pane_rects_8(container, u8::from(is_col), weights, count, gap_px)
    }
}

pub fn height_index_new() -> SrxHeightIndex128 {
    // SAFETY: Pure value constructor matching `pn_layout.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_heights__height_index_new()
    }
}

pub fn height_index_push(idx: &mut SrxHeightIndex128, height_px: u32) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_heights__height_index_push(idx, height_px) != 0
    }
}

pub fn height_index_total(idx: &SrxHeightIndex128) -> u32 {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_heights__height_index_total(idx)
    }
}

pub fn height_index_y_of_line(idx: &SrxHeightIndex128, line: u32) -> SrxHeightOffset {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_heights__height_index_y_of_line(idx, line)
    }
}

pub fn height_index_line_at_y(idx: &SrxHeightIndex128, y_px: u32) -> SrxLineAtYResult {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_heights__height_index_line_at_y(idx, y_px)
    }
}

pub fn height_index_visible_range(
    idx: &SrxHeightIndex128,
    scroll_y_px: u32,
    viewport_h_px: u32,
) -> SrxLineRange {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_heights__height_index_visible_range(idx, scroll_y_px, viewport_h_px)
    }
}

pub fn line_new() -> SrxUtf8Line256 {
    // SAFETY: Pure value constructor matching `pn_layout.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_text__line_new()
    }
}

pub fn line_push_byte(line: &mut SrxUtf8Line256, byte: u8) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_text__line_push_byte(line, byte) != 0
    }
}

pub fn decode_utf8_at(line: &SrxUtf8Line256, byte_idx: u32) -> SrxUtf8Step {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_text__decode_utf8_at(line, byte_idx)
    }
}

pub fn byte_to_char_offset(line: &SrxUtf8Line256, byte_off: u32) -> SrxOffsetResult {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_text__byte_to_char_offset(line, byte_off)
    }
}

pub fn char_to_byte_offset(line: &SrxUtf8Line256, char_off: u32) -> SrxOffsetResult {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_text__char_to_byte_offset(line, char_off)
    }
}

pub fn byte_to_utf16_offset(line: &SrxUtf8Line256, byte_off: u32) -> SrxOffsetResult {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_text__byte_to_utf16_offset(line, byte_off)
    }
}

pub fn utf16_to_byte_offset(line: &SrxUtf8Line256, u16_off: u32) -> SrxOffsetResult {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_text__utf16_to_byte_offset(line, u16_off)
    }
}

pub fn display_cell_width(code: u32) -> u32 {
    // SAFETY: Pure value function matching `pn_layout.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_text__display_cell_width(code)
    }
}

pub fn classify_line(line: &SrxUtf8Line256) -> u32 {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_text__classify_line(line)
    }
}

pub fn wrap_line_cells(line: &SrxUtf8Line256, max_cols: u32) -> SrxWrapSpans32 {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_text__wrap_line_cells(line, max_cols)
    }
}

pub fn ver_surf_36_text_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_layout_ver_surf_36_text_verify()
    }
}

pub fn ver_surf_36_heights_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_layout_ver_surf_36_heights_verify()
    }
}

pub fn g12_flex_split_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_layout_g12_flex_split_verify()
    }
}
