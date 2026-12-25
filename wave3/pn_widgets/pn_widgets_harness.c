#include <stdio.h>
#include "pn_widgets.h"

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

    printf("OK wave3/pn_widgets C11 UBSan parity passed\n");
    return 0;
}
