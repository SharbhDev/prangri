#ifndef SRX_ABI_WIDGETS_H
#define SRX_ABI_WIDGETS_H

#include <stddef.h>
#include <stdint.h>

#define SRX_ABI_VERSION 1u

#ifndef SRX_STATIC_ASSERT
#if defined(__cplusplus) || (defined(__STDC_VERSION__) && __STDC_VERSION__ >= 202311L)
#define SRX_STATIC_ASSERT(cond, msg) static_assert(cond, msg)
#else
#define SRX_STATIC_ASSERT(cond, msg) _Static_assert(cond, msg)
#endif
#endif

#ifndef SRX_ZERO_INIT
#if defined(__cplusplus) || (defined(__STDC_VERSION__) && __STDC_VERSION__ >= 202311L)
#define SRX_ZERO_INIT {}
#else
#define SRX_ZERO_INIT {0}
#endif
#endif

#ifndef SRX_SLICE_LIT
#ifdef __cplusplus
#define SRX_SLICE_LIT(len_u) srx_slice_t{0u, 0u, (len_u), 0u}
#else
#define SRX_SLICE_LIT(len_u) (srx_slice_t){0u, 0u, (len_u), 0u}
#endif
#endif

#ifdef __cplusplus
extern "C" {
#endif

#ifndef SRX_SLICE_T_DEFINED
#define SRX_SLICE_T_DEFINED
typedef struct srx_slice {
    uint32_t arena_id;
    uint32_t offset;
    uint32_t len;
    uint32_t reserved;
} srx_slice_t;
SRX_STATIC_ASSERT(sizeof(srx_slice_t) == 16u, "srx_slice_t size");
SRX_STATIC_ASSERT(offsetof(srx_slice_t, offset) == 4u, "srx_slice_t offset");
#endif

enum srx_DiffLineKind {
    SRX_DIFFLINEKIND_DIFFCONTEXT = 0u,
    SRX_DIFFLINEKIND_DIFFADDED = 1u,
    SRX_DIFFLINEKIND_DIFFREMOVED = 2u,
    SRX_DIFFLINEKIND_DIFFHUNKHEADER = 3u
};

enum srx_WidgetRiskTier {
    SRX_WIDGETRISKTIER_RISKLOW = 0u,
    SRX_WIDGETRISKTIER_RISKMEDIUM = 1u,
    SRX_WIDGETRISKTIER_RISKHIGH = 2u,
    SRX_WIDGETRISKTIER_RISKBLOCKED = 3u
};

typedef struct srx_ViewportScrollState {
    uint32_t total_height_px;
    uint32_t viewport_h_px;
    uint32_t scroll_y_px;
    uint32_t pad0;
} srx_ViewportScrollState_t;
SRX_STATIC_ASSERT(sizeof(srx_ViewportScrollState_t) == 16u, "srx_ViewportScrollState_t size");
SRX_STATIC_ASSERT(offsetof(srx_ViewportScrollState_t, total_height_px) == 0u, "srx_ViewportScrollState_t.total_height_px");
SRX_STATIC_ASSERT(offsetof(srx_ViewportScrollState_t, viewport_h_px) == 4u, "srx_ViewportScrollState_t.viewport_h_px");
SRX_STATIC_ASSERT(offsetof(srx_ViewportScrollState_t, scroll_y_px) == 8u, "srx_ViewportScrollState_t.scroll_y_px");
SRX_STATIC_ASSERT(offsetof(srx_ViewportScrollState_t, pad0) == 12u, "srx_ViewportScrollState_t.pad0");

typedef struct srx_ScrollbarThumbPod {
    uint8_t visible;
    uint8_t pad0;
    uint16_t pad1;
    int32_t bar_x;
    int32_t thumb_y;
    uint32_t thumb_h;
} srx_ScrollbarThumbPod_t;
SRX_STATIC_ASSERT(sizeof(srx_ScrollbarThumbPod_t) == 16u, "srx_ScrollbarThumbPod_t size");
SRX_STATIC_ASSERT(offsetof(srx_ScrollbarThumbPod_t, visible) == 0u, "srx_ScrollbarThumbPod_t.visible");
SRX_STATIC_ASSERT(offsetof(srx_ScrollbarThumbPod_t, pad0) == 1u, "srx_ScrollbarThumbPod_t.pad0");
SRX_STATIC_ASSERT(offsetof(srx_ScrollbarThumbPod_t, pad1) == 2u, "srx_ScrollbarThumbPod_t.pad1");
SRX_STATIC_ASSERT(offsetof(srx_ScrollbarThumbPod_t, bar_x) == 4u, "srx_ScrollbarThumbPod_t.bar_x");
SRX_STATIC_ASSERT(offsetof(srx_ScrollbarThumbPod_t, thumb_y) == 8u, "srx_ScrollbarThumbPod_t.thumb_y");
SRX_STATIC_ASSERT(offsetof(srx_ScrollbarThumbPod_t, thumb_h) == 12u, "srx_ScrollbarThumbPod_t.thumb_h");

typedef struct srx_DiffSummaryPod {
    uint64_t additions;
    uint64_t deletions;
    uint64_t hunks;
    uint64_t context_lines;
} srx_DiffSummaryPod_t;
SRX_STATIC_ASSERT(sizeof(srx_DiffSummaryPod_t) == 32u, "srx_DiffSummaryPod_t size");
SRX_STATIC_ASSERT(offsetof(srx_DiffSummaryPod_t, additions) == 0u, "srx_DiffSummaryPod_t.additions");
SRX_STATIC_ASSERT(offsetof(srx_DiffSummaryPod_t, deletions) == 8u, "srx_DiffSummaryPod_t.deletions");
SRX_STATIC_ASSERT(offsetof(srx_DiffSummaryPod_t, hunks) == 16u, "srx_DiffSummaryPod_t.hunks");
SRX_STATIC_ASSERT(offsetof(srx_DiffSummaryPod_t, context_lines) == 24u, "srx_DiffSummaryPod_t.context_lines");

typedef struct srx_PaletteSelectionState {
    uint32_t match_count;
    uint32_t selected;
    uint32_t scroll_top;
    uint32_t max_visible;
} srx_PaletteSelectionState_t;
SRX_STATIC_ASSERT(sizeof(srx_PaletteSelectionState_t) == 16u, "srx_PaletteSelectionState_t size");
SRX_STATIC_ASSERT(offsetof(srx_PaletteSelectionState_t, match_count) == 0u, "srx_PaletteSelectionState_t.match_count");
SRX_STATIC_ASSERT(offsetof(srx_PaletteSelectionState_t, selected) == 4u, "srx_PaletteSelectionState_t.selected");
SRX_STATIC_ASSERT(offsetof(srx_PaletteSelectionState_t, scroll_top) == 8u, "srx_PaletteSelectionState_t.scroll_top");
SRX_STATIC_ASSERT(offsetof(srx_PaletteSelectionState_t, max_visible) == 12u, "srx_PaletteSelectionState_t.max_visible");

typedef struct srx_FuzzyScoreState {
    int32_t score;
    uint32_t matched_count;
    uint8_t has_last_match;
    uint8_t pad0;
    uint16_t pad1;
    uint32_t last_match_idx;
} srx_FuzzyScoreState_t;
SRX_STATIC_ASSERT(sizeof(srx_FuzzyScoreState_t) == 16u, "srx_FuzzyScoreState_t size");
SRX_STATIC_ASSERT(offsetof(srx_FuzzyScoreState_t, score) == 0u, "srx_FuzzyScoreState_t.score");
SRX_STATIC_ASSERT(offsetof(srx_FuzzyScoreState_t, matched_count) == 4u, "srx_FuzzyScoreState_t.matched_count");
SRX_STATIC_ASSERT(offsetof(srx_FuzzyScoreState_t, has_last_match) == 8u, "srx_FuzzyScoreState_t.has_last_match");
SRX_STATIC_ASSERT(offsetof(srx_FuzzyScoreState_t, pad0) == 9u, "srx_FuzzyScoreState_t.pad0");
SRX_STATIC_ASSERT(offsetof(srx_FuzzyScoreState_t, pad1) == 10u, "srx_FuzzyScoreState_t.pad1");
SRX_STATIC_ASSERT(offsetof(srx_FuzzyScoreState_t, last_match_idx) == 12u, "srx_FuzzyScoreState_t.last_match_idx");

typedef struct srx_TileCellPod {
    int32_t x;
    int32_t y;
    uint32_t width;
    uint32_t height;
} srx_TileCellPod_t;
SRX_STATIC_ASSERT(sizeof(srx_TileCellPod_t) == 16u, "srx_TileCellPod_t size");
SRX_STATIC_ASSERT(offsetof(srx_TileCellPod_t, x) == 0u, "srx_TileCellPod_t.x");
SRX_STATIC_ASSERT(offsetof(srx_TileCellPod_t, y) == 4u, "srx_TileCellPod_t.y");
SRX_STATIC_ASSERT(offsetof(srx_TileCellPod_t, width) == 8u, "srx_TileCellPod_t.width");
SRX_STATIC_ASSERT(offsetof(srx_TileCellPod_t, height) == 12u, "srx_TileCellPod_t.height");

srx_ViewportScrollState_t sn_viewport_init(uint32_t sn_v_total_height_px, uint32_t sn_v_viewport_h_px);
uint32_t sn_viewport_max_scroll(srx_ViewportScrollState_t sn_v_st);
srx_ViewportScrollState_t sn_viewport_scroll_by(srx_ViewportScrollState_t sn_v_st, int32_t sn_v_delta_px);
srx_ViewportScrollState_t sn_viewport_ensure_line_visible(srx_ViewportScrollState_t sn_v_st, uint32_t sn_v_line_top_px, uint32_t sn_v_line_h_px);
srx_ScrollbarThumbPod_t sn_viewport_scrollbar_thumb(srx_ViewportScrollState_t sn_v_st, int32_t sn_v_bounds_x, int32_t sn_v_bounds_y, uint32_t sn_v_bounds_w, uint32_t sn_v_bounds_h);
uint8_t sn_diff_line_sigil_ascii(uint32_t sn_v_kind);
srx_DiffSummaryPod_t sn_diff_summary_init(void);
srx_DiffSummaryPod_t sn_diff_summary_record(srx_DiffSummaryPod_t sn_v_st, uint32_t sn_v_kind);
srx_PaletteSelectionState_t sn_palette_init(uint32_t sn_v_match_count, uint32_t sn_v_max_visible);
srx_PaletteSelectionState_t sn_palette_move_down(srx_PaletteSelectionState_t sn_v_st);
srx_PaletteSelectionState_t sn_palette_move_up(srx_PaletteSelectionState_t sn_v_st);
srx_FuzzyScoreState_t sn_fuzzy_init(void);
srx_FuzzyScoreState_t sn_fuzzy_step_match(srx_FuzzyScoreState_t sn_v_st, uint32_t sn_v_cand_idx, uint8_t sn_v_prev_is_sep);
uint32_t sn_safety_risk_tag_len(uint32_t sn_v_tier);
srx_TileCellPod_t sn_tv_tile_cell_rect(int32_t sn_v_viewport_x, int32_t sn_v_viewport_y, uint32_t sn_v_viewport_w, uint32_t sn_v_viewport_h, uint32_t sn_v_cols, uint32_t sn_v_rows, uint32_t sn_v_tile_col, uint32_t sn_v_tile_row, uint32_t sn_v_col_span, uint32_t sn_v_row_span, int32_t sn_v_oled_dx, int32_t sn_v_oled_dy);

#ifdef __cplusplus
}
#endif

#endif /* SRX_ABI_WIDGETS_H */
