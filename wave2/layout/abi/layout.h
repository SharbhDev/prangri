#ifndef SRX_ABI_LAYOUT_H
#define SRX_ABI_LAYOUT_H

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

enum srx_SplitAxis {
    SRX_SPLITAXIS_AXISROW = 0u,
    SRX_SPLITAXIS_AXISCOLUMN = 1u
};

typedef struct srx_RectPod {
    int32_t x;
    int32_t y;
    uint32_t width;
    uint32_t height;
} srx_RectPod_t;
SRX_STATIC_ASSERT(sizeof(srx_RectPod_t) == 16u, "srx_RectPod_t size");
SRX_STATIC_ASSERT(offsetof(srx_RectPod_t, x) == 0u, "srx_RectPod_t.x");
SRX_STATIC_ASSERT(offsetof(srx_RectPod_t, y) == 4u, "srx_RectPod_t.y");
SRX_STATIC_ASSERT(offsetof(srx_RectPod_t, width) == 8u, "srx_RectPod_t.width");
SRX_STATIC_ASSERT(offsetof(srx_RectPod_t, height) == 12u, "srx_RectPod_t.height");

typedef struct srx_InsetsPod {
    uint32_t top;
    uint32_t right;
    uint32_t bottom;
    uint32_t left;
} srx_InsetsPod_t;
SRX_STATIC_ASSERT(sizeof(srx_InsetsPod_t) == 16u, "srx_InsetsPod_t size");
SRX_STATIC_ASSERT(offsetof(srx_InsetsPod_t, top) == 0u, "srx_InsetsPod_t.top");
SRX_STATIC_ASSERT(offsetof(srx_InsetsPod_t, right) == 4u, "srx_InsetsPod_t.right");
SRX_STATIC_ASSERT(offsetof(srx_InsetsPod_t, bottom) == 8u, "srx_InsetsPod_t.bottom");
SRX_STATIC_ASSERT(offsetof(srx_InsetsPod_t, left) == 12u, "srx_InsetsPod_t.left");

typedef struct srx_SplitPairPod {
    srx_RectPod_t first;
    srx_RectPod_t second;
} srx_SplitPairPod_t;
SRX_STATIC_ASSERT(sizeof(srx_SplitPairPod_t) == 32u, "srx_SplitPairPod_t size");
SRX_STATIC_ASSERT(offsetof(srx_SplitPairPod_t, first) == 0u, "srx_SplitPairPod_t.first");
SRX_STATIC_ASSERT(offsetof(srx_SplitPairPod_t, second) == 16u, "srx_SplitPairPod_t.second");

srx_RectPod_t sn_rect_make(int32_t sn_v_x, int32_t sn_v_y, uint32_t sn_v_width, uint32_t sn_v_height);
uint8_t sn_rect_contains_point(srx_RectPod_t sn_v_r, int32_t sn_v_px, int32_t sn_v_py);
uint8_t sn_rect_intersects(srx_RectPod_t sn_v_a, srx_RectPod_t sn_v_b);
srx_RectPod_t sn_rect_clip_intersect(srx_RectPod_t sn_v_a, srx_RectPod_t sn_v_b);
srx_RectPod_t sn_rect_inset(srx_RectPod_t sn_v_r, srx_InsetsPod_t sn_v_ins);
srx_SplitPairPod_t sn_split_rect_2(srx_RectPod_t sn_v_container, uint32_t sn_v_axis, uint32_t sn_v_first_weight, uint32_t sn_v_second_weight, uint32_t sn_v_gap_px);
uint32_t sn_scroll_clamp_signed(uint32_t sn_v_scroll_y, int32_t sn_v_delta_px, uint32_t sn_v_max_scroll);
srx_RectPod_t sn_tv_safe_inset_rect(srx_RectPod_t sn_v_viewport);

#ifdef __cplusplus
}
#endif

#endif /* SRX_ABI_LAYOUT_H */
