#ifndef SRX_ABI_RENDER_H
#define SRX_ABI_RENDER_H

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

enum srx_RenderBandKind {
    SRX_RENDERBANDKIND_BANDCHROME = 0u,
    SRX_RENDERBANDKIND_BANDGLYPHGRID = 1u,
    SRX_RENDERBANDKIND_BANDOVERLAY = 2u
};

enum srx_DisplayOpKind {
    SRX_DISPLAYOPKIND_OPFILLRECT = 0u,
    SRX_DISPLAYOPKIND_OPSHADOWRECT = 1u,
    SRX_DISPLAYOPKIND_OPHAIRLINERULE = 2u,
    SRX_DISPLAYOPKIND_OPCLIPPUSH = 3u,
    SRX_DISPLAYOPKIND_OPCLIPPOP = 4u,
    SRX_DISPLAYOPKIND_OPGLYPHSLAB = 5u,
    SRX_DISPLAYOPKIND_OPSHAPEDRUN = 6u,
    SRX_DISPLAYOPKIND_OPIMEUNDERLINE = 7u,
    SRX_DISPLAYOPKIND_OPATLASQUAD = 8u,
    SRX_DISPLAYOPKIND_OPOVERLAYSURFACE = 9u
};

enum srx_DisplayListStatus {
    SRX_DISPLAYLISTSTATUS_DLOK = 0u,
    SRX_DISPLAYLISTSTATUS_DLCAPACITYEXCEEDED = 1u,
    SRX_DISPLAYLISTSTATUS_DLCLIPSTACKOVERFLOW = 2u,
    SRX_DISPLAYLISTSTATUS_DLUNBALANCEDCLIPPOP = 3u,
    SRX_DISPLAYLISTSTATUS_DLUNCLOSEDCLIPS = 4u
};

typedef struct srx_DisplayListState {
    uint32_t op_count;
    uint16_t clip_depth;
    uint16_t pad0;
    uint32_t band_chrome;
    uint32_t band_glyph;
    uint32_t band_overlay;
    uint32_t status;
} srx_DisplayListState_t;
SRX_STATIC_ASSERT(sizeof(srx_DisplayListState_t) == 24u, "srx_DisplayListState_t size");
SRX_STATIC_ASSERT(offsetof(srx_DisplayListState_t, op_count) == 0u, "srx_DisplayListState_t.op_count");
SRX_STATIC_ASSERT(offsetof(srx_DisplayListState_t, clip_depth) == 4u, "srx_DisplayListState_t.clip_depth");
SRX_STATIC_ASSERT(offsetof(srx_DisplayListState_t, pad0) == 6u, "srx_DisplayListState_t.pad0");
SRX_STATIC_ASSERT(offsetof(srx_DisplayListState_t, band_chrome) == 8u, "srx_DisplayListState_t.band_chrome");
SRX_STATIC_ASSERT(offsetof(srx_DisplayListState_t, band_glyph) == 12u, "srx_DisplayListState_t.band_glyph");
SRX_STATIC_ASSERT(offsetof(srx_DisplayListState_t, band_overlay) == 16u, "srx_DisplayListState_t.band_overlay");
SRX_STATIC_ASSERT(offsetof(srx_DisplayListState_t, status) == 20u, "srx_DisplayListState_t.status");

srx_DisplayListState_t sn_dl_init(void);
srx_DisplayListState_t sn_dl_push(srx_DisplayListState_t sn_v_st, uint32_t sn_v_band, uint32_t sn_v_op_kind);
uint32_t sn_dl_finalize(srx_DisplayListState_t sn_v_st);
uint32_t sn_argb_blend_source_over(uint32_t sn_v_dst_argb, uint32_t sn_v_src_argb);
uint64_t sn_fnv1a64_init(void);
uint64_t sn_fnv1a64_step(uint64_t sn_v_hash, uint8_t sn_v_byte);
uint8_t sn_pixel_max_channel_delta(uint32_t sn_v_a_argb, uint32_t sn_v_b_argb);
uint32_t sn_diff_ratio_ppm(uint64_t sn_v_diff_pixels, uint64_t sn_v_total_pixels);

#ifdef __cplusplus
}
#endif

#endif /* SRX_ABI_RENDER_H */
