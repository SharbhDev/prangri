#include <stdio.h>
#include "pn_widgets.h"

static_assert(sizeof(srx_action_list__ActionList32_t) == 1128u, "ActionList32 ABI size");
static_assert(sizeof(srx_action_list__ActionFilterOut32_t) == 132u, "ActionFilterOut32 ABI size");
static_assert(sizeof(srx_action_list__FoldedBuf64_t) == 260u, "FoldedBuf64 ABI size");

static void push_label(srx_action_list__ActionList32_t *list, uint32_t idx, const char *s) {
    for (uint32_t i = 0u; s[i] != '\0'; i++) {
        (void)sn_action_list__action_list_append_label_byte(list, idx, (uint8_t)s[i]);
    }
}

static void push_detail(srx_action_list__ActionList32_t *list, uint32_t idx, const char *s) {
    for (uint32_t i = 0u; s[i] != '\0'; i++) {
        (void)sn_action_list__action_list_append_detail_byte(list, idx, (uint8_t)s[i]);
    }
}

static srx_arr_u8_16_t make_query(const char *s, uint32_t *out_len) {
    srx_arr_u8_16_t q = {{0u}};
    uint32_t n = 0u;
    while (s[n] != '\0' && n < 16u) {
        q.data[n] = (uint8_t)s[n];
        n++;
    }
    *out_len = n;
    return q;
}

int main(void) {
    /* Self-verifying Shulni package entry points */
    if (sn_widgets_viewport_verify() != 1u) {
        fprintf(stderr, "widgets_viewport_verify failed\n");
        return 1;
    }
    if (sn_widgets_diff_verify() != 1u) {
        fprintf(stderr, "widgets_diff_verify failed\n");
        return 1;
    }
    if (sn_widgets_palette_verify() != 1u) {
        fprintf(stderr, "widgets_palette_verify failed\n");
        return 1;
    }

    /* Direct C11 host calls on VirtualViewport128 */
    srx_viewport__VirtualViewport128_t vp = sn_viewport__viewport_new(50u);
    for (uint32_t i = 0u; i < 10u; i++) {
        uint32_t h = (i % 2u == 0u) ? 20u : 10u;
        if (sn_viewport__viewport_push_line(&vp, h) == 0u) {
            fprintf(stderr, "viewport_push_line failed\n");
            return 1;
        }
    }
    if (sn_viewport__viewport_total_height(&vp) != 150u ||
        sn_viewport__viewport_max_scroll(&vp) != 100u) {
        fprintf(stderr, "viewport totals mismatch\n");
        return 1;
    }
    if (sn_viewport__viewport_scroll_by(&vp, 40) != 40u) {
        fprintf(stderr, "viewport scroll_by mismatch\n");
        return 1;
    }
    srx_viewport__VisibleRange_t vr = sn_viewport__viewport_visible_range(&vp);
    if (vr.start_line != 2u || vr.end_line != 6u) {
        fprintf(stderr, "viewport visible_range mismatch: [%u, %u)\n", vr.start_line, vr.end_line);
        return 1;
    }
    srx_viewport__ThumbRect_t th = sn_viewport__viewport_scrollbar_thumb(&vp, 10, 20, 400u, 50u);
    if (th.visible == 0u || th.bar_x != 404 || th.thumb_h < 16u) {
        fprintf(stderr, "viewport scrollbar thumb mismatch\n");
        return 1;
    }

    /* Direct C11 host calls on UnifiedDiff64 */
    srx_diff__UnifiedDiff64_t diff = sn_diff__diff_new();
    sn_diff__diff_push_line(&diff, 3u);
    sn_diff__diff_push_line(&diff, 2u);
    sn_diff__diff_push_line(&diff, 1u);
    sn_diff__diff_push_line(&diff, 1u);
    srx_diff__DiffSummary_t sum = sn_diff__diff_summary(&diff);
    if (sum.hunks != 1u || sum.deletions != 1u || sum.additions != 2u || sum.context_lines != 0u) {
        fprintf(stderr, "diff summary mismatch\n");
        return 1;
    }
    if (sn_diff__diff_sigil(1u) != (uint8_t)'+' ||
        sn_diff__diff_sigil(2u) != (uint8_t)'-' ||
        sn_diff__diff_sigil(3u) != (uint8_t)'@' ||
        sn_diff__diff_sigil(0u) != (uint8_t)' ') {
        fprintf(stderr, "diff sigil mismatch\n");
        return 1;
    }

    /* Direct C11 host calls on Palette32 */
    srx_palette__Palette32_t pal = sn_palette__palette_new(5u);
    uint32_t a = sn_palette__palette_push_empty_item(&pal);
    const char *la = "git_open";
    for (uint32_t i = 0u; la[i] != '\0'; i++) {
        sn_palette__palette_append_label_byte(&pal, a, (uint8_t)la[i]);
    }
    uint32_t b = sn_palette__palette_push_empty_item(&pal);
    const char *lb = "go_top";
    for (uint32_t i = 0u; lb[i] != '\0'; i++) {
        sn_palette__palette_append_label_byte(&pal, b, (uint8_t)lb[i]);
    }
    /* "git_open" scores 47 (+10+15 at 0, +10+12 after '_') vs "go_top" 43 (+10+15 at 0, +10+8 consecutive). */
    srx_arr_u8_16_t q = {{'g', 'o', 0u}};
    if (sn_palette__palette_filter(&pal, q, 2u) != 2u ||
        sn_palette__palette_selected_item(&pal) != a) {
        fprintf(stderr, "palette filter ranking mismatch\n");
        return 1;
    }
    if (sn_palette__palette_move_down(&pal) != 1u ||
        sn_palette__palette_selected_item(&pal) != b) {
        fprintf(stderr, "palette move_down mismatch\n");
        return 1;
    }

    srx_palette__Palette32_t upal = sn_palette__palette_new(5u);
    uint32_t u0 = sn_palette__palette_push_empty_item(&upal);
    const char *ul0 = "Caf\xC3\xA9";
    for (uint32_t i = 0u; ul0[i] != '\0'; i++) {
        sn_palette__palette_append_label_byte(&upal, u0, (uint8_t)ul0[i]);
    }
    uint32_t u1 = sn_palette__palette_push_empty_item(&upal);
    const char *ul1 = "Stra\xC3\x9F" "e";
    for (uint32_t i = 0u; ul1[i] != '\0'; i++) {
        sn_palette__palette_append_label_byte(&upal, u1, (uint8_t)ul1[i]);
    }
    uint32_t u2 = sn_palette__palette_push_empty_item(&upal);
    const char *ul2 = "o\xEF\xAC\x83" "ce";
    for (uint32_t i = 0u; ul2[i] != '\0'; i++) {
        sn_palette__palette_append_label_byte(&upal, u2, (uint8_t)ul2[i]);
    }
    uint32_t uq_len = 0u;
    srx_arr_u8_16_t uq_cafe = make_query("cafe", &uq_len);
    srx_palette__PaletteMatch_t um0 = sn_palette__palette_score_item(&upal, u0, uq_cafe, uq_len);
    srx_arr_u8_16_t uq_ss = make_query("ss", &uq_len);
    srx_palette__PaletteMatch_t um1 = sn_palette__palette_score_item(&upal, u1, uq_ss, uq_len);
    srx_arr_u8_16_t uq_ffi = make_query("ffi", &uq_len);
    srx_palette__PaletteMatch_t um2 = sn_palette__palette_score_item(&upal, u2, uq_ffi, uq_len);
    if (um0.matched == 0u || um0.score != 79 ||
        um1.matched == 0u || um1.score != 35 ||
        um2.matched == 0u || um2.score != 45 ||
        sn_palette__palette_filter(&upal, uq_cafe, 4u) != 1u ||
        sn_palette__palette_selected_item(&upal) != u0) {
        fprintf(stderr, "palette unicode folded scoring mismatch\n");
        return 1;
    }

    if (sn_widgets_safety_wallboard_verify() != 1u) {
        fprintf(stderr, "widgets_safety_wallboard_verify failed\n");
        return 1;
    }
    if (sn_widgets_editor_verify() != 1u) {
        fprintf(stderr, "widgets_editor_verify failed\n");
        return 1;
    }

    /* Direct C11 host calls on SafetyCapsuleState and TvSafeRect */
    srx_safety__SafetyCapsuleState_t card = sn_safety__safety_card_new(2u, 1u);
    if (card.sealed == 0u || card.bg_lut_idx != 24u || card.fg_lut_idx != 25u || card.border_lut_idx != 26u) {
        fprintf(stderr, "direct safety_card_new mismatch\n");
        return 1;
    }
    if (sn_safety__safety_handle_escape_blocked(&card) == 0u || card.esc_hint_visible == 0u) {
        fprintf(stderr, "direct safety escape hint failed\n");
        return 1;
    }
    if (sn_safety__safety_toggle_minimize(&card) == 0u || card.esc_hint_visible != 0u) {
        fprintf(stderr, "direct safety toggle minimize failed\n");
        return 1;
    }
    srx_safety__TvSafeRect_t safe = sn_safety__tv_safe_inset(0, 0, 1920u, 1080u);
    srx_safety__TvSafeRect_t tile = sn_safety__tv_tile_rect(safe, 2u, 2u, 1u, 1u, 1u, 1u, 20, -20);
    if (safe.x != 96 || safe.y != 54 || safe.w != 1728u || safe.h != 972u ||
        tile.x != 966 || tile.y != 534 || tile.w != 864u || tile.h != 486u) {
        fprintf(stderr, "direct tv_safe_inset/tv_tile_rect mismatch\n");
        return 1;
    }

    /* Direct C11 host calls on CodeEditor128 */
    srx_editor__CodeEditor128_t ed = sn_editor__editor_new(32u, 16u);
    if (sn_editor__editor_push_line(&ed, 10u, 0u) == 0u ||
        sn_editor__editor_push_line(&ed, 12u, 1u) == 0u ||
        sn_editor__editor_push_line(&ed, 8u, 0u) == 0u) {
        fprintf(stderr, "direct editor_push_line failed\n");
        return 1;
    }
    (void)sn_editor__editor_set_caret(&ed, 1u, 4u);
    (void)sn_editor__editor_set_ime_preedit(&ed, 1u);
    if (sn_editor__editor_record_edit(&ed) != 0u) {
        fprintf(stderr, "editor buffer_rev must freeze during IME preedit\n");
        return 1;
    }
    srx_editor__EditorPaintStats_t est = sn_editor__editor_paint_stats(&ed);
    if (est.visible_lines != 2u || est.glyph_slab_lines != 1u || est.shaped_run_lines != 1u ||
        est.ime_underline_emitted == 0u) {
        fprintf(stderr, "direct editor_paint_stats mismatch\n");
        return 1;
    }
    (void)sn_editor__editor_set_ime_preedit(&ed, 0u);
    if (sn_editor__editor_record_edit(&ed) != 1u) {
        fprintf(stderr, "editor buffer_rev must advance after IME commit\n");
        return 1;
    }

    /* Regression: editor_paint_stats must not trap on line_height_px == 0 or wrap U32 */
    srx_editor__CodeEditor128_t ed_zero = ed;
    ed_zero.line_height_px = 0u;
    srx_editor__EditorPaintStats_t est_zero = sn_editor__editor_paint_stats(&ed_zero);
    if (est_zero.visible_lines != 0u) {
        fprintf(stderr, "editor_paint_stats line_height=0 must return empty\n");
        return 1;
    }
    srx_editor__CodeEditor128_t ed_big = sn_editor__editor_new(4294967290u, 16u);
    (void)sn_editor__editor_push_line(&ed_big, 8u, 0u);
    (void)sn_editor__editor_push_line(&ed_big, 8u, 1u);
    srx_editor__EditorPaintStats_t est_big = sn_editor__editor_paint_stats(&ed_big);
    if (est_big.visible_lines != 2u) {
        fprintf(stderr, "editor_paint_stats wrapped on large viewport_h_px\n");
        return 1;
    }

    /* Regression: tv_safe_inset must not wrap U32 for vw > u32::MAX / 5 and must saturate I32 */
    srx_safety__TvSafeRect_t big_safe = sn_safety__tv_safe_inset(2147483600, 0, 1000000000u, 1000000000u);
    if (big_safe.w != 900000000u || big_safe.h != 900000000u || big_safe.x != 2147483647) {
        fprintf(stderr, "tv_safe_inset overflow regression: x=%d w=%u h=%u\n", big_safe.x, big_safe.w, big_safe.h);
        return 1;
    }
    srx_safety__TvSafeRect_t big_tile = sn_safety__tv_tile_rect(big_safe, 2u, 2u, 100u, 1u, 100u, 1u, 6, 6);
    if (big_tile.x != 2147483647 || big_tile.w != 4294967295u) {
        fprintf(stderr, "tv_tile_rect overflow regression: x=%d w=%u\n", big_tile.x, big_tile.w);
        return 1;
    }

    /* Regression: viewport_scrollbar_thumb saturates I32 coordinates */
    srx_viewport__ThumbRect_t th_sat = sn_viewport__viewport_scrollbar_thumb(&vp, 2147483600, 2147483640, 400u, 50u);
    if (th_sat.visible == 0u || th_sat.bar_x != 2147483647 || th_sat.thumb_y != 2147483647) {
        fprintf(stderr, "viewport_scrollbar_thumb saturation regression\n");
        return 1;
    }

    if (sn_widgets_action_list_verify() != 1u) {
        fprintf(stderr, "widgets_action_list_verify failed\n");
        return 1;
    }

    /* Direct C23 host calls on ActionList32 */
    srx_action_list__ActionList32_t al = sn_action_list__action_list_new();
    uint32_t i0 = sn_action_list__action_list_push_item(&al, 1u); /* disabled */
    push_label(&al, i0, "Disabled");
    uint32_t i1 = sn_action_list__action_list_push_item(&al, 0u);
    push_label(&al, i1, "Caf\xC3\xA9"); /* Café */
    uint32_t i2 = sn_action_list__action_list_push_item(&al, 1u); /* disabled */
    push_label(&al, i2, "Skip");
    uint32_t i3 = sn_action_list__action_list_push_item(&al, 0u);
    push_label(&al, i3, "Stra\xC3\x9F" "e"); /* Straße */
    uint32_t i4 = sn_action_list__action_list_push_item(&al, 0u);
    push_label(&al, i4, "Menu");
    push_detail(&al, i4, "open \xEF\xAC\x81le"); /* open ﬁle */

    if (al.focus_idx != i1 ||
        sn_action_list__action_list_move_next(&al) != i3 ||
        sn_action_list__action_list_move_next(&al) != i4 ||
        sn_action_list__action_list_move_next(&al) != i1 ||
        sn_action_list__action_list_move_prev(&al) != i4 ||
        sn_action_list__action_list_move_prev(&al) != i3) {
        fprintf(stderr, "action_list roving focus mismatch\n");
        return 1;
    }

    uint32_t qlen = 0u;
    srx_arr_u8_16_t qc = make_query("cafe", &qlen);
    srx_action_list__ActionFilterOut32_t fc = sn_action_list__action_list_filter(&al, qc, qlen);
    if (fc.count != 1u || fc.indices.data[0] != i1) {
        fprintf(stderr, "action_list filter 'cafe' mismatch\n");
        return 1;
    }
    srx_arr_u8_16_t qs = make_query("STRASSE", &qlen);
    srx_action_list__ActionFilterOut32_t fs = sn_action_list__action_list_filter(&al, qs, qlen);
    if (fs.count != 1u || fs.indices.data[0] != i3) {
        fprintf(stderr, "action_list filter 'STRASSE' mismatch\n");
        return 1;
    }
    srx_arr_u8_16_t qf = make_query("file", &qlen);
    srx_action_list__ActionFilterOut32_t ff = sn_action_list__action_list_filter(&al, qf, qlen);
    if (ff.count != 1u || ff.indices.data[0] != i4) {
        fprintf(stderr, "action_list filter 'file' mismatch\n");
        return 1;
    }

    if (sn_widgets_focus_verify() != 1u) {
        fprintf(stderr, "widgets_focus_verify failed\n");
        return 1;
    }
    if (sn_focus__focus_ring_visible(0u, 0u, 0u, 0u, 255u) != 0u ||
        sn_focus__focus_ring_visible(0u, 1u, 0u, 1u, 0u) == 0u ||
        sn_focus__focus_ring_visible(4u, 0u, 0u, 1u, 0u) == 0u ||
        sn_focus__focus_ring_visible(5u, 0u, 2u, 0u, 0u) == 0u) {
        fprintf(stderr, "direct focus_ring_visible mismatch\n");
        return 1;
    }

    _Static_assert(sizeof(srx_input__PointerCapturePod_t) == 48u, "PointerCapturePod ABI size");
    _Static_assert(sizeof(srx_input__PointerEndOut_t) == 16u, "PointerEndOut ABI size");
    _Static_assert(sizeof(srx_split_ratio__SplitRatioPod_t) == 16u, "SplitRatioPod ABI size");

    if (sn_widgets_input_verify() != 1u) {
        fprintf(stderr, "widgets_input_verify failed\n");
        return 1;
    }
    srx_input__PointerCapturePod_t cap = sn_input__pointer_capture_new();
    (void)sn_input__pointer_capture_begin(&cap, 7u, 0u, 0, 0);
    if (sn_input__pointer_capture_update_move(&cap, 2, 1) != 0u ||
        sn_input__pointer_capture_update_move(&cap, 2, 2) == 0u) {
        fprintf(stderr, "direct pointer_capture dead-zone mismatch\n");
        return 1;
    }
    srx_input__PointerEndOut_t aborted = sn_input__pointer_capture_on_safety_modal_mounted(&cap, 500u);
    if (aborted.had_owner == 0u || aborted.owner_id != 7u || aborted.was_dragging != 0u) {
        fprintf(stderr, "direct pointer_capture modal abort mismatch\n");
        return 1;
    }
    if (sn_input__pointer_capture_allow_modal_confirm(&cap, 0u, 799u) != 0u ||
        sn_input__pointer_capture_allow_modal_confirm(&cap, 1u, 800u) != 0u ||
        sn_input__pointer_capture_allow_modal_confirm(&cap, 0u, 800u) == 0u ||
        sn_input__pointer_capture_allow_modal_confirm(&cap, 1u, 801u) == 0u) {
        fprintf(stderr, "direct pointer_capture cooldown mismatch\n");
        return 1;
    }
    (void)sn_input__pointer_capture_on_safety_modal_closed(&cap);
    if (sn_input__esc_precedence_resolve(1u, 0u, 1u, 1u, 1u, 1u) != 0u ||
        sn_input__esc_precedence_resolve(1u, 1u, 1u, 1u, 1u, 1u) != 1u ||
        sn_input__esc_precedence_resolve(0u, 0u, 0u, 1u, 1u, 1u) != 2u ||
        sn_input__esc_precedence_resolve(0u, 0u, 0u, 0u, 1u, 1u) != 3u ||
        sn_input__esc_precedence_resolve(0u, 0u, 0u, 0u, 0u, 1u) != 4u ||
        sn_input__esc_precedence_resolve(0u, 0u, 0u, 0u, 0u, 0u) != 5u) {
        fprintf(stderr, "direct esc_precedence_resolve mismatch\n");
        return 1;
    }

    if (sn_widgets_split_ratio_verify() != 1u) {
        fprintf(stderr, "widgets_split_ratio_verify failed\n");
        return 1;
    }
    srx_split_ratio__SplitRatioPod_t sr = sn_split_ratio__split_ratio_new(0u, 5000u, 4u);
    if (sn_split_ratio__split_ratio_set_preview(&sr, 12000u) != 9500u ||
        sn_split_ratio__split_ratio_effective_bp(&sr) != 9500u ||
        sn_split_ratio__split_ratio_revert_preview(&sr) != 5000u ||
        sn_split_ratio__split_ratio_nudge_bp(&sr, -100000) != 500u ||
        sn_split_ratio__split_ratio_nudge_bp(&sr, 100000) != 9500u) {
        fprintf(stderr, "direct split_ratio mismatch\n");
        return 1;
    }

    srx_viewport__VirtualViewport128_t vp_sat = sn_viewport__viewport_new(UINT32_MAX);
    (void)sn_viewport__viewport_push_line(&vp_sat, 2147483647u);
    (void)sn_viewport__viewport_push_line(&vp_sat, 2147483647u);
    (void)sn_viewport__viewport_push_line(&vp_sat, 1u);
    (void)sn_viewport__viewport_push_line(&vp_sat, 100u);
    srx_viewport__VisibleRange_t vr_sat = sn_viewport__viewport_visible_range(&vp_sat);
    if (vr_sat.start_line != 0u || vr_sat.end_line != 4u) {
        fprintf(stderr, "saturated viewport_visible_range mismatch\n");
        return 1;
    }
    vp_sat.line_count = 999u;
    if (sn_viewport__viewport_visible_range(&vp_sat).end_line > 128u) {
        fprintf(stderr, "forged viewport line_count not clamped\n");
        return 1;
    }

    srx_editor__CodeEditor128_t ed_sat = sn_editor__editor_new(32u, 16u);
    (void)sn_editor__editor_push_line(&ed_sat, 8u, 0u);
    ed_sat.buffer_rev = UINT64_MAX;
    if (sn_editor__editor_record_edit(&ed_sat) != UINT64_MAX) {
        fprintf(stderr, "editor buffer_rev saturation failed\n");
        return 1;
    }
    ed_sat.line_count = 999u;
    if (sn_editor__editor_set_selection(&ed_sat, 1u, 128u, 0u) != 0u) {
        fprintf(stderr, "forged editor line_count accepted line 128\n");
        return 1;
    }

    srx_diff__UnifiedDiff64_t df = sn_diff__diff_new();
    df.summary.additions = UINT32_MAX;
    df.summary.deletions = UINT32_MAX;
    df.summary.hunks = UINT32_MAX;
    df.summary.context_lines = UINT32_MAX;
    (void)sn_diff__diff_push_line(&df, 1u);
    (void)sn_diff__diff_push_line(&df, 2u);
    (void)sn_diff__diff_push_line(&df, 3u);
    (void)sn_diff__diff_push_line(&df, 0u);
    srx_diff__DiffSummary_t ds = sn_diff__diff_summary(&df);
    if (ds.additions != UINT32_MAX || ds.deletions != UINT32_MAX ||
        ds.hunks != UINT32_MAX || ds.context_lines != UINT32_MAX) {
        fprintf(stderr, "diff summary saturation failed\n");
        return 1;
    }

    printf("OK wave3/pn_widgets C23 UBSan parity passed\n");
    return 0;
}
