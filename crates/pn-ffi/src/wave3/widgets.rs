use super::*;

#[allow(unsafe_code)]
unsafe extern "C" {
    // wave3/pn_widgets
    fn sn_diff__diff_sigil(kind: u8) -> u8;
    fn sn_diff__diff_new() -> SrxUnifiedDiff64;
    fn sn_diff__diff_push_line(d: *mut SrxUnifiedDiff64, kind: u8) -> u8;
    fn sn_diff__diff_summary(d: *const SrxUnifiedDiff64) -> SrxDiffSummary;

    fn sn_palette__palette_new(max_visible: u32) -> SrxPalette32;
    fn sn_palette__palette_push_empty_item(p: *mut SrxPalette32) -> u32;
    fn sn_palette__palette_append_label_byte(p: *mut SrxPalette32, item_idx: u32, b: u8) -> u8;
    fn sn_palette__palette_score_item(
        p: *const SrxPalette32,
        item_idx: u32,
        query: SrxArrU8_16,
        qlen: u32,
    ) -> SrxPaletteMatch;
    fn sn_palette__palette_filter(p: *mut SrxPalette32, query: SrxArrU8_16, qlen: u32) -> u32;
    fn sn_palette__palette_move_down(p: *mut SrxPalette32) -> u32;
    fn sn_palette__palette_move_up(p: *mut SrxPalette32) -> u32;
    fn sn_palette__palette_selected_item(p: *const SrxPalette32) -> u32;

    fn sn_viewport__viewport_new(viewport_h_px: u32) -> SrxVirtualViewport128;
    fn sn_viewport__viewport_push_line(v: *mut SrxVirtualViewport128, height_px: u32) -> u8;
    fn sn_viewport__viewport_total_height(v: *const SrxVirtualViewport128) -> u32;
    fn sn_viewport__viewport_max_scroll(v: *const SrxVirtualViewport128) -> u32;
    fn sn_viewport__viewport_scroll_by(v: *mut SrxVirtualViewport128, delta_px: i32) -> u32;
    fn sn_viewport__viewport_ensure_line_visible(
        v: *mut SrxVirtualViewport128,
        line_idx: u32,
    ) -> u32;
    fn sn_viewport__viewport_visible_range(v: *const SrxVirtualViewport128) -> SrxVisibleRange;
    fn sn_viewport__viewport_scrollbar_thumb(
        v: *const SrxVirtualViewport128,
        bx: i32,
        by: i32,
        bw: u32,
        bh: u32,
    ) -> SrxThumbRect;

    fn sn_editor__editor_new(viewport_h_px: u32, line_height_px: u32) -> SrxCodeEditor128;
    fn sn_editor__editor_push_line(e: *mut SrxCodeEditor128, byte_len: u32, complex: u8) -> u8;
    fn sn_editor__editor_total_height(e: *const SrxCodeEditor128) -> u32;
    fn sn_editor__editor_max_scroll(e: *const SrxCodeEditor128) -> u32;
    fn sn_editor__editor_scroll_by(e: *mut SrxCodeEditor128, delta_px: i32) -> u32;
    fn sn_editor__editor_set_caret(e: *mut SrxCodeEditor128, line: u32, col: u32) -> u8;
    fn sn_editor__editor_set_selection(
        e: *mut SrxCodeEditor128,
        has_sel: u8,
        line: u32,
        col: u32,
    ) -> u8;
    fn sn_editor__editor_set_ime_preedit(e: *mut SrxCodeEditor128, active: u8) -> u8;
    fn sn_editor__editor_record_edit(e: *mut SrxCodeEditor128) -> u64;
    fn sn_editor__editor_paint_stats(e: *const SrxCodeEditor128) -> SrxEditorPaintStats;

    fn sn_safety__safety_risk_tag_len(risk_tier: u32) -> u32;
    fn sn_safety__safety_card_new(risk_tier: u32, cvd_safe: u8) -> SrxSafetyCapsuleState;
    fn sn_safety__safety_toggle_minimize(c: *mut SrxSafetyCapsuleState) -> u8;
    fn sn_safety__safety_handle_escape_blocked(c: *mut SrxSafetyCapsuleState) -> u8;
    fn sn_safety__tv_safe_inset(vx: i32, vy: i32, vw: u32, vh: u32) -> SrxTvSafeRect;
    #[allow(clippy::too_many_arguments)]
    fn sn_safety__tv_tile_rect(
        safe: SrxTvSafeRect,
        cols: u32,
        rows: u32,
        col: u32,
        row: u32,
        col_span: u32,
        row_span: u32,
        shift_dx: i32,
        shift_dy: i32,
    ) -> SrxTvSafeRect;

    fn sn_widgets_viewport_verify() -> u32;
    fn sn_widgets_diff_verify() -> u32;
    fn sn_widgets_palette_verify() -> u32;
    fn sn_widgets_safety_wallboard_verify() -> u32;
    fn sn_widgets_editor_verify() -> u32;
    fn sn_widgets_action_list_verify() -> u32;
    fn sn_widgets_focus_verify() -> u32;
    fn sn_focus__focus_ring_visible(
        profile: u8,
        is_high_contrast: u8,
        modality: u8,
        is_editable_text: u8,
        trigger_modality: u8,
    ) -> u8;
    fn sn_widgets_input_verify() -> u32;
    fn sn_input__pointer_capture_new() -> SrxPointerCapturePod;
    fn sn_input__pointer_capture_begin(
        c: *mut SrxPointerCapturePod,
        owner_id: u64,
        button: u8,
        x: i32,
        y: i32,
    ) -> u8;
    fn sn_input__pointer_capture_update_move(c: *mut SrxPointerCapturePod, x: i32, y: i32) -> u8;
    fn sn_input__pointer_capture_end(c: *mut SrxPointerCapturePod) -> SrxPointerEndOut;
    fn sn_input__pointer_capture_cancel(c: *mut SrxPointerCapturePod) -> SrxPointerEndOut;
    fn sn_input__pointer_capture_on_safety_modal_mounted(
        c: *mut SrxPointerCapturePod,
        mount_ms: u64,
    ) -> SrxPointerEndOut;
    fn sn_input__pointer_capture_on_safety_modal_closed(c: *mut SrxPointerCapturePod) -> u8;
    fn sn_input__pointer_capture_allow_modal_confirm(
        c: *mut SrxPointerCapturePod,
        input: u8,
        now_ms: u64,
    ) -> u8;
    fn sn_input__esc_precedence_resolve(
        has_unminimized_safety_modal: u8,
        focus_inside_safety_modal: u8,
        ime_preedit_active: u8,
        transient_popover_open: u8,
        filter_or_selection_active: u8,
        has_dismissible_overlay: u8,
    ) -> u8;
    fn sn_widgets_split_ratio_verify() -> u32;
    fn sn_split_ratio__split_clamp_ratio_bp(ratio_bp: u32) -> u32;
    fn sn_split_ratio__split_ratio_new(
        direction: u8,
        ratio_bp: u32,
        gap_px: u32,
    ) -> SrxSplitRatioPod;
    fn sn_split_ratio__split_ratio_effective_bp(k: *const SrxSplitRatioPod) -> u32;
    fn sn_split_ratio__split_ratio_set_preview(k: *mut SrxSplitRatioPod, ratio_bp: u32) -> u32;
    fn sn_split_ratio__split_ratio_commit_preview(k: *mut SrxSplitRatioPod) -> u32;
    fn sn_split_ratio__split_ratio_revert_preview(k: *mut SrxSplitRatioPod) -> u32;
    fn sn_split_ratio__split_ratio_nudge_bp(k: *mut SrxSplitRatioPod, delta_bp: i32) -> u32;

    fn sn_action_list__action_list_new() -> SrxActionList32;
    fn sn_action_list__action_list_push_item(list: *mut SrxActionList32, disabled: u8) -> u32;
    fn sn_action_list__action_list_append_label_byte(
        list: *mut SrxActionList32,
        idx: u32,
        byte: u8,
    ) -> u8;
    fn sn_action_list__action_list_append_detail_byte(
        list: *mut SrxActionList32,
        idx: u32,
        byte: u8,
    ) -> u8;
    fn sn_action_list__action_list_move_next(list: *mut SrxActionList32) -> u32;
    fn sn_action_list__action_list_move_prev(list: *mut SrxActionList32) -> u32;
    fn sn_action_list__action_list_filter(
        list: *const SrxActionList32,
        query: SrxArrU8_16,
        query_len: u32,
    ) -> SrxActionFilterOut32;
}

pub fn diff_sigil(kind: u8) -> u8 {
    // SAFETY: Pure value function matching `pn_widgets.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_diff__diff_sigil(kind)
    }
}

pub fn diff_new() -> SrxUnifiedDiff64 {
    // SAFETY: Pure value constructor matching `pn_widgets.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_diff__diff_new()
    }
}

pub fn diff_push_line(diff: &mut SrxUnifiedDiff64, kind: u8) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_diff__diff_push_line(diff, kind) != 0
    }
}

pub fn diff_summary(diff: &SrxUnifiedDiff64) -> SrxDiffSummary {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_diff__diff_summary(diff)
    }
}

pub fn palette_new(max_visible: u32) -> SrxPalette32 {
    // SAFETY: Pure value constructor matching `pn_widgets.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_palette__palette_new(max_visible)
    }
}

pub fn palette_push_empty_item(pal: &mut SrxPalette32) -> u32 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_palette__palette_push_empty_item(pal)
    }
}

pub fn palette_append_label_byte(pal: &mut SrxPalette32, item_idx: u32, byte: u8) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_palette__palette_append_label_byte(pal, item_idx, byte) != 0
    }
}

pub fn palette_score_item(
    pal: &SrxPalette32,
    item_idx: u32,
    query: SrxArrU8_16,
    qlen: u32,
) -> SrxPaletteMatch {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_palette__palette_score_item(pal, item_idx, query, qlen)
    }
}

pub fn palette_filter(pal: &mut SrxPalette32, query: SrxArrU8_16, qlen: u32) -> u32 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_palette__palette_filter(pal, query, qlen)
    }
}

pub fn palette_move_down(pal: &mut SrxPalette32) -> u32 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_palette__palette_move_down(pal)
    }
}

pub fn palette_move_up(pal: &mut SrxPalette32) -> u32 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_palette__palette_move_up(pal)
    }
}

pub fn palette_selected_item(pal: &SrxPalette32) -> u32 {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_palette__palette_selected_item(pal)
    }
}

pub fn viewport_new(viewport_h_px: u32) -> SrxVirtualViewport128 {
    // SAFETY: Pure value constructor matching `pn_widgets.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_viewport__viewport_new(viewport_h_px)
    }
}

pub fn viewport_push_line(vp: &mut SrxVirtualViewport128, height_px: u32) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_viewport__viewport_push_line(vp, height_px) != 0
    }
}

pub fn viewport_total_height(vp: &SrxVirtualViewport128) -> u32 {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_viewport__viewport_total_height(vp)
    }
}

pub fn viewport_max_scroll(vp: &SrxVirtualViewport128) -> u32 {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_viewport__viewport_max_scroll(vp)
    }
}

pub fn viewport_scroll_by(vp: &mut SrxVirtualViewport128, delta_px: i32) -> u32 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_viewport__viewport_scroll_by(vp, delta_px)
    }
}

pub fn viewport_ensure_line_visible(vp: &mut SrxVirtualViewport128, line_idx: u32) -> u32 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_viewport__viewport_ensure_line_visible(vp, line_idx)
    }
}

pub fn viewport_visible_range(vp: &SrxVirtualViewport128) -> SrxVisibleRange {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_viewport__viewport_visible_range(vp)
    }
}

pub fn viewport_scrollbar_thumb(
    vp: &SrxVirtualViewport128,
    bx: i32,
    by: i32,
    bw: u32,
    bh: u32,
) -> SrxThumbRect {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_viewport__viewport_scrollbar_thumb(vp, bx, by, bw, bh)
    }
}

pub fn viewport_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_widgets_viewport_verify()
    }
}

pub fn diff_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_widgets_diff_verify()
    }
}

pub fn palette_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_widgets_palette_verify()
    }
}

pub fn safety_risk_tag_len(risk_tier: u32) -> u32 {
    // SAFETY: Pure value function matching `pn_widgets.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_safety__safety_risk_tag_len(risk_tier)
    }
}

pub fn safety_card_new(risk_tier: u32, cvd_safe: bool) -> SrxSafetyCapsuleState {
    // SAFETY: Pure value constructor matching `pn_widgets.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_safety__safety_card_new(risk_tier, u8::from(cvd_safe))
    }
}

pub fn safety_toggle_minimize(card: &mut SrxSafetyCapsuleState) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_safety__safety_toggle_minimize(card) != 0
    }
}

pub fn safety_handle_escape_blocked(card: &mut SrxSafetyCapsuleState) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_safety__safety_handle_escape_blocked(card) != 0
    }
}

pub fn tv_safe_inset(vx: i32, vy: i32, vw: u32, vh: u32) -> SrxTvSafeRect {
    // SAFETY: Pure value function matching `pn_widgets.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_safety__tv_safe_inset(vx, vy, vw, vh)
    }
}

#[allow(clippy::too_many_arguments)]
pub fn tv_tile_rect(
    safe: SrxTvSafeRect,
    cols: u32,
    rows: u32,
    col: u32,
    row: u32,
    col_span: u32,
    row_span: u32,
    shift_dx: i32,
    shift_dy: i32,
) -> SrxTvSafeRect {
    // SAFETY: Pure value function matching `pn_widgets.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_safety__tv_tile_rect(
            safe, cols, rows, col, row, col_span, row_span, shift_dx, shift_dy,
        )
    }
}

pub fn editor_new(viewport_h_px: u32, line_height_px: u32) -> SrxCodeEditor128 {
    // SAFETY: Pure value constructor matching `pn_widgets.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_editor__editor_new(viewport_h_px, line_height_px)
    }
}

pub fn editor_push_line(editor: &mut SrxCodeEditor128, byte_len: u32, complex: bool) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_editor__editor_push_line(editor, byte_len, u8::from(complex)) != 0
    }
}

pub fn editor_total_height(editor: &SrxCodeEditor128) -> u32 {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_editor__editor_total_height(editor)
    }
}

pub fn editor_max_scroll(editor: &SrxCodeEditor128) -> u32 {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_editor__editor_max_scroll(editor)
    }
}

pub fn editor_scroll_by(editor: &mut SrxCodeEditor128, delta_px: i32) -> u32 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_editor__editor_scroll_by(editor, delta_px)
    }
}

pub fn editor_set_caret(editor: &mut SrxCodeEditor128, line: u32, col: u32) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_editor__editor_set_caret(editor, line, col) != 0
    }
}

pub fn editor_set_selection(
    editor: &mut SrxCodeEditor128,
    has_sel: bool,
    line: u32,
    col: u32,
) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_editor__editor_set_selection(editor, u8::from(has_sel), line, col) != 0
    }
}

pub fn editor_set_ime_preedit(editor: &mut SrxCodeEditor128, active: bool) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_editor__editor_set_ime_preedit(editor, u8::from(active)) != 0
    }
}

pub fn editor_record_edit(editor: &mut SrxCodeEditor128) -> u64 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_editor__editor_record_edit(editor)
    }
}

pub fn editor_paint_stats(editor: &SrxCodeEditor128) -> SrxEditorPaintStats {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_editor__editor_paint_stats(editor)
    }
}

pub fn safety_wallboard_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_widgets_safety_wallboard_verify()
    }
}

pub fn editor_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_widgets_editor_verify()
    }
}

pub fn action_list_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_widgets_action_list_verify()
    }
}

pub fn action_list_new() -> SrxActionList32 {
    // SAFETY: Pure value constructor matching `pn_widgets.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_action_list__action_list_new()
    }
}

pub fn action_list_push_item(list: &mut SrxActionList32, disabled: bool) -> u32 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_action_list__action_list_push_item(list, u8::from(disabled))
    }
}

pub fn action_list_append_label_byte(list: &mut SrxActionList32, idx: u32, byte: u8) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_action_list__action_list_append_label_byte(list, idx, byte) != 0
    }
}

pub fn action_list_append_detail_byte(list: &mut SrxActionList32, idx: u32, byte: u8) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_action_list__action_list_append_detail_byte(list, idx, byte) != 0
    }
}

pub fn action_list_move_next(list: &mut SrxActionList32) -> u32 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_action_list__action_list_move_next(list)
    }
}

pub fn action_list_move_prev(list: &mut SrxActionList32) -> u32 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_action_list__action_list_move_prev(list)
    }
}

pub fn action_list_filter(
    list: &SrxActionList32,
    query: SrxArrU8_16,
    query_len: u32,
) -> SrxActionFilterOut32 {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_action_list__action_list_filter(list, query, query_len)
    }
}

pub fn focus_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_widgets_focus_verify()
    }
}

pub fn focus_ring_visible(
    profile: u8,
    is_high_contrast: bool,
    modality: u8,
    is_editable_text: bool,
    trigger_modality: u8,
) -> bool {
    // SAFETY: Pure scalar value function matching `pn_widgets.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_focus__focus_ring_visible(
            profile,
            u8::from(is_high_contrast),
            modality,
            u8::from(is_editable_text),
            trigger_modality,
        ) != 0
    }
}

pub fn input_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_widgets_input_verify()
    }
}

pub fn pointer_capture_new() -> SrxPointerCapturePod {
    // SAFETY: Pure value constructor matching `pn_widgets.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_input__pointer_capture_new()
    }
}

pub fn pointer_capture_begin(
    cap: &mut SrxPointerCapturePod,
    owner_id: u64,
    button: u8,
    x: i32,
    y: i32,
) -> bool {
    // SAFETY: Mutable reference is non-null, aligned, and uniquely borrowed.
    #[allow(unsafe_code)]
    unsafe {
        sn_input__pointer_capture_begin(cap, owner_id, button, x, y) != 0
    }
}

pub fn pointer_capture_update_move(cap: &mut SrxPointerCapturePod, x: i32, y: i32) -> bool {
    // SAFETY: Mutable reference is non-null, aligned, and uniquely borrowed.
    #[allow(unsafe_code)]
    unsafe {
        sn_input__pointer_capture_update_move(cap, x, y) != 0
    }
}

pub fn pointer_capture_end(cap: &mut SrxPointerCapturePod) -> SrxPointerEndOut {
    // SAFETY: Mutable reference is non-null, aligned, and uniquely borrowed.
    #[allow(unsafe_code)]
    unsafe {
        sn_input__pointer_capture_end(cap)
    }
}

pub fn pointer_capture_cancel(cap: &mut SrxPointerCapturePod) -> SrxPointerEndOut {
    // SAFETY: Mutable reference is non-null, aligned, and uniquely borrowed.
    #[allow(unsafe_code)]
    unsafe {
        sn_input__pointer_capture_cancel(cap)
    }
}

pub fn pointer_capture_on_safety_modal_mounted(
    cap: &mut SrxPointerCapturePod,
    mount_ms: u64,
) -> SrxPointerEndOut {
    // SAFETY: Mutable reference is non-null, aligned, and uniquely borrowed.
    #[allow(unsafe_code)]
    unsafe {
        sn_input__pointer_capture_on_safety_modal_mounted(cap, mount_ms)
    }
}

pub fn pointer_capture_on_safety_modal_closed(cap: &mut SrxPointerCapturePod) -> bool {
    // SAFETY: Mutable reference is non-null, aligned, and uniquely borrowed.
    #[allow(unsafe_code)]
    unsafe {
        sn_input__pointer_capture_on_safety_modal_closed(cap) != 0
    }
}

pub fn pointer_capture_allow_modal_confirm(
    cap: &mut SrxPointerCapturePod,
    input: u8,
    now_ms: u64,
) -> bool {
    // SAFETY: Mutable reference is non-null, aligned, and uniquely borrowed.
    #[allow(unsafe_code)]
    unsafe {
        sn_input__pointer_capture_allow_modal_confirm(cap, input, now_ms) != 0
    }
}

pub fn esc_precedence_resolve(
    has_unminimized_safety_modal: bool,
    focus_inside_safety_modal: bool,
    ime_preedit_active: bool,
    transient_popover_open: bool,
    filter_or_selection_active: bool,
    has_dismissible_overlay: bool,
) -> u8 {
    // SAFETY: Pure scalar value function matching `pn_widgets.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_input__esc_precedence_resolve(
            u8::from(has_unminimized_safety_modal),
            u8::from(focus_inside_safety_modal),
            u8::from(ime_preedit_active),
            u8::from(transient_popover_open),
            u8::from(filter_or_selection_active),
            u8::from(has_dismissible_overlay),
        )
    }
}

pub fn split_ratio_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_widgets_split_ratio_verify()
    }
}

pub fn split_clamp_ratio_bp(ratio_bp: u32) -> u32 {
    // SAFETY: Pure scalar value function matching `pn_widgets.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_split_ratio__split_clamp_ratio_bp(ratio_bp)
    }
}

pub fn split_ratio_new(direction: u8, ratio_bp: u32, gap_px: u32) -> SrxSplitRatioPod {
    // SAFETY: Pure scalar value constructor matching `pn_widgets.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_split_ratio__split_ratio_new(direction, ratio_bp, gap_px)
    }
}

pub fn split_ratio_effective_bp(kernel: &SrxSplitRatioPod) -> u32 {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_split_ratio__split_ratio_effective_bp(kernel)
    }
}

pub fn split_ratio_set_preview(kernel: &mut SrxSplitRatioPod, ratio_bp: u32) -> u32 {
    // SAFETY: Mutable reference is non-null, aligned, and uniquely borrowed.
    #[allow(unsafe_code)]
    unsafe {
        sn_split_ratio__split_ratio_set_preview(kernel, ratio_bp)
    }
}

pub fn split_ratio_commit_preview(kernel: &mut SrxSplitRatioPod) -> u32 {
    // SAFETY: Mutable reference is non-null, aligned, and uniquely borrowed.
    #[allow(unsafe_code)]
    unsafe {
        sn_split_ratio__split_ratio_commit_preview(kernel)
    }
}

pub fn split_ratio_revert_preview(kernel: &mut SrxSplitRatioPod) -> u32 {
    // SAFETY: Mutable reference is non-null, aligned, and uniquely borrowed.
    #[allow(unsafe_code)]
    unsafe {
        sn_split_ratio__split_ratio_revert_preview(kernel)
    }
}

pub fn split_ratio_nudge_bp(kernel: &mut SrxSplitRatioPod, delta_bp: i32) -> u32 {
    // SAFETY: Mutable reference is non-null, aligned, and uniquely borrowed.
    #[allow(unsafe_code)]
    unsafe {
        sn_split_ratio__split_ratio_nudge_bp(kernel, delta_bp)
    }
}
