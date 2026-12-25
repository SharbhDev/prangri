/*
 * Wave 2 Prangri text classification, wrapping, and height index harness (strict ISO C11).
 * Verifies wave2/text/text.sn generated C11 under -fsanitize=undefined
 * against the Rust bootstrap oracle (pn-layout::text).
 */

#include "text.h"

#include <stdint.h>
#include <stdio.h>

_Static_assert(SRX_ABI_VERSION == 1u, "SRX_ABI_VERSION mismatch");
_Static_assert(sizeof(srx_CellWrapState_t) == 16u, "CellWrapState size");
_Static_assert(sizeof(srx_CellWrapStepResult_t) == 24u, "CellWrapStepResult size");
_Static_assert(sizeof(srx_LineYLookupPod_t) == 16u, "LineYLookupPod size");
_Static_assert(sizeof(srx_VisibleRangePod_t) == 8u, "VisibleRangePod size");

static int check_classification_and_width(void) {
    if (sn_text_is_complex_codepoint(0x41u) != 0u
        || sn_text_is_complex_codepoint(0x0301u) != 1u
        || sn_text_is_complex_codepoint(0x0627u) != 1u
        || sn_text_is_complex_codepoint(0x200Du) != 1u
        || sn_text_is_complex_codepoint(0x4E2Du) != 1u
        || sn_text_is_complex_codepoint(0xAC00u) != 1u
        || sn_text_is_complex_codepoint(0x1F680u) != 1u) {
        fprintf(stderr, "text_is_complex_codepoint mismatch\n");
        return 1;
    }

    if (sn_text_display_cell_width(0x41u) != 1u
        || sn_text_display_cell_width(0x00u) != 0u
        || sn_text_display_cell_width(0x7Fu) != 0u
        || sn_text_display_cell_width(0x0301u) != 0u
        || sn_text_display_cell_width(0x200Du) != 0u
        || sn_text_display_cell_width(0x4E2Du) != 2u
        || sn_text_display_cell_width(0x1F680u) != 2u) {
        fprintf(stderr, "text_display_cell_width mismatch\n");
        return 1;
    }
    return 0;
}

static int check_utf_lengths(void) {
    if (sn_text_utf16_len(0x41u) != 1u || sn_text_utf8_len(0x41u) != 1u
        || sn_text_utf16_len(0x00E9u) != 1u || sn_text_utf8_len(0x00E9u) != 2u
        || sn_text_utf16_len(0x4E2Du) != 1u || sn_text_utf8_len(0x4E2Du) != 3u
        || sn_text_utf16_len(0x1F680u) != 2u || sn_text_utf8_len(0x1F680u) != 4u
        || sn_text_utf16_len(0xD800u) != 0u || sn_text_utf8_len(0xD800u) != 0u
        || sn_text_utf16_len(0x110000u) != 0u || sn_text_utf8_len(0x110000u) != 0u) {
        fprintf(stderr, "utf length mismatch\n");
        return 1;
    }
    if (sn_text_is_utf8_cont(0x80u) != 1u
        || sn_text_is_utf8_cont(0xBFu) != 1u
        || sn_text_is_utf8_cont(0xC0u) != 0u
        || sn_text_is_utf8_cont(0x7Fu) != 0u) {
        fprintf(stderr, "utf8 continuation check mismatch\n");
        return 1;
    }
    return 0;
}

static int check_wrap_and_height_index(void) {
    /* "ab中c" with max_cols = 3 */
    srx_CellWrapState_t st = sn_text_wrap_init();
    srx_CellWrapStepResult_t r = sn_text_wrap_step(st, 0x61u, 0u, 3u); /* 'a' */
    if (r.wrapped != 0u || r.state.col_used != 1u) { fprintf(stderr, "wrap 'a'\n"); return 1; }
    r = sn_text_wrap_step(r.state, 0x62u, 1u, 3u); /* 'b' */
    if (r.wrapped != 0u || r.state.col_used != 2u) { fprintf(stderr, "wrap 'b'\n"); return 1; }
    r = sn_text_wrap_step(r.state, 0x4E2Du, 2u, 3u); /* '中' (width 2) wraps at byte 2 */
    if (r.wrapped != 1u || r.emit_end_byte != 2u || r.state.col_used != 2u || r.state.line_start_byte != 2u) {
        fprintf(stderr, "wrap '中' mismatch\n");
        return 1;
    }
    r = sn_text_wrap_step(r.state, 0x63u, 5u, 3u); /* 'c' (width 1) fits on col 2+1=3 */
    if (r.wrapped != 0u || r.state.col_used != 3u) {
        fprintf(stderr, "wrap 'c' mismatch: wrapped=%u col=%u\n", r.wrapped, r.state.col_used);
        return 1;
    }
    r = sn_text_wrap_step(r.state, 0x64u, 6u, 3u); /* 'd' wraps at byte 6 */
    if (r.wrapped != 1u || r.emit_end_byte != 6u || r.state.wraps_emitted != 2u) {
        fprintf(stderr, "wrap 'd' mismatch\n");
        return 1;
    }

    /* Counter saturation on wraps_emitted and col_used */
    srx_CellWrapState_t max_wrap = { 0u, 3u, UINT32_MAX, 0u };
    srx_CellWrapStepResult_t sat_w = sn_text_wrap_step(max_wrap, 0x61u, 10u, 3u);
    if (sat_w.wrapped != 1u || sat_w.state.wraps_emitted != UINT32_MAX) {
        fprintf(stderr, "wraps_emitted saturation mismatch\n");
        return 1;
    }
    srx_CellWrapState_t max_col = { 0u, UINT32_MAX, 0u, 0u };
    srx_CellWrapStepResult_t sat_c = sn_text_wrap_step(max_col, 0x0301u, 11u, UINT32_MAX);
    if (sat_c.wrapped != 0u || sat_c.state.col_used != UINT32_MAX) {
        fprintf(stderr, "col_used saturation mismatch\n");
        return 1;
    }

    srx_LineYLookupPod_t y = sn_text_height_uniform_line_at_y(100000u, 16u, 405u);
    if (y.found != 1u || y.line_idx != 25u || y.offset_in_line_px != 5u) {
        fprintf(stderr, "line_at_y mismatch\n");
        return 1;
    }
    if (sn_text_height_uniform_line_at_y(100000u, 16u, 1600000u).found != 0u) {
        fprintf(stderr, "line_at_y OOB must not be found\n");
        return 1;
    }

    srx_VisibleRangePod_t vr = sn_text_height_uniform_visible_range(100000u, 16u, 320u, 400u);
    if (vr.start_line != 20u || vr.end_line != 45u) {
        fprintf(stderr, "visible_range mismatch: [%u, %u)\n", vr.start_line, vr.end_line);
        return 1;
    }
    srx_VisibleRangePod_t past = sn_text_height_uniform_visible_range(100000u, 16u, 2000000u, 400u);
    if (past.start_line != 0u || past.end_line != 0u) {
        fprintf(stderr, "visible_range past end mismatch\n");
        return 1;
    }
    return 0;
}

int main(void) {
    if (check_classification_and_width() != 0) { return 1; }
    if (check_utf_lengths() != 0) { return 1; }
    if (check_wrap_and_height_index() != 0) { return 1; }
    printf("OK wave2/text C11 UBSan parity passed\n");
    return 0;
}
