#ifndef SRX_ABI_PN_CORE_H
#define SRX_ABI_PN_CORE_H

#include <stddef.h>
#include <stdint.h>

#define SRX_ABI_VERSION 1u

typedef struct srx_slice {
    uint32_t arena_id;
    uint32_t offset;
    uint32_t len;
    uint32_t reserved;
} srx_slice_t;
_Static_assert(sizeof(srx_slice_t) == 16u, "srx_slice_t size");
_Static_assert(offsetof(srx_slice_t, offset) == 4u, "srx_slice_t offset");

enum srx_overlay__OverlayErr {
    SRX_OVERLAY__OVERLAYERR_OVERLAY__STACKFULL = 0u,
    SRX_OVERLAY__OVERLAYERR_OVERLAY__DUPLICATEID = 1u,
    SRX_OVERLAY__OVERLAYERR_OVERLAY__NOTFOUND = 2u
};

enum srx_signals__SignalErr {
    SRX_SIGNALS__SIGNALERR_SIGNALS__CAPACITYEXCEEDED = 0u,
    SRX_SIGNALS__SIGNALERR_SIGNALS__UNKNOWNSIGNAL = 1u,
    SRX_SIGNALS__SIGNALERR_SIGNALS__CYCLEDETECTED = 2u
};

enum srx_tv__TvErr {
    SRX_TV__TVERR_TV__ZERODIMENSIONS = 0u,
    SRX_TV__TVERR_TV__DUPLICATETILEID = 1u,
    SRX_TV__TVERR_TV__OUTOFBOUNDS = 2u,
    SRX_TV__TVERR_TV__OVERLAPPINGTILE = 3u,
    SRX_TV__TVERR_TV__CAPACITYEXCEEDED = 4u
};

typedef struct srx_arr_u64_32 {
    uint64_t data[32u];
} srx_arr_u64_32_t;
_Static_assert(sizeof(srx_arr_u64_32_t) == 256u, "srx_arr_u64_32_t size");

typedef struct srx_arr_u8_32 {
    uint8_t data[32u];
} srx_arr_u8_32_t;
_Static_assert(sizeof(srx_arr_u8_32_t) == 32u, "srx_arr_u8_32_t size");

typedef struct srx_overlay__OverlayStack32 {
    srx_arr_u64_32_t ids;
    srx_arr_u64_32_t orders;
    srx_arr_u8_32_t layers;
    srx_arr_u8_32_t traps_focus;
    uint32_t len;
    uint64_t next_order;
} srx_overlay__OverlayStack32_t;
_Static_assert(sizeof(srx_overlay__OverlayStack32_t) == 592u, "srx_overlay__OverlayStack32_t size");
_Static_assert(offsetof(srx_overlay__OverlayStack32_t, ids) == 0u, "srx_overlay__OverlayStack32_t.ids");
_Static_assert(offsetof(srx_overlay__OverlayStack32_t, orders) == 256u, "srx_overlay__OverlayStack32_t.orders");
_Static_assert(offsetof(srx_overlay__OverlayStack32_t, layers) == 512u, "srx_overlay__OverlayStack32_t.layers");
_Static_assert(offsetof(srx_overlay__OverlayStack32_t, traps_focus) == 544u, "srx_overlay__OverlayStack32_t.traps_focus");
_Static_assert(offsetof(srx_overlay__OverlayStack32_t, len) == 576u, "srx_overlay__OverlayStack32_t.len");
_Static_assert(offsetof(srx_overlay__OverlayStack32_t, next_order) == 584u, "srx_overlay__OverlayStack32_t.next_order");

typedef struct srx_arr_u32_64 {
    uint32_t data[64u];
} srx_arr_u32_64_t;
_Static_assert(sizeof(srx_arr_u32_64_t) == 256u, "srx_arr_u32_64_t size");

typedef struct srx_arr_u64_64 {
    uint64_t data[64u];
} srx_arr_u64_64_t;
_Static_assert(sizeof(srx_arr_u64_64_t) == 512u, "srx_arr_u64_64_t size");

typedef struct srx_arr_u8_64 {
    uint8_t data[64u];
} srx_arr_u8_64_t;
_Static_assert(sizeof(srx_arr_u8_64_t) == 64u, "srx_arr_u8_64_t size");

typedef struct srx_signals__SignalGraph64 {
    srx_arr_u32_64_t owners;
    srx_arr_u64_64_t values;
    srx_arr_u8_64_t live;
    srx_arr_u64_64_t dep_mask;
    srx_arr_u64_64_t parent_mask;
    uint32_t live_count;
} srx_signals__SignalGraph64_t;
_Static_assert(sizeof(srx_signals__SignalGraph64_t) == 1864u, "srx_signals__SignalGraph64_t size");
_Static_assert(offsetof(srx_signals__SignalGraph64_t, owners) == 0u, "srx_signals__SignalGraph64_t.owners");
_Static_assert(offsetof(srx_signals__SignalGraph64_t, values) == 256u, "srx_signals__SignalGraph64_t.values");
_Static_assert(offsetof(srx_signals__SignalGraph64_t, live) == 768u, "srx_signals__SignalGraph64_t.live");
_Static_assert(offsetof(srx_signals__SignalGraph64_t, dep_mask) == 832u, "srx_signals__SignalGraph64_t.dep_mask");
_Static_assert(offsetof(srx_signals__SignalGraph64_t, parent_mask) == 1344u, "srx_signals__SignalGraph64_t.parent_mask");
_Static_assert(offsetof(srx_signals__SignalGraph64_t, live_count) == 1856u, "srx_signals__SignalGraph64_t.live_count");

typedef struct srx_arr_u32_16 {
    uint32_t data[16u];
} srx_arr_u32_16_t;
_Static_assert(sizeof(srx_arr_u32_16_t) == 64u, "srx_arr_u32_16_t size");

typedef struct srx_arr_u8_16 {
    uint8_t data[16u];
} srx_arr_u8_16_t;
_Static_assert(sizeof(srx_arr_u8_16_t) == 16u, "srx_arr_u8_16_t size");

typedef struct srx_tv__TvGrid16 {
    uint8_t cols;
    uint8_t rows;
    uint32_t count;
    uint8_t has_focus;
    uint32_t focused_id;
    srx_arr_u32_16_t ids;
    srx_arr_u8_16_t tx;
    srx_arr_u8_16_t ty;
    srx_arr_u8_16_t cw;
    srx_arr_u8_16_t ch;
    srx_arr_u8_16_t stale;
    srx_arr_u8_64_t occ;
} srx_tv__TvGrid16_t;
_Static_assert(sizeof(srx_tv__TvGrid16_t) == 224u, "srx_tv__TvGrid16_t size");
_Static_assert(offsetof(srx_tv__TvGrid16_t, cols) == 0u, "srx_tv__TvGrid16_t.cols");
_Static_assert(offsetof(srx_tv__TvGrid16_t, rows) == 1u, "srx_tv__TvGrid16_t.rows");
_Static_assert(offsetof(srx_tv__TvGrid16_t, count) == 4u, "srx_tv__TvGrid16_t.count");
_Static_assert(offsetof(srx_tv__TvGrid16_t, has_focus) == 8u, "srx_tv__TvGrid16_t.has_focus");
_Static_assert(offsetof(srx_tv__TvGrid16_t, focused_id) == 12u, "srx_tv__TvGrid16_t.focused_id");
_Static_assert(offsetof(srx_tv__TvGrid16_t, ids) == 16u, "srx_tv__TvGrid16_t.ids");
_Static_assert(offsetof(srx_tv__TvGrid16_t, tx) == 80u, "srx_tv__TvGrid16_t.tx");
_Static_assert(offsetof(srx_tv__TvGrid16_t, ty) == 96u, "srx_tv__TvGrid16_t.ty");
_Static_assert(offsetof(srx_tv__TvGrid16_t, cw) == 112u, "srx_tv__TvGrid16_t.cw");
_Static_assert(offsetof(srx_tv__TvGrid16_t, ch) == 128u, "srx_tv__TvGrid16_t.ch");
_Static_assert(offsetof(srx_tv__TvGrid16_t, stale) == 144u, "srx_tv__TvGrid16_t.stale");
_Static_assert(offsetof(srx_tv__TvGrid16_t, occ) == 160u, "srx_tv__TvGrid16_t.occ");

srx_overlay__OverlayStack32_t sn_overlay__overlay_stack_new(void);
typedef struct srx_res_u32_overlay__OverlayErr {
    uint8_t is_ok;
    union {
        uint32_t ok;
        uint64_t err;
    } data;
} srx_res_u32_overlay__OverlayErr_t;
_Static_assert(sizeof(srx_res_u32_overlay__OverlayErr_t) == 16u, "srx_res_u32_overlay__OverlayErr_t size");

srx_res_u32_overlay__OverlayErr_t sn_overlay__overlay_push(srx_overlay__OverlayStack32_t * sn_v_s, uint64_t sn_v_id, uint8_t sn_v_layer, uint8_t sn_v_traps_focus);
srx_res_u32_overlay__OverlayErr_t sn_overlay__overlay_dismiss(srx_overlay__OverlayStack32_t * sn_v_s, uint64_t sn_v_id);
srx_res_u32_overlay__OverlayErr_t sn_overlay__overlay_resolve_safety_modal(srx_overlay__OverlayStack32_t * sn_v_s, uint64_t sn_v_id);
uint8_t sn_overlay__overlay_set_minimized(srx_overlay__OverlayStack32_t * sn_v_s, uint64_t sn_v_id, uint8_t sn_v_minimized);
uint8_t sn_overlay__overlay_is_minimized(const srx_overlay__OverlayStack32_t * sn_v_s, uint64_t sn_v_id);
typedef struct srx_res_u64_overlay__OverlayErr {
    uint8_t is_ok;
    union {
        uint64_t ok;
        uint64_t err;
    } data;
} srx_res_u64_overlay__OverlayErr_t;
_Static_assert(sizeof(srx_res_u64_overlay__OverlayErr_t) == 16u, "srx_res_u64_overlay__OverlayErr_t size");

srx_res_u64_overlay__OverlayErr_t sn_overlay__overlay_restore_minimized_safety_modal(srx_overlay__OverlayStack32_t * sn_v_s);
srx_res_u64_overlay__OverlayErr_t sn_overlay__overlay_pop_protected(srx_overlay__OverlayStack32_t * sn_v_s);
uint8_t sn_overlay__overlay_is_webview_occluded(const srx_overlay__OverlayStack32_t * sn_v_s);
srx_res_u64_overlay__OverlayErr_t sn_overlay__overlay_active_focus_owner(const srx_overlay__OverlayStack32_t * sn_v_s);
srx_signals__SignalGraph64_t sn_signals__signal_graph_new(void);
uint32_t sn_signals__signal_live_for_owner(const srx_signals__SignalGraph64_t * sn_v_g, uint32_t sn_v_owner);
typedef struct srx_res_u32_signals__SignalErr {
    uint8_t is_ok;
    union {
        uint32_t ok;
        uint64_t err;
    } data;
} srx_res_u32_signals__SignalErr_t;
_Static_assert(sizeof(srx_res_u32_signals__SignalErr_t) == 16u, "srx_res_u32_signals__SignalErr_t size");

srx_res_u32_signals__SignalErr_t sn_signals__signal_create(srx_signals__SignalGraph64_t * sn_v_g, uint32_t sn_v_owner, uint64_t sn_v_initial);
typedef struct srx_res_u64_signals__SignalErr {
    uint8_t is_ok;
    union {
        uint64_t ok;
        uint64_t err;
    } data;
} srx_res_u64_signals__SignalErr_t;
_Static_assert(sizeof(srx_res_u64_signals__SignalErr_t) == 16u, "srx_res_u64_signals__SignalErr_t size");

srx_res_u64_signals__SignalErr_t sn_signals__signal_get(const srx_signals__SignalGraph64_t * sn_v_g, uint32_t sn_v_id);
srx_res_u32_signals__SignalErr_t sn_signals__signal_add_dep(srx_signals__SignalGraph64_t * sn_v_g, uint32_t sn_v_derived, uint32_t sn_v_dep);
srx_res_u64_signals__SignalErr_t sn_signals__signal_set(srx_signals__SignalGraph64_t * sn_v_g, uint32_t sn_v_id, uint64_t sn_v_value);
uint32_t sn_signals__signal_dispose_owner(srx_signals__SignalGraph64_t * sn_v_g, uint32_t sn_v_owner);
typedef struct srx_res_tv__TvGrid16_tv__TvErr {
    uint8_t is_ok;
    union {
        srx_tv__TvGrid16_t ok;
        uint64_t err;
    } data;
} srx_res_tv__TvGrid16_tv__TvErr_t;
_Static_assert(sizeof(srx_res_tv__TvGrid16_tv__TvErr_t) == 232u, "srx_res_tv__TvGrid16_tv__TvErr_t size");

srx_res_tv__TvGrid16_tv__TvErr_t sn_tv__tv_grid_new(uint8_t sn_v_cols, uint8_t sn_v_rows);
typedef struct srx_res_u32_tv__TvErr {
    uint8_t is_ok;
    union {
        uint32_t ok;
        uint64_t err;
    } data;
} srx_res_u32_tv__TvErr_t;
_Static_assert(sizeof(srx_res_u32_tv__TvErr_t) == 16u, "srx_res_u32_tv__TvErr_t size");

srx_res_u32_tv__TvErr_t sn_tv__tv_grid_add_tile(srx_tv__TvGrid16_t * sn_v_g, uint32_t sn_v_id, uint8_t sn_v_col, uint8_t sn_v_row, uint8_t sn_v_col_span, uint8_t sn_v_row_span);
uint32_t sn_tv__tv_grid_neighbor_idx(const srx_tv__TvGrid16_t * sn_v_g, uint32_t sn_v_from_idx, uint32_t sn_v_dir);
uint32_t sn_tv__tv_grid_scc_count(const srx_tv__TvGrid16_t * sn_v_g);
uint8_t sn_tv__tv_grid_is_strongly_connected(const srx_tv__TvGrid16_t * sn_v_g);
uint32_t sn_tv__tv_grid_update_offline(srx_tv__TvGrid16_t * sn_v_g, uint64_t sn_v_offline_secs);
uint32_t sn_core_g12_signals_verify(void);
uint32_t sn_core_inv_gui_08_overlay_verify(void);
uint32_t sn_core_ver_surf_50_tv_scc_verify(void);

#endif /* SRX_ABI_PN_CORE_H */
