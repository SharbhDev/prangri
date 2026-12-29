#include <stdio.h>
#include "pn_layout.h"

int main(void) {
    /* Self-verifying Shulni package entry points */
    if (sn_layout_ver_surf_36_text_verify() != 1u) {
        fprintf(stderr, "layout_ver_surf_36_text_verify failed\n");
        return 1;
    }
    if (sn_layout_ver_surf_36_heights_verify() != 1u) {
        fprintf(stderr, "layout_ver_surf_36_heights_verify failed\n");
        return 1;
    }
    if (sn_layout_g12_flex_split_verify() != 1u) {
        fprintf(stderr, "layout_g12_flex_split_verify failed\n");
        return 1;
    }

    /* Direct C11 host calls on UTF-8 text offsets, classification, and wrapping */
    srx_text__Utf8Line256_t line = sn_text__line_new();
    const uint8_t sample[] = {'A', 0xF0u, 0x9Fu, 0x9Au, 0x80u, 0xE6u, 0x97u, 0xA5u};
    for (uint32_t i = 0u; i < 8u; i++) {
        if (sn_text__line_push_byte(&line, sample[i]) == 0u) {
            fprintf(stderr, "line_push_byte failed\n");
            return 1;
        }
    }
    if (sn_text__classify_line(&line) != 1u) {
        fprintf(stderr, "classify_line mismatch\n");
        return 1;
    }
    if (sn_text__display_cell_width(0x65E5u) != 2u || sn_text__display_cell_width(0x0301u) != 0u) {
        fprintf(stderr, "display_cell_width mismatch\n");
        return 1;
    }
    if (sn_text__display_cell_width(0x00ADu) != 0u ||
        sn_text__display_cell_width(0x1100u) != 2u ||
        sn_text__display_cell_width(0x20000u) != 2u ||
        sn_text__display_cell_width(0xF0000u) != 1u) {
        fprintf(stderr, "extended display_cell_width mismatch\n");
        return 1;
    }
    srx_text__Utf8Line256_t comb_line = sn_text__line_new();
    const uint8_t comb_sample[] = {0xE6u, 0xBCu, 0xA2u, 0xCCu, 0x81u, 'a'};
    for (uint32_t i = 0u; i < 6u; i++) {
        if (sn_text__line_push_byte(&comb_line, comb_sample[i]) == 0u) {
            fprintf(stderr, "comb line_push_byte failed\n");
            return 1;
        }
    }
    srx_text__WrapSpans32_t comb_spans = sn_text__wrap_line_cells(&comb_line, 1u);
    if (comb_spans.count != 2u ||
        comb_spans.starts.data[0] != 0u || comb_spans.ends.data[0] != 5u ||
        comb_spans.starts.data[1] != 5u || comb_spans.ends.data[1] != 6u) {
        fprintf(stderr, "combining wrap_line_cells mismatch\n");
        return 1;
    }
    srx_text__OffsetResult_t split = sn_text__utf16_to_byte_offset(&line, 2u);
    srx_text__OffsetResult_t ok_u16 = sn_text__utf16_to_byte_offset(&line, 3u);
    if (split.found != 0u || ok_u16.found == 0u || ok_u16.offset != 5u) {
        fprintf(stderr, "utf16_to_byte_offset surrogate guard mismatch\n");
        return 1;
    }
    srx_text__WrapSpans32_t spans = sn_text__wrap_line_cells(&line, 3u);
    if (spans.count != 2u || spans.starts.data[0] != 0u || spans.ends.data[0] != 5u ||
        spans.starts.data[1] != 5u || spans.ends.data[1] != 8u) {
        fprintf(stderr, "wrap_line_cells mismatch\n");
        return 1;
    }

    /* Direct C11 host calls on HeightIndex128 */
    srx_heights__HeightIndex128_t hi = sn_heights__height_index_new();
    const uint32_t hs[] = {20u, 0u, 10u, 30u};
    for (uint32_t i = 0u; i < 4u; i++) {
        if (sn_heights__height_index_push(&hi, hs[i]) == 0u) {
            fprintf(stderr, "height_index_push failed\n");
            return 1;
        }
    }
    srx_heights__LineAtYResult_t hit = sn_heights__height_index_line_at_y(&hi, 20u);
    if (sn_heights__height_index_total(&hi) != 60u ||
        hit.found == 0u || hit.line_idx != 2u || hit.offset_in_line != 0u) {
        fprintf(stderr, "height_index_line_at_y zero-height mismatch\n");
        return 1;
    }
    srx_heights__LineRange_t vr = sn_heights__height_index_visible_range(&hi, 15u, 20u);
    if (vr.start != 0u || vr.end != 4u) {
        fprintf(stderr, "height_index_visible_range mismatch\n");
        return 1;
    }

    /* Direct C11 host calls on SplitOut8 (3-pane split with gap=4) */
    srx_flex__SplitRect_t rect = {0, 0, 1008u, 600u};
    srx_arr_u32_8_t w = {{250u, 500u, 250u, 0u}};
    srx_flex__SplitOut8_t out = sn_flex__split_pane_rects_8(rect, 0u, w, 3u, 4u);
    if (out.count != 3u || out.width.data[0] != 250u || out.width.data[1] != 500u ||
        out.width.data[2] != 250u || out.x.data[1] != 254 || out.x.data[2] != 758) {
        fprintf(stderr, "split_pane_rects_8 mismatch\n");
        return 1;
    }

    /* Extreme split coordinates and widths must not overflow cursor or span+gap. */
    srx_flex__SplitRect_t huge_rect = {2147483640, -100, 0xFFFFFFFFu, 600u};
    srx_arr_u32_8_t hw = {{500u, 500u, 0u}};
    srx_flex__SplitOut8_t huge_out = sn_flex__split_pane_rects_8(huge_rect, 0u, hw, 2u, 100u);
    if (huge_out.count != 2u || huge_out.x.data[1] != 2147483647
        || huge_out.width.data[0] != 0u || huge_out.width.data[1] != 0u) {
        fprintf(stderr, "split_pane_rects_8 cursor clamp failed\n");
        return 1;
    }

    /* Clamped extents keep siblings adjacent and bounded by INT32_MAX + 1. */
    srx_flex__SplitRect_t wide_rect = {0, 0, 0xFFFFFFFFu, 100u};
    srx_arr_u32_8_t ww = {{330u, 330u, 340u, 0u}};
    srx_flex__SplitOut8_t wide_out = sn_flex__split_pane_rects_8(wide_rect, 0u, ww, 3u, 0u);
    if (wide_out.count != 3u
        || (int64_t)wide_out.x.data[1] != (int64_t)wide_out.x.data[0] + (int64_t)wide_out.width.data[0]
        || (int64_t)wide_out.x.data[2] != (int64_t)wide_out.x.data[1] + (int64_t)wide_out.width.data[1]
        || (uint64_t)wide_out.width.data[0] + (uint64_t)wide_out.width.data[1]
               + (uint64_t)wide_out.width.data[2]
               != 2147483648ULL) {
        fprintf(stderr, "split_pane_rects_8 wide extent clamp failed\n");
        return 1;
    }

    srx_flex__SplitRect_t near_max_rect = {2147483637, 0, 100u, 100u};
    srx_flex__SplitOut8_t near_out = sn_flex__split_pane_rects_8(near_max_rect, 0u, hw, 2u, 0u);
    if (near_out.count != 2u || near_out.x.data[0] != 2147483637 || near_out.x.data[1] != 2147483642
        || near_out.width.data[0] != 5u || near_out.width.data[1] != 6u) {
        fprintf(stderr, "split_pane_rects_8 near-max clamp failed\n");
        return 1;
    }

    srx_flex__SplitRect_t neg_wide_rect = {-1000000000, 0, 0xFFFFFFFFu, 100u};
    srx_arr_u32_8_t nw = {{750u, 250u, 0u}};
    srx_flex__SplitOut8_t neg_wide_out = sn_flex__split_pane_rects_8(neg_wide_rect, 0u, nw, 2u, 0u);
    if (neg_wide_out.count != 2u || neg_wide_out.x.data[0] != -1000000000
        || neg_wide_out.width.data[0] != 2360612736u || neg_wide_out.x.data[1] != 1360612736
        || neg_wide_out.width.data[1] != 786870912u) {
        fprintf(stderr, "split_pane_rects_8 negative wide clamp failed\n");
        return 1;
    }

    /* Negative origin split must preserve negative coordinates cleanly. */
    srx_flex__SplitRect_t neg_rect = {-100, 0, 100u, 50u};
    srx_flex__SplitOut8_t neg_out = sn_flex__split_pane_rects_8(neg_rect, 0u, hw, 2u, 4u);
    if (neg_out.count != 2u || neg_out.x.data[0] != -100 || neg_out.x.data[1] != -48) {
        fprintf(stderr, "split_pane_rects_8 negative origin failed\n");
        return 1;
    }

    /* Saturated HeightIndex128 visible_range must include trailing lines when viewport covers total. */
    srx_heights__HeightIndex128_t sat = sn_heights__height_index_new();
    if (sn_heights__height_index_push(&sat, 2147483647u) == 0u ||
        sn_heights__height_index_push(&sat, 2147483647u) == 0u ||
        sn_heights__height_index_push(&sat, 1u) == 0u ||
        sn_heights__height_index_push(&sat, 100u) == 0u) {
        fprintf(stderr, "height_index_push failed\n");
        return 1;
    }
    srx_heights__LineRange_t r0 = sn_heights__height_index_visible_range(&sat, 0u, UINT32_MAX);
    srx_heights__LineRange_t r1 = sn_heights__height_index_visible_range(&sat, 10u, UINT32_MAX);
    srx_heights__LineRange_t r2 = sn_heights__height_index_visible_range(&sat, UINT32_MAX, 10u);
    if (r0.start != 0u || r0.end != 4u || r1.start != 0u || r1.end != 4u ||
        r2.start != 0u || r2.end != 0u) {
        fprintf(stderr, "saturated height_index_visible_range failed\n");
        return 1;
    }

    const uint32_t cf_cps[9] = {
        0x0600u, 0x06DDu, 0x070Fu, 0x0890u, 0x08E2u, 0x180Bu, 0xFFF9u, 0x1BCA0u, 0x1D173u
    };
    for (uint32_t i = 0u; i < 9u; ++i) {
        if (sn_text__display_cell_width(cf_cps[i]) != 0u) {
            fprintf(stderr, "PN-ASSURE-03 Cf codepoint 0x%X not zero width\n", cf_cps[i]);
            return 1;
        }
    }
    srx_text__Utf8Line256_t cf_line = sn_text__line_new();
    const uint8_t cf_utf8[6] = {'a', 0xF0u, 0x9Bu, 0xB2u, 0xA0u, 'b'};
    for (uint32_t i = 0u; i < 6u; ++i) {
        (void)sn_text__line_push_byte(&cf_line, cf_utf8[i]);
    }
    if (sn_text__classify_line(&cf_line) != 1u) {
        fprintf(stderr, "PN-ASSURE-03 Cf line not classified as ShapedComplex\n");
        return 1;
    }

    printf("OK wave3/pn_layout C23 UBSan parity passed\n");
    return 0;
}
