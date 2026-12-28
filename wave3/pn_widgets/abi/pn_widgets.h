#ifndef SRX_ABI_PN_WIDGETS_H
#define SRX_ABI_PN_WIDGETS_H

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

typedef struct srx_arr_u8_32 {
    uint8_t data[32u];
} srx_arr_u8_32_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_u8_32_t) == 32u, "srx_arr_u8_32_t size");

typedef struct srx_arr_u8_512 {
    uint8_t data[512u];
} srx_arr_u8_512_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_u8_512_t) == 512u, "srx_arr_u8_512_t size");

typedef struct srx_action_list__ActionList32 {
    uint32_t count;
    uint32_t focus_idx;
    srx_arr_u8_32_t disabled;
    srx_arr_u8_32_t label_lens;
    srx_arr_u8_32_t detail_lens;
    srx_arr_u8_512_t labels;
    srx_arr_u8_512_t details;
} srx_action_list__ActionList32_t;
SRX_STATIC_ASSERT(sizeof(srx_action_list__ActionList32_t) == 1128u, "srx_action_list__ActionList32_t size");
SRX_STATIC_ASSERT(offsetof(srx_action_list__ActionList32_t, count) == 0u, "srx_action_list__ActionList32_t.count");
SRX_STATIC_ASSERT(offsetof(srx_action_list__ActionList32_t, focus_idx) == 4u, "srx_action_list__ActionList32_t.focus_idx");
SRX_STATIC_ASSERT(offsetof(srx_action_list__ActionList32_t, disabled) == 8u, "srx_action_list__ActionList32_t.disabled");
SRX_STATIC_ASSERT(offsetof(srx_action_list__ActionList32_t, label_lens) == 40u, "srx_action_list__ActionList32_t.label_lens");
SRX_STATIC_ASSERT(offsetof(srx_action_list__ActionList32_t, detail_lens) == 72u, "srx_action_list__ActionList32_t.detail_lens");
SRX_STATIC_ASSERT(offsetof(srx_action_list__ActionList32_t, labels) == 104u, "srx_action_list__ActionList32_t.labels");
SRX_STATIC_ASSERT(offsetof(srx_action_list__ActionList32_t, details) == 616u, "srx_action_list__ActionList32_t.details");

typedef struct srx_arr_u32_32 {
    uint32_t data[32u];
} srx_arr_u32_32_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_u32_32_t) == 128u, "srx_arr_u32_32_t size");

typedef struct srx_action_list__ActionFilterOut32 {
    uint32_t count;
    srx_arr_u32_32_t indices;
} srx_action_list__ActionFilterOut32_t;
SRX_STATIC_ASSERT(sizeof(srx_action_list__ActionFilterOut32_t) == 132u, "srx_action_list__ActionFilterOut32_t size");
SRX_STATIC_ASSERT(offsetof(srx_action_list__ActionFilterOut32_t, count) == 0u, "srx_action_list__ActionFilterOut32_t.count");
SRX_STATIC_ASSERT(offsetof(srx_action_list__ActionFilterOut32_t, indices) == 4u, "srx_action_list__ActionFilterOut32_t.indices");

typedef struct srx_arr_u32_64 {
    uint32_t data[64u];
} srx_arr_u32_64_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_u32_64_t) == 256u, "srx_arr_u32_64_t size");

typedef struct srx_action_list__FoldedBuf64 {
    srx_arr_u32_64_t data;
    uint32_t len;
} srx_action_list__FoldedBuf64_t;
SRX_STATIC_ASSERT(sizeof(srx_action_list__FoldedBuf64_t) == 260u, "srx_action_list__FoldedBuf64_t size");
SRX_STATIC_ASSERT(offsetof(srx_action_list__FoldedBuf64_t, data) == 0u, "srx_action_list__FoldedBuf64_t.data");
SRX_STATIC_ASSERT(offsetof(srx_action_list__FoldedBuf64_t, len) == 256u, "srx_action_list__FoldedBuf64_t.len");

typedef struct srx_diff__DiffSummary {
    uint32_t additions;
    uint32_t deletions;
    uint32_t hunks;
    uint32_t context_lines;
} srx_diff__DiffSummary_t;
SRX_STATIC_ASSERT(sizeof(srx_diff__DiffSummary_t) == 16u, "srx_diff__DiffSummary_t size");
SRX_STATIC_ASSERT(offsetof(srx_diff__DiffSummary_t, additions) == 0u, "srx_diff__DiffSummary_t.additions");
SRX_STATIC_ASSERT(offsetof(srx_diff__DiffSummary_t, deletions) == 4u, "srx_diff__DiffSummary_t.deletions");
SRX_STATIC_ASSERT(offsetof(srx_diff__DiffSummary_t, hunks) == 8u, "srx_diff__DiffSummary_t.hunks");
SRX_STATIC_ASSERT(offsetof(srx_diff__DiffSummary_t, context_lines) == 12u, "srx_diff__DiffSummary_t.context_lines");

typedef struct srx_arr_u8_64 {
    uint8_t data[64u];
} srx_arr_u8_64_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_u8_64_t) == 64u, "srx_arr_u8_64_t size");

typedef struct srx_diff__UnifiedDiff64 {
    srx_arr_u8_64_t kinds;
    srx_arr_u8_64_t sigils;
    uint32_t count;
    srx_diff__DiffSummary_t summary;
} srx_diff__UnifiedDiff64_t;
SRX_STATIC_ASSERT(sizeof(srx_diff__UnifiedDiff64_t) == 148u, "srx_diff__UnifiedDiff64_t size");
SRX_STATIC_ASSERT(offsetof(srx_diff__UnifiedDiff64_t, kinds) == 0u, "srx_diff__UnifiedDiff64_t.kinds");
SRX_STATIC_ASSERT(offsetof(srx_diff__UnifiedDiff64_t, sigils) == 64u, "srx_diff__UnifiedDiff64_t.sigils");
SRX_STATIC_ASSERT(offsetof(srx_diff__UnifiedDiff64_t, count) == 128u, "srx_diff__UnifiedDiff64_t.count");
SRX_STATIC_ASSERT(offsetof(srx_diff__UnifiedDiff64_t, summary) == 132u, "srx_diff__UnifiedDiff64_t.summary");

typedef struct srx_editor__EditorPaintStats {
    uint32_t visible_lines;
    uint32_t glyph_slab_lines;
    uint32_t shaped_run_lines;
    uint8_t ime_underline_emitted;
} srx_editor__EditorPaintStats_t;
SRX_STATIC_ASSERT(sizeof(srx_editor__EditorPaintStats_t) == 16u, "srx_editor__EditorPaintStats_t size");
SRX_STATIC_ASSERT(offsetof(srx_editor__EditorPaintStats_t, visible_lines) == 0u, "srx_editor__EditorPaintStats_t.visible_lines");
SRX_STATIC_ASSERT(offsetof(srx_editor__EditorPaintStats_t, glyph_slab_lines) == 4u, "srx_editor__EditorPaintStats_t.glyph_slab_lines");
SRX_STATIC_ASSERT(offsetof(srx_editor__EditorPaintStats_t, shaped_run_lines) == 8u, "srx_editor__EditorPaintStats_t.shaped_run_lines");
SRX_STATIC_ASSERT(offsetof(srx_editor__EditorPaintStats_t, ime_underline_emitted) == 12u, "srx_editor__EditorPaintStats_t.ime_underline_emitted");

typedef struct srx_arr_u32_128 {
    uint32_t data[128u];
} srx_arr_u32_128_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_u32_128_t) == 512u, "srx_arr_u32_128_t size");

typedef struct srx_arr_u8_128 {
    uint8_t data[128u];
} srx_arr_u8_128_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_u8_128_t) == 128u, "srx_arr_u8_128_t size");

typedef struct srx_editor__CodeEditor128 {
    uint32_t line_count;
    uint32_t line_height_px;
    uint32_t viewport_h_px;
    uint32_t scroll_y_px;
    uint32_t caret_line;
    uint32_t caret_col;
    uint8_t has_selection;
    uint32_t sel_line;
    uint32_t sel_col;
    uint8_t ime_preedit_active;
    uint64_t buffer_rev;
    srx_arr_u32_128_t line_lens;
    srx_arr_u8_128_t is_complex;
} srx_editor__CodeEditor128_t;
SRX_STATIC_ASSERT(sizeof(srx_editor__CodeEditor128_t) == 688u, "srx_editor__CodeEditor128_t size");
SRX_STATIC_ASSERT(offsetof(srx_editor__CodeEditor128_t, line_count) == 0u, "srx_editor__CodeEditor128_t.line_count");
SRX_STATIC_ASSERT(offsetof(srx_editor__CodeEditor128_t, line_height_px) == 4u, "srx_editor__CodeEditor128_t.line_height_px");
SRX_STATIC_ASSERT(offsetof(srx_editor__CodeEditor128_t, viewport_h_px) == 8u, "srx_editor__CodeEditor128_t.viewport_h_px");
SRX_STATIC_ASSERT(offsetof(srx_editor__CodeEditor128_t, scroll_y_px) == 12u, "srx_editor__CodeEditor128_t.scroll_y_px");
SRX_STATIC_ASSERT(offsetof(srx_editor__CodeEditor128_t, caret_line) == 16u, "srx_editor__CodeEditor128_t.caret_line");
SRX_STATIC_ASSERT(offsetof(srx_editor__CodeEditor128_t, caret_col) == 20u, "srx_editor__CodeEditor128_t.caret_col");
SRX_STATIC_ASSERT(offsetof(srx_editor__CodeEditor128_t, has_selection) == 24u, "srx_editor__CodeEditor128_t.has_selection");
SRX_STATIC_ASSERT(offsetof(srx_editor__CodeEditor128_t, sel_line) == 28u, "srx_editor__CodeEditor128_t.sel_line");
SRX_STATIC_ASSERT(offsetof(srx_editor__CodeEditor128_t, sel_col) == 32u, "srx_editor__CodeEditor128_t.sel_col");
SRX_STATIC_ASSERT(offsetof(srx_editor__CodeEditor128_t, ime_preedit_active) == 36u, "srx_editor__CodeEditor128_t.ime_preedit_active");
SRX_STATIC_ASSERT(offsetof(srx_editor__CodeEditor128_t, buffer_rev) == 40u, "srx_editor__CodeEditor128_t.buffer_rev");
SRX_STATIC_ASSERT(offsetof(srx_editor__CodeEditor128_t, line_lens) == 48u, "srx_editor__CodeEditor128_t.line_lens");
SRX_STATIC_ASSERT(offsetof(srx_editor__CodeEditor128_t, is_complex) == 560u, "srx_editor__CodeEditor128_t.is_complex");

typedef struct srx_input__PointerCapturePod {
    uint64_t owner_id;
    uint64_t modal_mount_ms;
    uint64_t modal_cooldown_until_ms;
    uint64_t cooldown_rejections;
    int32_t start_x;
    int32_t start_y;
    uint8_t has_owner;
    uint8_t button;
    uint8_t dragging;
    uint8_t modal_active;
    uint8_t fresh_down_after_cooldown;
    uint8_t pad0;
    uint8_t pad1;
    uint8_t pad2;
} srx_input__PointerCapturePod_t;
SRX_STATIC_ASSERT(sizeof(srx_input__PointerCapturePod_t) == 48u, "srx_input__PointerCapturePod_t size");
SRX_STATIC_ASSERT(offsetof(srx_input__PointerCapturePod_t, owner_id) == 0u, "srx_input__PointerCapturePod_t.owner_id");
SRX_STATIC_ASSERT(offsetof(srx_input__PointerCapturePod_t, modal_mount_ms) == 8u, "srx_input__PointerCapturePod_t.modal_mount_ms");
SRX_STATIC_ASSERT(offsetof(srx_input__PointerCapturePod_t, modal_cooldown_until_ms) == 16u, "srx_input__PointerCapturePod_t.modal_cooldown_until_ms");
SRX_STATIC_ASSERT(offsetof(srx_input__PointerCapturePod_t, cooldown_rejections) == 24u, "srx_input__PointerCapturePod_t.cooldown_rejections");
SRX_STATIC_ASSERT(offsetof(srx_input__PointerCapturePod_t, start_x) == 32u, "srx_input__PointerCapturePod_t.start_x");
SRX_STATIC_ASSERT(offsetof(srx_input__PointerCapturePod_t, start_y) == 36u, "srx_input__PointerCapturePod_t.start_y");
SRX_STATIC_ASSERT(offsetof(srx_input__PointerCapturePod_t, has_owner) == 40u, "srx_input__PointerCapturePod_t.has_owner");
SRX_STATIC_ASSERT(offsetof(srx_input__PointerCapturePod_t, button) == 41u, "srx_input__PointerCapturePod_t.button");
SRX_STATIC_ASSERT(offsetof(srx_input__PointerCapturePod_t, dragging) == 42u, "srx_input__PointerCapturePod_t.dragging");
SRX_STATIC_ASSERT(offsetof(srx_input__PointerCapturePod_t, modal_active) == 43u, "srx_input__PointerCapturePod_t.modal_active");
SRX_STATIC_ASSERT(offsetof(srx_input__PointerCapturePod_t, fresh_down_after_cooldown) == 44u, "srx_input__PointerCapturePod_t.fresh_down_after_cooldown");
SRX_STATIC_ASSERT(offsetof(srx_input__PointerCapturePod_t, pad0) == 45u, "srx_input__PointerCapturePod_t.pad0");
SRX_STATIC_ASSERT(offsetof(srx_input__PointerCapturePod_t, pad1) == 46u, "srx_input__PointerCapturePod_t.pad1");
SRX_STATIC_ASSERT(offsetof(srx_input__PointerCapturePod_t, pad2) == 47u, "srx_input__PointerCapturePod_t.pad2");

typedef struct srx_input__PointerEndOut {
    uint64_t owner_id;
    uint8_t had_owner;
    uint8_t was_dragging;
    uint8_t pad0;
    uint8_t pad1;
    uint8_t pad2;
    uint8_t pad3;
    uint8_t pad4;
    uint8_t pad5;
} srx_input__PointerEndOut_t;
SRX_STATIC_ASSERT(sizeof(srx_input__PointerEndOut_t) == 16u, "srx_input__PointerEndOut_t size");
SRX_STATIC_ASSERT(offsetof(srx_input__PointerEndOut_t, owner_id) == 0u, "srx_input__PointerEndOut_t.owner_id");
SRX_STATIC_ASSERT(offsetof(srx_input__PointerEndOut_t, had_owner) == 8u, "srx_input__PointerEndOut_t.had_owner");
SRX_STATIC_ASSERT(offsetof(srx_input__PointerEndOut_t, was_dragging) == 9u, "srx_input__PointerEndOut_t.was_dragging");
SRX_STATIC_ASSERT(offsetof(srx_input__PointerEndOut_t, pad0) == 10u, "srx_input__PointerEndOut_t.pad0");
SRX_STATIC_ASSERT(offsetof(srx_input__PointerEndOut_t, pad1) == 11u, "srx_input__PointerEndOut_t.pad1");
SRX_STATIC_ASSERT(offsetof(srx_input__PointerEndOut_t, pad2) == 12u, "srx_input__PointerEndOut_t.pad2");
SRX_STATIC_ASSERT(offsetof(srx_input__PointerEndOut_t, pad3) == 13u, "srx_input__PointerEndOut_t.pad3");
SRX_STATIC_ASSERT(offsetof(srx_input__PointerEndOut_t, pad4) == 14u, "srx_input__PointerEndOut_t.pad4");
SRX_STATIC_ASSERT(offsetof(srx_input__PointerEndOut_t, pad5) == 15u, "srx_input__PointerEndOut_t.pad5");

typedef struct srx_palette__PaletteMatch {
    uint32_t item_idx;
    int32_t score;
    uint8_t matched;
} srx_palette__PaletteMatch_t;
SRX_STATIC_ASSERT(sizeof(srx_palette__PaletteMatch_t) == 12u, "srx_palette__PaletteMatch_t size");
SRX_STATIC_ASSERT(offsetof(srx_palette__PaletteMatch_t, item_idx) == 0u, "srx_palette__PaletteMatch_t.item_idx");
SRX_STATIC_ASSERT(offsetof(srx_palette__PaletteMatch_t, score) == 4u, "srx_palette__PaletteMatch_t.score");
SRX_STATIC_ASSERT(offsetof(srx_palette__PaletteMatch_t, matched) == 8u, "srx_palette__PaletteMatch_t.matched");

typedef struct srx_arr_i32_32 {
    int32_t data[32u];
} srx_arr_i32_32_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_i32_32_t) == 128u, "srx_arr_i32_32_t size");

typedef struct srx_palette__Palette32 {
    uint32_t item_count;
    srx_arr_u8_512_t labels;
    srx_arr_u8_32_t label_lens;
    uint32_t match_count;
    srx_arr_u32_32_t match_idx;
    srx_arr_i32_32_t match_score;
    uint32_t selected;
    uint32_t max_visible;
} srx_palette__Palette32_t;
SRX_STATIC_ASSERT(sizeof(srx_palette__Palette32_t) == 816u, "srx_palette__Palette32_t size");
SRX_STATIC_ASSERT(offsetof(srx_palette__Palette32_t, item_count) == 0u, "srx_palette__Palette32_t.item_count");
SRX_STATIC_ASSERT(offsetof(srx_palette__Palette32_t, labels) == 4u, "srx_palette__Palette32_t.labels");
SRX_STATIC_ASSERT(offsetof(srx_palette__Palette32_t, label_lens) == 516u, "srx_palette__Palette32_t.label_lens");
SRX_STATIC_ASSERT(offsetof(srx_palette__Palette32_t, match_count) == 548u, "srx_palette__Palette32_t.match_count");
SRX_STATIC_ASSERT(offsetof(srx_palette__Palette32_t, match_idx) == 552u, "srx_palette__Palette32_t.match_idx");
SRX_STATIC_ASSERT(offsetof(srx_palette__Palette32_t, match_score) == 680u, "srx_palette__Palette32_t.match_score");
SRX_STATIC_ASSERT(offsetof(srx_palette__Palette32_t, selected) == 808u, "srx_palette__Palette32_t.selected");
SRX_STATIC_ASSERT(offsetof(srx_palette__Palette32_t, max_visible) == 812u, "srx_palette__Palette32_t.max_visible");

typedef struct srx_safety__SafetyCapsuleState {
    uint32_t risk_tier;
    uint8_t cvd_safe;
    uint8_t minimized;
    uint8_t esc_hint_visible;
    uint8_t sealed;
    uint8_t bg_lut_idx;
    uint8_t fg_lut_idx;
    uint8_t border_lut_idx;
} srx_safety__SafetyCapsuleState_t;
SRX_STATIC_ASSERT(sizeof(srx_safety__SafetyCapsuleState_t) == 12u, "srx_safety__SafetyCapsuleState_t size");
SRX_STATIC_ASSERT(offsetof(srx_safety__SafetyCapsuleState_t, risk_tier) == 0u, "srx_safety__SafetyCapsuleState_t.risk_tier");
SRX_STATIC_ASSERT(offsetof(srx_safety__SafetyCapsuleState_t, cvd_safe) == 4u, "srx_safety__SafetyCapsuleState_t.cvd_safe");
SRX_STATIC_ASSERT(offsetof(srx_safety__SafetyCapsuleState_t, minimized) == 5u, "srx_safety__SafetyCapsuleState_t.minimized");
SRX_STATIC_ASSERT(offsetof(srx_safety__SafetyCapsuleState_t, esc_hint_visible) == 6u, "srx_safety__SafetyCapsuleState_t.esc_hint_visible");
SRX_STATIC_ASSERT(offsetof(srx_safety__SafetyCapsuleState_t, sealed) == 7u, "srx_safety__SafetyCapsuleState_t.sealed");
SRX_STATIC_ASSERT(offsetof(srx_safety__SafetyCapsuleState_t, bg_lut_idx) == 8u, "srx_safety__SafetyCapsuleState_t.bg_lut_idx");
SRX_STATIC_ASSERT(offsetof(srx_safety__SafetyCapsuleState_t, fg_lut_idx) == 9u, "srx_safety__SafetyCapsuleState_t.fg_lut_idx");
SRX_STATIC_ASSERT(offsetof(srx_safety__SafetyCapsuleState_t, border_lut_idx) == 10u, "srx_safety__SafetyCapsuleState_t.border_lut_idx");

typedef struct srx_safety__TvSafeRect {
    int32_t x;
    int32_t y;
    uint32_t w;
    uint32_t h;
} srx_safety__TvSafeRect_t;
SRX_STATIC_ASSERT(sizeof(srx_safety__TvSafeRect_t) == 16u, "srx_safety__TvSafeRect_t size");
SRX_STATIC_ASSERT(offsetof(srx_safety__TvSafeRect_t, x) == 0u, "srx_safety__TvSafeRect_t.x");
SRX_STATIC_ASSERT(offsetof(srx_safety__TvSafeRect_t, y) == 4u, "srx_safety__TvSafeRect_t.y");
SRX_STATIC_ASSERT(offsetof(srx_safety__TvSafeRect_t, w) == 8u, "srx_safety__TvSafeRect_t.w");
SRX_STATIC_ASSERT(offsetof(srx_safety__TvSafeRect_t, h) == 12u, "srx_safety__TvSafeRect_t.h");

typedef struct srx_split_ratio__SplitRatioPod {
    uint32_t ratio_bp;
    uint32_t preview_ratio_bp;
    uint32_t gap_px;
    uint8_t has_preview;
    uint8_t direction;
    uint8_t pad0;
    uint8_t pad1;
} srx_split_ratio__SplitRatioPod_t;
SRX_STATIC_ASSERT(sizeof(srx_split_ratio__SplitRatioPod_t) == 16u, "srx_split_ratio__SplitRatioPod_t size");
SRX_STATIC_ASSERT(offsetof(srx_split_ratio__SplitRatioPod_t, ratio_bp) == 0u, "srx_split_ratio__SplitRatioPod_t.ratio_bp");
SRX_STATIC_ASSERT(offsetof(srx_split_ratio__SplitRatioPod_t, preview_ratio_bp) == 4u, "srx_split_ratio__SplitRatioPod_t.preview_ratio_bp");
SRX_STATIC_ASSERT(offsetof(srx_split_ratio__SplitRatioPod_t, gap_px) == 8u, "srx_split_ratio__SplitRatioPod_t.gap_px");
SRX_STATIC_ASSERT(offsetof(srx_split_ratio__SplitRatioPod_t, has_preview) == 12u, "srx_split_ratio__SplitRatioPod_t.has_preview");
SRX_STATIC_ASSERT(offsetof(srx_split_ratio__SplitRatioPod_t, direction) == 13u, "srx_split_ratio__SplitRatioPod_t.direction");
SRX_STATIC_ASSERT(offsetof(srx_split_ratio__SplitRatioPod_t, pad0) == 14u, "srx_split_ratio__SplitRatioPod_t.pad0");
SRX_STATIC_ASSERT(offsetof(srx_split_ratio__SplitRatioPod_t, pad1) == 15u, "srx_split_ratio__SplitRatioPod_t.pad1");

typedef struct srx_viewport__VisibleRange {
    uint32_t start_line;
    uint32_t end_line;
} srx_viewport__VisibleRange_t;
SRX_STATIC_ASSERT(sizeof(srx_viewport__VisibleRange_t) == 8u, "srx_viewport__VisibleRange_t size");
SRX_STATIC_ASSERT(offsetof(srx_viewport__VisibleRange_t, start_line) == 0u, "srx_viewport__VisibleRange_t.start_line");
SRX_STATIC_ASSERT(offsetof(srx_viewport__VisibleRange_t, end_line) == 4u, "srx_viewport__VisibleRange_t.end_line");

typedef struct srx_viewport__ThumbRect {
    uint8_t visible;
    int32_t bar_x;
    int32_t thumb_y;
    uint32_t thumb_h;
} srx_viewport__ThumbRect_t;
SRX_STATIC_ASSERT(sizeof(srx_viewport__ThumbRect_t) == 16u, "srx_viewport__ThumbRect_t size");
SRX_STATIC_ASSERT(offsetof(srx_viewport__ThumbRect_t, visible) == 0u, "srx_viewport__ThumbRect_t.visible");
SRX_STATIC_ASSERT(offsetof(srx_viewport__ThumbRect_t, bar_x) == 4u, "srx_viewport__ThumbRect_t.bar_x");
SRX_STATIC_ASSERT(offsetof(srx_viewport__ThumbRect_t, thumb_y) == 8u, "srx_viewport__ThumbRect_t.thumb_y");
SRX_STATIC_ASSERT(offsetof(srx_viewport__ThumbRect_t, thumb_h) == 12u, "srx_viewport__ThumbRect_t.thumb_h");

typedef struct srx_arr_u32_129 {
    uint32_t data[129u];
} srx_arr_u32_129_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_u32_129_t) == 516u, "srx_arr_u32_129_t size");

typedef struct srx_viewport__VirtualViewport128 {
    uint32_t line_count;
    srx_arr_u32_129_t prefix;
    uint32_t scroll_y_px;
    uint32_t viewport_h_px;
} srx_viewport__VirtualViewport128_t;
SRX_STATIC_ASSERT(sizeof(srx_viewport__VirtualViewport128_t) == 528u, "srx_viewport__VirtualViewport128_t size");
SRX_STATIC_ASSERT(offsetof(srx_viewport__VirtualViewport128_t, line_count) == 0u, "srx_viewport__VirtualViewport128_t.line_count");
SRX_STATIC_ASSERT(offsetof(srx_viewport__VirtualViewport128_t, prefix) == 4u, "srx_viewport__VirtualViewport128_t.prefix");
SRX_STATIC_ASSERT(offsetof(srx_viewport__VirtualViewport128_t, scroll_y_px) == 520u, "srx_viewport__VirtualViewport128_t.scroll_y_px");
SRX_STATIC_ASSERT(offsetof(srx_viewport__VirtualViewport128_t, viewport_h_px) == 524u, "srx_viewport__VirtualViewport128_t.viewport_h_px");

srx_action_list__ActionList32_t sn_action_list__action_list_new(void);
uint32_t sn_action_list__action_list_push_item(srx_action_list__ActionList32_t * sn_v_list, uint8_t sn_v_disabled);
uint8_t sn_action_list__action_list_append_label_byte(srx_action_list__ActionList32_t * sn_v_list, uint32_t sn_v_idx, uint8_t sn_v_byte);
uint8_t sn_action_list__action_list_append_detail_byte(srx_action_list__ActionList32_t * sn_v_list, uint32_t sn_v_idx, uint8_t sn_v_byte);
uint32_t sn_action_list__action_list_move_next(srx_action_list__ActionList32_t * sn_v_list);
uint32_t sn_action_list__action_list_move_prev(srx_action_list__ActionList32_t * sn_v_list);
typedef struct srx_arr_u8_16 {
    uint8_t data[16u];
} srx_arr_u8_16_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_u8_16_t) == 16u, "srx_arr_u8_16_t size");

srx_action_list__ActionFilterOut32_t sn_action_list__action_list_filter(const srx_action_list__ActionList32_t * sn_v_list, srx_arr_u8_16_t sn_v_query, uint32_t sn_v_query_len);
uint8_t sn_diff__diff_sigil(uint8_t sn_v_kind);
srx_diff__UnifiedDiff64_t sn_diff__diff_new(void);
uint8_t sn_diff__diff_push_line(srx_diff__UnifiedDiff64_t * sn_v_d, uint8_t sn_v_kind);
srx_diff__DiffSummary_t sn_diff__diff_summary(const srx_diff__UnifiedDiff64_t * sn_v_d);
srx_editor__CodeEditor128_t sn_editor__editor_new(uint32_t sn_v_viewport_h_px, uint32_t sn_v_line_height_px);
uint8_t sn_editor__editor_push_line(srx_editor__CodeEditor128_t * sn_v_e, uint32_t sn_v_byte_len, uint8_t sn_v_complex);
uint32_t sn_editor__editor_total_height(const srx_editor__CodeEditor128_t * sn_v_e);
uint32_t sn_editor__editor_max_scroll(const srx_editor__CodeEditor128_t * sn_v_e);
uint32_t sn_editor__editor_scroll_by(srx_editor__CodeEditor128_t * sn_v_e, int32_t sn_v_delta_px);
uint8_t sn_editor__editor_set_caret(srx_editor__CodeEditor128_t * sn_v_e, uint32_t sn_v_line, uint32_t sn_v_col);
uint8_t sn_editor__editor_set_selection(srx_editor__CodeEditor128_t * sn_v_e, uint8_t sn_v_has_sel, uint32_t sn_v_line, uint32_t sn_v_col);
uint8_t sn_editor__editor_set_ime_preedit(srx_editor__CodeEditor128_t * sn_v_e, uint8_t sn_v_active);
uint64_t sn_editor__editor_record_edit(srx_editor__CodeEditor128_t * sn_v_e);
srx_editor__EditorPaintStats_t sn_editor__editor_paint_stats(const srx_editor__CodeEditor128_t * sn_v_e);
uint8_t sn_focus__focus_ring_visible(uint8_t sn_v_profile, uint8_t sn_v_is_high_contrast, uint8_t sn_v_modality, uint8_t sn_v_is_editable_text, uint8_t sn_v_trigger_modality);
srx_input__PointerCapturePod_t sn_input__pointer_capture_new(void);
uint8_t sn_input__pointer_capture_begin(srx_input__PointerCapturePod_t * sn_v_c, uint64_t sn_v_owner_id, uint8_t sn_v_button, int32_t sn_v_x, int32_t sn_v_y);
uint8_t sn_input__pointer_capture_update_move(srx_input__PointerCapturePod_t * sn_v_c, int32_t sn_v_x, int32_t sn_v_y);
srx_input__PointerEndOut_t sn_input__pointer_capture_end(srx_input__PointerCapturePod_t * sn_v_c);
srx_input__PointerEndOut_t sn_input__pointer_capture_cancel(srx_input__PointerCapturePod_t * sn_v_c);
srx_input__PointerEndOut_t sn_input__pointer_capture_on_safety_modal_mounted(srx_input__PointerCapturePod_t * sn_v_c, uint64_t sn_v_mount_ms);
uint8_t sn_input__pointer_capture_on_safety_modal_closed(srx_input__PointerCapturePod_t * sn_v_c);
uint8_t sn_input__pointer_capture_allow_modal_confirm(srx_input__PointerCapturePod_t * sn_v_c, uint8_t sn_v_input, uint64_t sn_v_now_ms);
uint8_t sn_input__esc_precedence_resolve(uint8_t sn_v_has_unminimized_safety_modal, uint8_t sn_v_focus_inside_safety_modal, uint8_t sn_v_ime_preedit_active, uint8_t sn_v_transient_popover_open, uint8_t sn_v_filter_or_selection_active, uint8_t sn_v_has_dismissible_overlay);
srx_palette__Palette32_t sn_palette__palette_new(uint32_t sn_v_max_visible);
uint32_t sn_palette__palette_push_empty_item(srx_palette__Palette32_t * sn_v_p);
uint8_t sn_palette__palette_append_label_byte(srx_palette__Palette32_t * sn_v_p, uint32_t sn_v_item_idx, uint8_t sn_v_b);
srx_palette__PaletteMatch_t sn_palette__palette_score_item(const srx_palette__Palette32_t * sn_v_p, uint32_t sn_v_item_idx, srx_arr_u8_16_t sn_v_query, uint32_t sn_v_qlen);
uint32_t sn_palette__palette_filter(srx_palette__Palette32_t * sn_v_p, srx_arr_u8_16_t sn_v_query, uint32_t sn_v_qlen);
uint32_t sn_palette__palette_move_down(srx_palette__Palette32_t * sn_v_p);
uint32_t sn_palette__palette_move_up(srx_palette__Palette32_t * sn_v_p);
uint32_t sn_palette__palette_selected_item(const srx_palette__Palette32_t * sn_v_p);
uint32_t sn_safety__safety_risk_tag_len(uint32_t sn_v_risk_tier);
srx_safety__SafetyCapsuleState_t sn_safety__safety_card_new(uint32_t sn_v_risk_tier, uint8_t sn_v_cvd_safe);
uint8_t sn_safety__safety_toggle_minimize(srx_safety__SafetyCapsuleState_t * sn_v_c);
uint8_t sn_safety__safety_handle_escape_blocked(srx_safety__SafetyCapsuleState_t * sn_v_c);
srx_safety__TvSafeRect_t sn_safety__tv_safe_inset(int32_t sn_v_vx, int32_t sn_v_vy, uint32_t sn_v_vw, uint32_t sn_v_vh);
srx_safety__TvSafeRect_t sn_safety__tv_tile_rect(srx_safety__TvSafeRect_t sn_v_safe, uint32_t sn_v_cols, uint32_t sn_v_rows, uint32_t sn_v_col, uint32_t sn_v_row, uint32_t sn_v_col_span, uint32_t sn_v_row_span, int32_t sn_v_shift_dx, int32_t sn_v_shift_dy);
uint32_t sn_split_ratio__split_clamp_ratio_bp(uint32_t sn_v_ratio_bp);
srx_split_ratio__SplitRatioPod_t sn_split_ratio__split_ratio_new(uint8_t sn_v_direction, uint32_t sn_v_ratio_bp, uint32_t sn_v_gap_px);
uint32_t sn_split_ratio__split_ratio_effective_bp(const srx_split_ratio__SplitRatioPod_t * sn_v_k);
uint32_t sn_split_ratio__split_ratio_set_preview(srx_split_ratio__SplitRatioPod_t * sn_v_k, uint32_t sn_v_ratio_bp);
uint32_t sn_split_ratio__split_ratio_commit_preview(srx_split_ratio__SplitRatioPod_t * sn_v_k);
uint32_t sn_split_ratio__split_ratio_revert_preview(srx_split_ratio__SplitRatioPod_t * sn_v_k);
uint32_t sn_split_ratio__split_ratio_nudge_bp(srx_split_ratio__SplitRatioPod_t * sn_v_k, int32_t sn_v_delta_bp);
srx_viewport__VirtualViewport128_t sn_viewport__viewport_new(uint32_t sn_v_viewport_h_px);
uint8_t sn_viewport__viewport_push_line(srx_viewport__VirtualViewport128_t * sn_v_v, uint32_t sn_v_height_px);
uint32_t sn_viewport__viewport_total_height(const srx_viewport__VirtualViewport128_t * sn_v_v);
uint32_t sn_viewport__viewport_max_scroll(const srx_viewport__VirtualViewport128_t * sn_v_v);
uint32_t sn_viewport__viewport_scroll_by(srx_viewport__VirtualViewport128_t * sn_v_v, int32_t sn_v_delta_px);
uint32_t sn_viewport__viewport_ensure_line_visible(srx_viewport__VirtualViewport128_t * sn_v_v, uint32_t sn_v_line_idx);
srx_viewport__VisibleRange_t sn_viewport__viewport_visible_range(const srx_viewport__VirtualViewport128_t * sn_v_v);
srx_viewport__ThumbRect_t sn_viewport__viewport_scrollbar_thumb(const srx_viewport__VirtualViewport128_t * sn_v_v, int32_t sn_v_bx, int32_t sn_v_by, uint32_t sn_v_bw, uint32_t sn_v_bh);
uint32_t sn_widgets_viewport_verify(void);
uint32_t sn_widgets_diff_verify(void);
uint32_t sn_widgets_palette_verify(void);
uint32_t sn_widgets_safety_wallboard_verify(void);
uint32_t sn_widgets_editor_verify(void);
uint32_t sn_widgets_action_list_verify(void);
uint32_t sn_widgets_focus_verify(void);
uint32_t sn_widgets_input_verify(void);
uint32_t sn_widgets_split_ratio_verify(void);

#ifdef __cplusplus
}
#endif

#endif /* SRX_ABI_PN_WIDGETS_H */
