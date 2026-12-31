#ifndef SRX_ABI_PN_RENDER_H
#define SRX_ABI_PN_RENDER_H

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

typedef struct srx_arr_u64_32 {
    uint64_t data[32u];
} srx_arr_u64_32_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_u64_32_t) == 256u, "srx_arr_u64_32_t size");

typedef struct srx_arr_u32_32 {
    uint32_t data[32u];
} srx_arr_u32_32_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_u32_32_t) == 128u, "srx_arr_u32_32_t size");

typedef struct srx_cache__TileCache32 {
    uint32_t max_tiles;
    uint32_t max_bytes;
    uint32_t count;
    uint32_t used_bytes;
    uint64_t hits;
    uint64_t misses;
    uint64_t evictions;
    srx_arr_u64_32_t hashes;
    srx_arr_u32_32_t sizes;
} srx_cache__TileCache32_t;
SRX_STATIC_ASSERT(sizeof(srx_cache__TileCache32_t) == 424u, "srx_cache__TileCache32_t size");
SRX_STATIC_ASSERT(offsetof(srx_cache__TileCache32_t, max_tiles) == 0u, "srx_cache__TileCache32_t.max_tiles");
SRX_STATIC_ASSERT(offsetof(srx_cache__TileCache32_t, max_bytes) == 4u, "srx_cache__TileCache32_t.max_bytes");
SRX_STATIC_ASSERT(offsetof(srx_cache__TileCache32_t, count) == 8u, "srx_cache__TileCache32_t.count");
SRX_STATIC_ASSERT(offsetof(srx_cache__TileCache32_t, used_bytes) == 12u, "srx_cache__TileCache32_t.used_bytes");
SRX_STATIC_ASSERT(offsetof(srx_cache__TileCache32_t, hits) == 16u, "srx_cache__TileCache32_t.hits");
SRX_STATIC_ASSERT(offsetof(srx_cache__TileCache32_t, misses) == 24u, "srx_cache__TileCache32_t.misses");
SRX_STATIC_ASSERT(offsetof(srx_cache__TileCache32_t, evictions) == 32u, "srx_cache__TileCache32_t.evictions");
SRX_STATIC_ASSERT(offsetof(srx_cache__TileCache32_t, hashes) == 40u, "srx_cache__TileCache32_t.hashes");
SRX_STATIC_ASSERT(offsetof(srx_cache__TileCache32_t, sizes) == 296u, "srx_cache__TileCache32_t.sizes");

typedef struct srx_failover__WebGpuFailoverState {
    uint8_t backend;
    uint32_t losses;
    uint32_t atlas_rebuilds;
    uint8_t fallback_reason;
    uint8_t has_failover_ms;
    uint64_t last_failover_ms;
    uint8_t session_intact;
    uint8_t over_budget;
} srx_failover__WebGpuFailoverState_t;
SRX_STATIC_ASSERT(sizeof(srx_failover__WebGpuFailoverState_t) == 32u, "srx_failover__WebGpuFailoverState_t size");
SRX_STATIC_ASSERT(offsetof(srx_failover__WebGpuFailoverState_t, backend) == 0u, "srx_failover__WebGpuFailoverState_t.backend");
SRX_STATIC_ASSERT(offsetof(srx_failover__WebGpuFailoverState_t, losses) == 4u, "srx_failover__WebGpuFailoverState_t.losses");
SRX_STATIC_ASSERT(offsetof(srx_failover__WebGpuFailoverState_t, atlas_rebuilds) == 8u, "srx_failover__WebGpuFailoverState_t.atlas_rebuilds");
SRX_STATIC_ASSERT(offsetof(srx_failover__WebGpuFailoverState_t, fallback_reason) == 12u, "srx_failover__WebGpuFailoverState_t.fallback_reason");
SRX_STATIC_ASSERT(offsetof(srx_failover__WebGpuFailoverState_t, has_failover_ms) == 13u, "srx_failover__WebGpuFailoverState_t.has_failover_ms");
SRX_STATIC_ASSERT(offsetof(srx_failover__WebGpuFailoverState_t, last_failover_ms) == 16u, "srx_failover__WebGpuFailoverState_t.last_failover_ms");
SRX_STATIC_ASSERT(offsetof(srx_failover__WebGpuFailoverState_t, session_intact) == 24u, "srx_failover__WebGpuFailoverState_t.session_intact");
SRX_STATIC_ASSERT(offsetof(srx_failover__WebGpuFailoverState_t, over_budget) == 25u, "srx_failover__WebGpuFailoverState_t.over_budget");

typedef struct srx_pacer__DeadlineResult {
    uint8_t has_deadline;
    uint64_t deadline_us;
} srx_pacer__DeadlineResult_t;
SRX_STATIC_ASSERT(sizeof(srx_pacer__DeadlineResult_t) == 16u, "srx_pacer__DeadlineResult_t size");
SRX_STATIC_ASSERT(offsetof(srx_pacer__DeadlineResult_t, has_deadline) == 0u, "srx_pacer__DeadlineResult_t.has_deadline");
SRX_STATIC_ASSERT(offsetof(srx_pacer__DeadlineResult_t, deadline_us) == 8u, "srx_pacer__DeadlineResult_t.deadline_us");

typedef struct srx_pacer__FramePacerState {
    uint8_t mode;
    uint8_t has_last_present;
    uint64_t last_present_us;
} srx_pacer__FramePacerState_t;
SRX_STATIC_ASSERT(sizeof(srx_pacer__FramePacerState_t) == 16u, "srx_pacer__FramePacerState_t size");
SRX_STATIC_ASSERT(offsetof(srx_pacer__FramePacerState_t, mode) == 0u, "srx_pacer__FramePacerState_t.mode");
SRX_STATIC_ASSERT(offsetof(srx_pacer__FramePacerState_t, has_last_present) == 1u, "srx_pacer__FramePacerState_t.has_last_present");
SRX_STATIC_ASSERT(offsetof(srx_pacer__FramePacerState_t, last_present_us) == 8u, "srx_pacer__FramePacerState_t.last_present_us");

typedef struct srx_pacer__NativeDeadlineResult {
    uint8_t has_deadline;
    uint64_t deadline_ns;
} srx_pacer__NativeDeadlineResult_t;
SRX_STATIC_ASSERT(sizeof(srx_pacer__NativeDeadlineResult_t) == 16u, "srx_pacer__NativeDeadlineResult_t size");
SRX_STATIC_ASSERT(offsetof(srx_pacer__NativeDeadlineResult_t, has_deadline) == 0u, "srx_pacer__NativeDeadlineResult_t.has_deadline");
SRX_STATIC_ASSERT(offsetof(srx_pacer__NativeDeadlineResult_t, deadline_ns) == 8u, "srx_pacer__NativeDeadlineResult_t.deadline_ns");

typedef struct srx_pacer__NativeFramePacerState {
    uint8_t mode;
    uint8_t has_last_present;
    uint32_t refresh_mhz;
    uint64_t last_present_ns;
} srx_pacer__NativeFramePacerState_t;
SRX_STATIC_ASSERT(sizeof(srx_pacer__NativeFramePacerState_t) == 16u, "srx_pacer__NativeFramePacerState_t size");
SRX_STATIC_ASSERT(offsetof(srx_pacer__NativeFramePacerState_t, mode) == 0u, "srx_pacer__NativeFramePacerState_t.mode");
SRX_STATIC_ASSERT(offsetof(srx_pacer__NativeFramePacerState_t, has_last_present) == 1u, "srx_pacer__NativeFramePacerState_t.has_last_present");
SRX_STATIC_ASSERT(offsetof(srx_pacer__NativeFramePacerState_t, refresh_mhz) == 4u, "srx_pacer__NativeFramePacerState_t.refresh_mhz");
SRX_STATIC_ASSERT(offsetof(srx_pacer__NativeFramePacerState_t, last_present_ns) == 8u, "srx_pacer__NativeFramePacerState_t.last_present_ns");

typedef struct srx_sdf__SdfRectPod {
    int32_t x;
    int32_t y;
    uint32_t width;
    uint32_t height;
} srx_sdf__SdfRectPod_t;
SRX_STATIC_ASSERT(sizeof(srx_sdf__SdfRectPod_t) == 16u, "srx_sdf__SdfRectPod_t size");
SRX_STATIC_ASSERT(offsetof(srx_sdf__SdfRectPod_t, x) == 0u, "srx_sdf__SdfRectPod_t.x");
SRX_STATIC_ASSERT(offsetof(srx_sdf__SdfRectPod_t, y) == 4u, "srx_sdf__SdfRectPod_t.y");
SRX_STATIC_ASSERT(offsetof(srx_sdf__SdfRectPod_t, width) == 8u, "srx_sdf__SdfRectPod_t.width");
SRX_STATIC_ASSERT(offsetof(srx_sdf__SdfRectPod_t, height) == 12u, "srx_sdf__SdfRectPod_t.height");

typedef struct srx_sdf__SdfInsetOut {
    int32_t x;
    int32_t y;
    uint32_t width;
    uint32_t height;
    uint8_t valid;
    uint8_t pad0;
    uint8_t pad1;
    uint8_t pad2;
} srx_sdf__SdfInsetOut_t;
SRX_STATIC_ASSERT(sizeof(srx_sdf__SdfInsetOut_t) == 20u, "srx_sdf__SdfInsetOut_t size");
SRX_STATIC_ASSERT(offsetof(srx_sdf__SdfInsetOut_t, x) == 0u, "srx_sdf__SdfInsetOut_t.x");
SRX_STATIC_ASSERT(offsetof(srx_sdf__SdfInsetOut_t, y) == 4u, "srx_sdf__SdfInsetOut_t.y");
SRX_STATIC_ASSERT(offsetof(srx_sdf__SdfInsetOut_t, width) == 8u, "srx_sdf__SdfInsetOut_t.width");
SRX_STATIC_ASSERT(offsetof(srx_sdf__SdfInsetOut_t, height) == 12u, "srx_sdf__SdfInsetOut_t.height");
SRX_STATIC_ASSERT(offsetof(srx_sdf__SdfInsetOut_t, valid) == 16u, "srx_sdf__SdfInsetOut_t.valid");
SRX_STATIC_ASSERT(offsetof(srx_sdf__SdfInsetOut_t, pad0) == 17u, "srx_sdf__SdfInsetOut_t.pad0");
SRX_STATIC_ASSERT(offsetof(srx_sdf__SdfInsetOut_t, pad1) == 18u, "srx_sdf__SdfInsetOut_t.pad1");
SRX_STATIC_ASSERT(offsetof(srx_sdf__SdfInsetOut_t, pad2) == 19u, "srx_sdf__SdfInsetOut_t.pad2");

typedef struct srx_sdf__SdfBlendOut {
    uint8_t painted;
    uint8_t r;
    uint8_t g;
    uint8_t b;
    uint8_t a;
    uint8_t pad0;
    uint8_t pad1;
    uint8_t pad2;
} srx_sdf__SdfBlendOut_t;
SRX_STATIC_ASSERT(sizeof(srx_sdf__SdfBlendOut_t) == 8u, "srx_sdf__SdfBlendOut_t size");
SRX_STATIC_ASSERT(offsetof(srx_sdf__SdfBlendOut_t, painted) == 0u, "srx_sdf__SdfBlendOut_t.painted");
SRX_STATIC_ASSERT(offsetof(srx_sdf__SdfBlendOut_t, r) == 1u, "srx_sdf__SdfBlendOut_t.r");
SRX_STATIC_ASSERT(offsetof(srx_sdf__SdfBlendOut_t, g) == 2u, "srx_sdf__SdfBlendOut_t.g");
SRX_STATIC_ASSERT(offsetof(srx_sdf__SdfBlendOut_t, b) == 3u, "srx_sdf__SdfBlendOut_t.b");
SRX_STATIC_ASSERT(offsetof(srx_sdf__SdfBlendOut_t, a) == 4u, "srx_sdf__SdfBlendOut_t.a");
SRX_STATIC_ASSERT(offsetof(srx_sdf__SdfBlendOut_t, pad0) == 5u, "srx_sdf__SdfBlendOut_t.pad0");
SRX_STATIC_ASSERT(offsetof(srx_sdf__SdfBlendOut_t, pad1) == 6u, "srx_sdf__SdfBlendOut_t.pad1");
SRX_STATIC_ASSERT(offsetof(srx_sdf__SdfBlendOut_t, pad2) == 7u, "srx_sdf__SdfBlendOut_t.pad2");

typedef struct srx_sdf__SdfU128Pair {
    uint64_t sn_f_hi;
    uint64_t sn_f_lo;
} srx_sdf__SdfU128Pair_t;
SRX_STATIC_ASSERT(sizeof(srx_sdf__SdfU128Pair_t) == 16u, "srx_sdf__SdfU128Pair_t size");
SRX_STATIC_ASSERT(offsetof(srx_sdf__SdfU128Pair_t, sn_f_hi) == 0u, "srx_sdf__SdfU128Pair_t.sn_f_hi");
SRX_STATIC_ASSERT(offsetof(srx_sdf__SdfU128Pair_t, sn_f_lo) == 8u, "srx_sdf__SdfU128Pair_t.sn_f_lo");

srx_cache__TileCache32_t sn_cache__tile_cache_new(uint32_t sn_v_max_tiles, uint32_t sn_v_max_bytes);
uint8_t sn_cache__tile_cache_insert(srx_cache__TileCache32_t * sn_v_c, uint64_t sn_v_tile_hash, uint32_t sn_v_byte_size);
uint8_t sn_cache__tile_cache_get(srx_cache__TileCache32_t * sn_v_c, uint64_t sn_v_tile_hash);
srx_failover__WebGpuFailoverState_t sn_failover__failover_new(void);
uint8_t sn_failover__failover_on_no_navigator_gpu(srx_failover__WebGpuFailoverState_t * sn_v_st);
uint8_t sn_failover__failover_force_canvas2d(srx_failover__WebGpuFailoverState_t * sn_v_st);
uint8_t sn_failover__failover_on_device_lost(srx_failover__WebGpuFailoverState_t * sn_v_st, uint64_t sn_v_reinit_or_failover_ms);
srx_pacer__FramePacerState_t sn_pacer__pacer_new(uint8_t sn_v_mode);
uint8_t sn_pacer__pacer_set_mode(srx_pacer__FramePacerState_t * sn_v_p, uint8_t sn_v_mode);
uint64_t sn_pacer__pacer_interval_us(uint8_t sn_v_mode);
srx_pacer__DeadlineResult_t sn_pacer__pacer_next_deadline_us(const srx_pacer__FramePacerState_t * sn_v_p, uint64_t sn_v_now_us, uint8_t sn_v_dirty);
uint64_t sn_pacer__pacer_record_present(srx_pacer__FramePacerState_t * sn_v_p, uint64_t sn_v_now_us);
uint32_t sn_pacer__pacer_idle_timers(const srx_pacer__FramePacerState_t * sn_v_p);
uint32_t sn_pacer__pacer_clamp_refresh_mhz(uint32_t sn_v_raw_mhz);
srx_pacer__NativeFramePacerState_t sn_pacer__pacer_native_new(uint8_t sn_v_mode, uint32_t sn_v_refresh_mhz);
uint8_t sn_pacer__pacer_native_set_mode(srx_pacer__NativeFramePacerState_t * sn_v_p, uint8_t sn_v_mode, uint32_t sn_v_refresh_mhz);
uint64_t sn_pacer__pacer_native_interval_ns(uint8_t sn_v_mode, uint32_t sn_v_refresh_mhz);
srx_pacer__NativeDeadlineResult_t sn_pacer__pacer_native_next_deadline_ns(const srx_pacer__NativeFramePacerState_t * sn_v_p, uint64_t sn_v_now_ns, uint8_t sn_v_dirty);
uint64_t sn_pacer__pacer_native_record_present_ns(srx_pacer__NativeFramePacerState_t * sn_v_p, uint64_t sn_v_now_ns);
uint32_t sn_pacer__pacer_native_idle_timers(const srx_pacer__NativeFramePacerState_t * sn_v_p);
uint8_t sn_sdf__sdf_mul_cov(uint8_t sn_v_a, uint8_t sn_v_b);
uint16_t sn_sdf__sdf_clamp_radius(srx_sdf__SdfRectPod_t sn_v_rect, uint16_t sn_v_radius_px);
srx_sdf__SdfInsetOut_t sn_sdf__sdf_inset_rect(srx_sdf__SdfRectPod_t sn_v_rect, uint16_t sn_v_inset);
int64_t sn_sdf__sdf_rounded_rect_q8(int32_t sn_v_x, int32_t sn_v_y, srx_sdf__SdfRectPod_t sn_v_rect, uint16_t sn_v_radius_px);
uint8_t sn_sdf__sdf_q8_to_coverage(int64_t sn_v_d_q8);
uint8_t sn_sdf__sdf_rounded_rect_coverage(int32_t sn_v_x, int32_t sn_v_y, srx_sdf__SdfRectPod_t sn_v_rect, uint16_t sn_v_radius_px, uint8_t sn_v_sdf_aa);
uint8_t sn_sdf__sdf_evaluate_shadow_coverage(int32_t sn_v_x, int32_t sn_v_y, srx_sdf__SdfRectPod_t sn_v_rect, uint16_t sn_v_radius_px, uint16_t sn_v_spread_px, uint16_t sn_v_blur_px, uint8_t sn_v_sdf_aa);
srx_sdf__SdfBlendOut_t sn_sdf__sdf_blend_fill_and_border_pixel(uint8_t sn_v_dst_r, uint8_t sn_v_dst_g, uint8_t sn_v_dst_b, uint8_t sn_v_dst_a, int32_t sn_v_x, int32_t sn_v_y, srx_sdf__SdfRectPod_t sn_v_rect, uint16_t sn_v_radius_px, uint32_t sn_v_fill_argb, uint16_t sn_v_border_width_px, uint32_t sn_v_border_argb, uint8_t sn_v_clip_cov, uint8_t sn_v_sdf_aa);
uint32_t sn_render_pacer_verify(void);
uint32_t sn_render_native_pacer_verify(void);
uint32_t sn_render_failover_verify(void);
uint32_t sn_render_tile_cache_verify(void);
uint32_t sn_render_sdf_verify(void);

#ifdef __cplusplus
}
#endif

#endif /* SRX_ABI_PN_RENDER_H */
