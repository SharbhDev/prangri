#ifndef SRX_ABI_TEXT_H
#define SRX_ABI_TEXT_H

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

enum srx_LinePathKind {
    SRX_LINEPATHKIND_PATHMONOSPACEGLYPHGRID = 0u,
    SRX_LINEPATHKIND_PATHSHAPEDCOMPLEX = 1u
};

typedef struct srx_CellWrapState {
    uint32_t line_start_byte;
    uint32_t col_used;
    uint32_t wraps_emitted;
    uint32_t pad0;
} srx_CellWrapState_t;
SRX_STATIC_ASSERT(sizeof(srx_CellWrapState_t) == 16u, "srx_CellWrapState_t size");
SRX_STATIC_ASSERT(offsetof(srx_CellWrapState_t, line_start_byte) == 0u, "srx_CellWrapState_t.line_start_byte");
SRX_STATIC_ASSERT(offsetof(srx_CellWrapState_t, col_used) == 4u, "srx_CellWrapState_t.col_used");
SRX_STATIC_ASSERT(offsetof(srx_CellWrapState_t, wraps_emitted) == 8u, "srx_CellWrapState_t.wraps_emitted");
SRX_STATIC_ASSERT(offsetof(srx_CellWrapState_t, pad0) == 12u, "srx_CellWrapState_t.pad0");

typedef struct srx_CellWrapStepResult {
    srx_CellWrapState_t state;
    uint32_t emit_end_byte;
    uint8_t wrapped;
    uint8_t pad0;
    uint16_t pad1;
} srx_CellWrapStepResult_t;
SRX_STATIC_ASSERT(sizeof(srx_CellWrapStepResult_t) == 24u, "srx_CellWrapStepResult_t size");
SRX_STATIC_ASSERT(offsetof(srx_CellWrapStepResult_t, state) == 0u, "srx_CellWrapStepResult_t.state");
SRX_STATIC_ASSERT(offsetof(srx_CellWrapStepResult_t, emit_end_byte) == 16u, "srx_CellWrapStepResult_t.emit_end_byte");
SRX_STATIC_ASSERT(offsetof(srx_CellWrapStepResult_t, wrapped) == 20u, "srx_CellWrapStepResult_t.wrapped");
SRX_STATIC_ASSERT(offsetof(srx_CellWrapStepResult_t, pad0) == 21u, "srx_CellWrapStepResult_t.pad0");
SRX_STATIC_ASSERT(offsetof(srx_CellWrapStepResult_t, pad1) == 22u, "srx_CellWrapStepResult_t.pad1");

typedef struct srx_LineYLookupPod {
    uint8_t found;
    uint8_t pad0;
    uint16_t pad1;
    uint32_t line_idx;
    uint32_t offset_in_line_px;
    uint32_t pad2;
} srx_LineYLookupPod_t;
SRX_STATIC_ASSERT(sizeof(srx_LineYLookupPod_t) == 16u, "srx_LineYLookupPod_t size");
SRX_STATIC_ASSERT(offsetof(srx_LineYLookupPod_t, found) == 0u, "srx_LineYLookupPod_t.found");
SRX_STATIC_ASSERT(offsetof(srx_LineYLookupPod_t, pad0) == 1u, "srx_LineYLookupPod_t.pad0");
SRX_STATIC_ASSERT(offsetof(srx_LineYLookupPod_t, pad1) == 2u, "srx_LineYLookupPod_t.pad1");
SRX_STATIC_ASSERT(offsetof(srx_LineYLookupPod_t, line_idx) == 4u, "srx_LineYLookupPod_t.line_idx");
SRX_STATIC_ASSERT(offsetof(srx_LineYLookupPod_t, offset_in_line_px) == 8u, "srx_LineYLookupPod_t.offset_in_line_px");
SRX_STATIC_ASSERT(offsetof(srx_LineYLookupPod_t, pad2) == 12u, "srx_LineYLookupPod_t.pad2");

typedef struct srx_VisibleRangePod {
    uint32_t start_line;
    uint32_t end_line;
} srx_VisibleRangePod_t;
SRX_STATIC_ASSERT(sizeof(srx_VisibleRangePod_t) == 8u, "srx_VisibleRangePod_t size");
SRX_STATIC_ASSERT(offsetof(srx_VisibleRangePod_t, start_line) == 0u, "srx_VisibleRangePod_t.start_line");
SRX_STATIC_ASSERT(offsetof(srx_VisibleRangePod_t, end_line) == 4u, "srx_VisibleRangePod_t.end_line");

uint8_t sn_text_is_complex_codepoint(uint32_t sn_v_cp);
uint32_t sn_text_display_cell_width(uint32_t sn_v_cp);
uint32_t sn_text_utf16_len(uint32_t sn_v_cp);
uint32_t sn_text_utf8_len(uint32_t sn_v_cp);
uint8_t sn_text_is_utf8_cont(uint8_t sn_v_b);
srx_CellWrapState_t sn_text_wrap_init(void);
srx_CellWrapStepResult_t sn_text_wrap_step(srx_CellWrapState_t sn_v_st, uint32_t sn_v_cp, uint32_t sn_v_byte_idx, uint32_t sn_v_max_cols);
srx_LineYLookupPod_t sn_text_height_uniform_line_at_y(uint32_t sn_v_line_count, uint32_t sn_v_line_height_px, uint32_t sn_v_y_px);
srx_VisibleRangePod_t sn_text_height_uniform_visible_range(uint32_t sn_v_line_count, uint32_t sn_v_line_height_px, uint32_t sn_v_scroll_y_px, uint32_t sn_v_viewport_h_px);

#ifdef __cplusplus
}
#endif

#endif /* SRX_ABI_TEXT_H */
