/*
 * Wave 2 Prangri retained widget geometry and ranking harness (strict ISO C11).
 * Verifies wave2/widgets/widgets.sn generated C11 under -fsanitize=undefined
 * against the Rust bootstrap oracle (pn-widgets).
 */

#include "widgets.h"

#include <limits.h>
#include <stdint.h>
#include <stdio.h>

_Static_assert(SRX_ABI_VERSION == 1u, "SRX_ABI_VERSION mismatch");
_Static_assert(sizeof(srx_ViewportScrollState_t) == 16u, "ViewportScrollState size");
_Static_assert(sizeof(srx_ScrollbarThumbPod_t) == 16u, "ScrollbarThumbPod size");
_Static_assert(sizeof(srx_DiffSummaryPod_t) == 32u, "DiffSummaryPod size");
_Static_assert(sizeof(srx_PaletteSelectionState_t) == 16u, "PaletteSelectionState size");
_Static_assert(sizeof(srx_FuzzyScoreState_t) == 16u, "FuzzyScoreState size");
_Static_assert(sizeof(srx_TileCellPod_t) == 16u, "TileCellPod size");

static int check_viewport(void) {
    srx_ViewportScrollState_t st = sn_viewport_init(160000u, 400u);
    if (sn_viewport_max_scroll(st) != 159600u) {
        fprintf(stderr, "viewport max_scroll mismatch\n");
        return 1;
    }

    srx_ViewportScrollState_t s_neg = sn_viewport_scroll_by(st, -500);
    if (s_neg.scroll_y_px != 0u) {
        fprintf(stderr, "viewport negative clamp mismatch\n");
        return 1;
    }

    srx_ViewportScrollState_t s_max = sn_viewport_scroll_by(st, 999999);
    if (s_max.scroll_y_px != 159600u) {
        fprintf(stderr, "viewport max clamp mismatch\n");
        return 1;
    }

    srx_ViewportScrollState_t s_min_i = sn_viewport_scroll_by(st, INT32_MIN);
    if (s_min_i.scroll_y_px != 0u) {
        fprintf(stderr, "viewport INT32_MIN clamp mismatch\n");
        return 1;
    }

    /* ensure_line_visible: below, inside, above */
    srx_ViewportScrollState_t s_below = sn_viewport_ensure_line_visible(st, 800u, 16u);
    if (s_below.scroll_y_px != 416u) {
        fprintf(stderr, "viewport ensure below mismatch: %u\n", s_below.scroll_y_px);
        return 1;
    }
    srx_ViewportScrollState_t s_inside = sn_viewport_ensure_line_visible(s_below, 500u, 16u);
    if (s_inside.scroll_y_px != 416u) {
        fprintf(stderr, "viewport ensure inside moved scroll\n");
        return 1;
    }
    srx_ViewportScrollState_t s_above = sn_viewport_ensure_line_visible(s_inside, 128u, 16u);
    if (s_above.scroll_y_px != 128u) {
        fprintf(stderr, "viewport ensure above mismatch: %u\n", s_above.scroll_y_px);
        return 1;
    }

    /* scrollbar thumb hidden when content fits */
    srx_ViewportScrollState_t fits = sn_viewport_init(200u, 400u);
    if (sn_viewport_scrollbar_thumb(fits, 0, 0, 100u, 400u).visible != 0u) {
        fprintf(stderr, "scrollbar should be hidden when content fits\n");
        return 1;
    }

    /* scrollbar thumb clamped to >= 16px and tracks bottom travel */
    srx_ScrollbarThumbPod_t top = sn_viewport_scrollbar_thumb(st, 10, 20, 200u, 400u);
    if (top.visible != 1u || top.bar_x != 204 || top.thumb_y != 20 || top.thumb_h != 16u) {
        fprintf(stderr, "scrollbar top mismatch: vis=%u x=%d y=%d h=%u\n",
            top.visible, top.bar_x, top.thumb_y, top.thumb_h);
        return 1;
    }
    srx_ScrollbarThumbPod_t bot = sn_viewport_scrollbar_thumb(s_max, 10, 20, 200u, 400u);
    if (bot.visible != 1u || bot.thumb_y != 404 || bot.thumb_h != 16u) {
        fprintf(stderr, "scrollbar bottom mismatch: y=%d h=%u\n", bot.thumb_y, bot.thumb_h);
        return 1;
    }
    return 0;
}

static int check_diff_and_palette(void) {
    if (sn_diff_line_sigil_ascii(SRX_DIFFLINEKIND_DIFFCONTEXT) != ' '
        || sn_diff_line_sigil_ascii(SRX_DIFFLINEKIND_DIFFADDED) != '+'
        || sn_diff_line_sigil_ascii(SRX_DIFFLINEKIND_DIFFREMOVED) != '-'
        || sn_diff_line_sigil_ascii(SRX_DIFFLINEKIND_DIFFHUNKHEADER) != '@') {
        fprintf(stderr, "diff sigil mismatch\n");
        return 1;
    }

    srx_DiffSummaryPod_t sum = sn_diff_summary_init();
    sum = sn_diff_summary_record(sum, SRX_DIFFLINEKIND_DIFFHUNKHEADER);
    sum = sn_diff_summary_record(sum, SRX_DIFFLINEKIND_DIFFADDED);
    sum = sn_diff_summary_record(sum, SRX_DIFFLINEKIND_DIFFADDED);
    sum = sn_diff_summary_record(sum, SRX_DIFFLINEKIND_DIFFREMOVED);
    sum = sn_diff_summary_record(sum, SRX_DIFFLINEKIND_DIFFCONTEXT);
    if (sum.hunks != 1ull || sum.additions != 2ull || sum.deletions != 1ull || sum.context_lines != 1ull) {
        fprintf(stderr, "diff summary mismatch\n");
        return 1;
    }

    /* Empty palette is a no-op */
    srx_PaletteSelectionState_t empty = sn_palette_init(0u, 2u);
    if (sn_palette_move_down(empty).selected != 0u || sn_palette_move_up(empty).selected != 0u) {
        fprintf(stderr, "empty palette moved selection\n");
        return 1;
    }

    /* Roving wrap and scroll window */
    srx_PaletteSelectionState_t p = sn_palette_init(3u, 2u);
    p = sn_palette_move_down(p);
    if (p.selected != 1u || p.scroll_top != 0u) { fprintf(stderr, "pal down 1\n"); return 1; }
    p = sn_palette_move_down(p);
    if (p.selected != 2u || p.scroll_top != 1u) { fprintf(stderr, "pal down 2\n"); return 1; }
    p = sn_palette_move_down(p);
    if (p.selected != 0u || p.scroll_top != 0u) { fprintf(stderr, "pal down wrap\n"); return 1; }
    p = sn_palette_move_up(p);
    if (p.selected != 2u || p.scroll_top != 1u) { fprintf(stderr, "pal up wrap\n"); return 1; }
    p = sn_palette_move_up(p);
    if (p.selected != 1u || p.scroll_top != 1u) { fprintf(stderr, "pal up 1\n"); return 1; }

    /* fuzzy_score("go", "git_open") == 47; fuzzy_score("gi", "git_open") == 43 */
    srx_FuzzyScoreState_t f1 = sn_fuzzy_init();
    f1 = sn_fuzzy_step_match(f1, 0u, 0u);
    f1 = sn_fuzzy_step_match(f1, 4u, 1u);
    if (f1.score != 47 || f1.matched_count != 2u) {
        fprintf(stderr, "fuzzy 'go' mismatch: %d\n", f1.score);
        return 1;
    }
    srx_FuzzyScoreState_t f2 = sn_fuzzy_init();
    f2 = sn_fuzzy_step_match(f2, 0u, 0u);
    f2 = sn_fuzzy_step_match(f2, 1u, 0u);
    if (f2.score != 43 || f2.matched_count != 2u) {
        fprintf(stderr, "fuzzy 'gi' mismatch: %d\n", f2.score);
        return 1;
    }

    /* Overflow hardening: palette scroll_top + max_visible wrap, diff summary saturation, fuzzy saturation */
    srx_PaletteSelectionState_t p_ovf = { 10u, 5u, 4u, UINT32_MAX };
    srx_PaletteSelectionState_t p_ovf_d = sn_palette_move_down(p_ovf);
    if (p_ovf_d.selected != 6u || p_ovf_d.scroll_top != 4u) {
        fprintf(stderr, "palette down u32 overflow wrap: sel=%u top=%u\n", p_ovf_d.selected, p_ovf_d.scroll_top);
        return 1;
    }
    srx_PaletteSelectionState_t p_oob = { 10u, 50u, 0u, 5u };
    srx_PaletteSelectionState_t p_oob_u = sn_palette_move_up(p_oob);
    if (p_oob_u.selected != 9u || p_oob_u.scroll_top != 5u) {
        fprintf(stderr, "palette up oob clamp mismatch: sel=%u top=%u\n", p_oob_u.selected, p_oob_u.scroll_top);
        return 1;
    }
    srx_DiffSummaryPod_t sum_max = { UINT64_MAX, UINT64_MAX, UINT64_MAX, UINT64_MAX };
    sum_max = sn_diff_summary_record(sum_max, SRX_DIFFLINEKIND_DIFFADDED);
    if (sum_max.additions != UINT64_MAX) {
        fprintf(stderr, "diff summary additions wrapped\n");
        return 1;
    }
    srx_FuzzyScoreState_t f_ovf = { INT32_MAX, UINT32_MAX, 1u, 0u, 0u, UINT32_MAX };
    f_ovf = sn_fuzzy_step_match(f_ovf, 0u, 0u);
    if (f_ovf.score != INT32_MAX || f_ovf.matched_count != UINT32_MAX) {
        fprintf(stderr, "fuzzy saturation mismatch: score=%d cnt=%u\n", f_ovf.score, f_ovf.matched_count);
        return 1;
    }
    return 0;
}

static int check_safety_and_tv_tiles(void) {
    if (sn_safety_risk_tag_len(SRX_WIDGETRISKTIER_RISKLOW) != 5u
        || sn_safety_risk_tag_len(SRX_WIDGETRISKTIER_RISKMEDIUM) != 5u
        || sn_safety_risk_tag_len(SRX_WIDGETRISKTIER_RISKHIGH) != 6u
        || sn_safety_risk_tag_len(SRX_WIDGETRISKTIER_RISKBLOCKED) != 6u) {
        fprintf(stderr, "safety risk tag len mismatch\n");
        return 1;
    }

    srx_TileCellPod_t tile = sn_tv_tile_cell_rect(0, 0, 1920u, 1080u, 4u, 2u, 1u, 0u, 2u, 1u, -3, 4);
    if (tile.x != 525 || tile.y != 58 || tile.width != 864u || tile.height != 486u) {
        fprintf(stderr, "tv tile cell rect mismatch: (%d,%d,%u,%u)\n",
            tile.x, tile.y, tile.width, tile.height);
        return 1;
    }
    srx_TileCellPod_t tile_ovf = sn_tv_tile_cell_rect(0, 0, UINT32_MAX, UINT32_MAX, 1u, 1u, UINT32_MAX, UINT32_MAX, 1u, 1u, 0, 0);
    if (tile_ovf.x != INT32_MAX || tile_ovf.y != INT32_MAX) {
        fprintf(stderr, "tv tile cell overflow saturation mismatch: (%d,%d)\n", tile_ovf.x, tile_ovf.y);
        return 1;
    }
    return 0;
}

int main(void) {
    if (check_viewport() != 0) { return 1; }
    if (check_diff_and_palette() != 0) { return 1; }
    if (check_safety_and_tv_tiles() != 0) { return 1; }
    printf("OK wave2/widgets C11 UBSan parity passed\n");
    return 0;
}
