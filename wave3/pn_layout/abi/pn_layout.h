#ifndef SRX_ABI_PN_LAYOUT_H
#define SRX_ABI_PN_LAYOUT_H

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

typedef struct srx_flex__SplitRect {
    int32_t x;
    int32_t y;
    uint32_t width;
    uint32_t height;
} srx_flex__SplitRect_t;
SRX_STATIC_ASSERT(sizeof(srx_flex__SplitRect_t) == 16u, "srx_flex__SplitRect_t size");
SRX_STATIC_ASSERT(offsetof(srx_flex__SplitRect_t, x) == 0u, "srx_flex__SplitRect_t.x");
SRX_STATIC_ASSERT(offsetof(srx_flex__SplitRect_t, y) == 4u, "srx_flex__SplitRect_t.y");
SRX_STATIC_ASSERT(offsetof(srx_flex__SplitRect_t, width) == 8u, "srx_flex__SplitRect_t.width");
SRX_STATIC_ASSERT(offsetof(srx_flex__SplitRect_t, height) == 12u, "srx_flex__SplitRect_t.height");

typedef struct srx_arr_i32_8 {
    int32_t data[8u];
} srx_arr_i32_8_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_i32_8_t) == 32u, "srx_arr_i32_8_t size");

typedef struct srx_arr_u32_8 {
    uint32_t data[8u];
} srx_arr_u32_8_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_u32_8_t) == 32u, "srx_arr_u32_8_t size");

typedef struct srx_flex__SplitOut8 {
    uint32_t count;
    srx_arr_i32_8_t x;
    srx_arr_i32_8_t y;
    srx_arr_u32_8_t width;
    srx_arr_u32_8_t height;
} srx_flex__SplitOut8_t;
SRX_STATIC_ASSERT(sizeof(srx_flex__SplitOut8_t) == 132u, "srx_flex__SplitOut8_t size");
SRX_STATIC_ASSERT(offsetof(srx_flex__SplitOut8_t, count) == 0u, "srx_flex__SplitOut8_t.count");
SRX_STATIC_ASSERT(offsetof(srx_flex__SplitOut8_t, x) == 4u, "srx_flex__SplitOut8_t.x");
SRX_STATIC_ASSERT(offsetof(srx_flex__SplitOut8_t, y) == 36u, "srx_flex__SplitOut8_t.y");
SRX_STATIC_ASSERT(offsetof(srx_flex__SplitOut8_t, width) == 68u, "srx_flex__SplitOut8_t.width");
SRX_STATIC_ASSERT(offsetof(srx_flex__SplitOut8_t, height) == 100u, "srx_flex__SplitOut8_t.height");

typedef struct srx_arr_u32_129 {
    uint32_t data[129u];
} srx_arr_u32_129_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_u32_129_t) == 516u, "srx_arr_u32_129_t size");

typedef struct srx_heights__HeightIndex128 {
    uint32_t line_count;
    srx_arr_u32_129_t prefix;
} srx_heights__HeightIndex128_t;
SRX_STATIC_ASSERT(sizeof(srx_heights__HeightIndex128_t) == 520u, "srx_heights__HeightIndex128_t size");
SRX_STATIC_ASSERT(offsetof(srx_heights__HeightIndex128_t, line_count) == 0u, "srx_heights__HeightIndex128_t.line_count");
SRX_STATIC_ASSERT(offsetof(srx_heights__HeightIndex128_t, prefix) == 4u, "srx_heights__HeightIndex128_t.prefix");

typedef struct srx_heights__HeightOffset {
    uint8_t found;
    uint32_t offset;
} srx_heights__HeightOffset_t;
SRX_STATIC_ASSERT(sizeof(srx_heights__HeightOffset_t) == 8u, "srx_heights__HeightOffset_t size");
SRX_STATIC_ASSERT(offsetof(srx_heights__HeightOffset_t, found) == 0u, "srx_heights__HeightOffset_t.found");
SRX_STATIC_ASSERT(offsetof(srx_heights__HeightOffset_t, offset) == 4u, "srx_heights__HeightOffset_t.offset");

typedef struct srx_heights__LineAtYResult {
    uint8_t found;
    uint32_t line_idx;
    uint32_t offset_in_line;
} srx_heights__LineAtYResult_t;
SRX_STATIC_ASSERT(sizeof(srx_heights__LineAtYResult_t) == 12u, "srx_heights__LineAtYResult_t size");
SRX_STATIC_ASSERT(offsetof(srx_heights__LineAtYResult_t, found) == 0u, "srx_heights__LineAtYResult_t.found");
SRX_STATIC_ASSERT(offsetof(srx_heights__LineAtYResult_t, line_idx) == 4u, "srx_heights__LineAtYResult_t.line_idx");
SRX_STATIC_ASSERT(offsetof(srx_heights__LineAtYResult_t, offset_in_line) == 8u, "srx_heights__LineAtYResult_t.offset_in_line");

typedef struct srx_heights__LineRange {
    uint32_t start;
    uint32_t end;
} srx_heights__LineRange_t;
SRX_STATIC_ASSERT(sizeof(srx_heights__LineRange_t) == 8u, "srx_heights__LineRange_t size");
SRX_STATIC_ASSERT(offsetof(srx_heights__LineRange_t, start) == 0u, "srx_heights__LineRange_t.start");
SRX_STATIC_ASSERT(offsetof(srx_heights__LineRange_t, end) == 4u, "srx_heights__LineRange_t.end");

typedef struct srx_arr_u8_256 {
    uint8_t data[256u];
} srx_arr_u8_256_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_u8_256_t) == 256u, "srx_arr_u8_256_t size");

typedef struct srx_text__Utf8Line256 {
    srx_arr_u8_256_t bytes;
    uint32_t len;
} srx_text__Utf8Line256_t;
SRX_STATIC_ASSERT(sizeof(srx_text__Utf8Line256_t) == 260u, "srx_text__Utf8Line256_t size");
SRX_STATIC_ASSERT(offsetof(srx_text__Utf8Line256_t, bytes) == 0u, "srx_text__Utf8Line256_t.bytes");
SRX_STATIC_ASSERT(offsetof(srx_text__Utf8Line256_t, len) == 256u, "srx_text__Utf8Line256_t.len");

typedef struct srx_text__Utf8Step {
    uint32_t codepoint;
    uint32_t byte_len;
    uint8_t valid;
} srx_text__Utf8Step_t;
SRX_STATIC_ASSERT(sizeof(srx_text__Utf8Step_t) == 12u, "srx_text__Utf8Step_t size");
SRX_STATIC_ASSERT(offsetof(srx_text__Utf8Step_t, codepoint) == 0u, "srx_text__Utf8Step_t.codepoint");
SRX_STATIC_ASSERT(offsetof(srx_text__Utf8Step_t, byte_len) == 4u, "srx_text__Utf8Step_t.byte_len");
SRX_STATIC_ASSERT(offsetof(srx_text__Utf8Step_t, valid) == 8u, "srx_text__Utf8Step_t.valid");

typedef struct srx_text__OffsetResult {
    uint8_t found;
    uint32_t offset;
} srx_text__OffsetResult_t;
SRX_STATIC_ASSERT(sizeof(srx_text__OffsetResult_t) == 8u, "srx_text__OffsetResult_t size");
SRX_STATIC_ASSERT(offsetof(srx_text__OffsetResult_t, found) == 0u, "srx_text__OffsetResult_t.found");
SRX_STATIC_ASSERT(offsetof(srx_text__OffsetResult_t, offset) == 4u, "srx_text__OffsetResult_t.offset");

typedef struct srx_arr_u32_32 {
    uint32_t data[32u];
} srx_arr_u32_32_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_u32_32_t) == 128u, "srx_arr_u32_32_t size");

typedef struct srx_text__WrapSpans32 {
    uint32_t count;
    srx_arr_u32_32_t starts;
    srx_arr_u32_32_t ends;
} srx_text__WrapSpans32_t;
SRX_STATIC_ASSERT(sizeof(srx_text__WrapSpans32_t) == 260u, "srx_text__WrapSpans32_t size");
SRX_STATIC_ASSERT(offsetof(srx_text__WrapSpans32_t, count) == 0u, "srx_text__WrapSpans32_t.count");
SRX_STATIC_ASSERT(offsetof(srx_text__WrapSpans32_t, starts) == 4u, "srx_text__WrapSpans32_t.starts");
SRX_STATIC_ASSERT(offsetof(srx_text__WrapSpans32_t, ends) == 132u, "srx_text__WrapSpans32_t.ends");

srx_flex__SplitOut8_t sn_flex__split_pane_rects_8(srx_flex__SplitRect_t sn_v_container, uint8_t sn_v_is_col, srx_arr_u32_8_t sn_v_weights, uint32_t sn_v_count, uint32_t sn_v_gap_px);
srx_heights__HeightIndex128_t sn_heights__height_index_new(void);
uint8_t sn_heights__height_index_push(srx_heights__HeightIndex128_t * sn_v_idx, uint32_t sn_v_height_px);
uint32_t sn_heights__height_index_total(const srx_heights__HeightIndex128_t * sn_v_idx);
srx_heights__HeightOffset_t sn_heights__height_index_y_of_line(const srx_heights__HeightIndex128_t * sn_v_idx, uint32_t sn_v_line);
srx_heights__LineAtYResult_t sn_heights__height_index_line_at_y(const srx_heights__HeightIndex128_t * sn_v_idx, uint32_t sn_v_y_px);
srx_heights__LineRange_t sn_heights__height_index_visible_range(const srx_heights__HeightIndex128_t * sn_v_idx, uint32_t sn_v_scroll_y_px, uint32_t sn_v_viewport_h_px);
srx_text__Utf8Line256_t sn_text__line_new(void);
uint8_t sn_text__line_push_byte(srx_text__Utf8Line256_t * sn_v_l, uint8_t sn_v_b);
srx_text__Utf8Step_t sn_text__decode_utf8_at(const srx_text__Utf8Line256_t * sn_v_l, uint32_t sn_v_byte_idx);
srx_text__OffsetResult_t sn_text__byte_to_char_offset(const srx_text__Utf8Line256_t * sn_v_l, uint32_t sn_v_byte_off);
srx_text__OffsetResult_t sn_text__char_to_byte_offset(const srx_text__Utf8Line256_t * sn_v_l, uint32_t sn_v_char_off);
srx_text__OffsetResult_t sn_text__byte_to_utf16_offset(const srx_text__Utf8Line256_t * sn_v_l, uint32_t sn_v_byte_off);
srx_text__OffsetResult_t sn_text__utf16_to_byte_offset(const srx_text__Utf8Line256_t * sn_v_l, uint32_t sn_v_u16_off);
uint32_t sn_text__display_cell_width(uint32_t sn_v_code);
uint32_t sn_text__classify_line(const srx_text__Utf8Line256_t * sn_v_l);
srx_text__WrapSpans32_t sn_text__wrap_line_cells(const srx_text__Utf8Line256_t * sn_v_l, uint32_t sn_v_max_cols);
uint32_t sn_layout_ver_surf_36_text_verify(void);
uint32_t sn_layout_ver_surf_36_heights_verify(void);
uint32_t sn_layout_g12_flex_split_verify(void);

#ifdef __cplusplus
}
#endif

#endif /* SRX_ABI_PN_LAYOUT_H */
