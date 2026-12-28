#ifndef SRX_ABI_PN_SBC_H
#define SRX_ABI_PN_SBC_H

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

typedef struct srx_arr_u32_256 {
    uint32_t data[256u];
} srx_arr_u32_256_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_u32_256_t) == 1024u, "srx_arr_u32_256_t size");

typedef struct srx_color__C8Palette256 {
    uint32_t len;
    srx_arr_u32_256_t entries;
} srx_color__C8Palette256_t;
SRX_STATIC_ASSERT(sizeof(srx_color__C8Palette256_t) == 1028u, "srx_color__C8Palette256_t size");
SRX_STATIC_ASSERT(offsetof(srx_color__C8Palette256_t, len) == 0u, "srx_color__C8Palette256_t.len");
SRX_STATIC_ASSERT(offsetof(srx_color__C8Palette256_t, entries) == 4u, "srx_color__C8Palette256_t.entries");

typedef struct srx_color__Rgb8Pod {
    uint8_t r;
    uint8_t g;
    uint8_t b;
    uint8_t pad;
} srx_color__Rgb8Pod_t;
SRX_STATIC_ASSERT(sizeof(srx_color__Rgb8Pod_t) == 4u, "srx_color__Rgb8Pod_t size");
SRX_STATIC_ASSERT(offsetof(srx_color__Rgb8Pod_t, r) == 0u, "srx_color__Rgb8Pod_t.r");
SRX_STATIC_ASSERT(offsetof(srx_color__Rgb8Pod_t, g) == 1u, "srx_color__Rgb8Pod_t.g");
SRX_STATIC_ASSERT(offsetof(srx_color__Rgb8Pod_t, b) == 2u, "srx_color__Rgb8Pod_t.b");
SRX_STATIC_ASSERT(offsetof(srx_color__Rgb8Pod_t, pad) == 3u, "srx_color__Rgb8Pod_t.pad");

typedef struct srx_color__PaletteSlotOut {
    uint8_t slot;
    uint8_t status;
} srx_color__PaletteSlotOut_t;
SRX_STATIC_ASSERT(sizeof(srx_color__PaletteSlotOut_t) == 2u, "srx_color__PaletteSlotOut_t size");
SRX_STATIC_ASSERT(offsetof(srx_color__PaletteSlotOut_t, slot) == 0u, "srx_color__PaletteSlotOut_t.slot");
SRX_STATIC_ASSERT(offsetof(srx_color__PaletteSlotOut_t, status) == 1u, "srx_color__PaletteSlotOut_t.status");

typedef struct srx_display__G14SamplePod {
    uint64_t idle_rss_bytes;
    uint32_t width;
    uint32_t height;
    uint32_t dormant_cpu_millipct;
    uint32_t idle_timers;
    uint32_t busy_write_rejects;
} srx_display__G14SamplePod_t;
SRX_STATIC_ASSERT(sizeof(srx_display__G14SamplePod_t) == 32u, "srx_display__G14SamplePod_t size");
SRX_STATIC_ASSERT(offsetof(srx_display__G14SamplePod_t, idle_rss_bytes) == 0u, "srx_display__G14SamplePod_t.idle_rss_bytes");
SRX_STATIC_ASSERT(offsetof(srx_display__G14SamplePod_t, width) == 8u, "srx_display__G14SamplePod_t.width");
SRX_STATIC_ASSERT(offsetof(srx_display__G14SamplePod_t, height) == 12u, "srx_display__G14SamplePod_t.height");
SRX_STATIC_ASSERT(offsetof(srx_display__G14SamplePod_t, dormant_cpu_millipct) == 16u, "srx_display__G14SamplePod_t.dormant_cpu_millipct");
SRX_STATIC_ASSERT(offsetof(srx_display__G14SamplePod_t, idle_timers) == 20u, "srx_display__G14SamplePod_t.idle_timers");
SRX_STATIC_ASSERT(offsetof(srx_display__G14SamplePod_t, busy_write_rejects) == 24u, "srx_display__G14SamplePod_t.busy_write_rejects");

typedef struct srx_display__G14VerdictPod {
    uint8_t within_probe_rss_target;
    uint8_t within_dormant_cpu_target;
    uint8_t within_1080p_cap;
    uint8_t stop_loss_triggered;
    uint8_t passed;
} srx_display__G14VerdictPod_t;
SRX_STATIC_ASSERT(sizeof(srx_display__G14VerdictPod_t) == 5u, "srx_display__G14VerdictPod_t size");
SRX_STATIC_ASSERT(offsetof(srx_display__G14VerdictPod_t, within_probe_rss_target) == 0u, "srx_display__G14VerdictPod_t.within_probe_rss_target");
SRX_STATIC_ASSERT(offsetof(srx_display__G14VerdictPod_t, within_dormant_cpu_target) == 1u, "srx_display__G14VerdictPod_t.within_dormant_cpu_target");
SRX_STATIC_ASSERT(offsetof(srx_display__G14VerdictPod_t, within_1080p_cap) == 2u, "srx_display__G14VerdictPod_t.within_1080p_cap");
SRX_STATIC_ASSERT(offsetof(srx_display__G14VerdictPod_t, stop_loss_triggered) == 3u, "srx_display__G14VerdictPod_t.stop_loss_triggered");
SRX_STATIC_ASSERT(offsetof(srx_display__G14VerdictPod_t, passed) == 4u, "srx_display__G14VerdictPod_t.passed");

typedef struct srx_display__SbcSwapState {
    uint32_t frames_presented;
    uint32_t busy_write_rejects;
    uint8_t front_slot;
    uint8_t slot0_busy;
    uint8_t slot1_busy;
} srx_display__SbcSwapState_t;
SRX_STATIC_ASSERT(sizeof(srx_display__SbcSwapState_t) == 12u, "srx_display__SbcSwapState_t size");
SRX_STATIC_ASSERT(offsetof(srx_display__SbcSwapState_t, frames_presented) == 0u, "srx_display__SbcSwapState_t.frames_presented");
SRX_STATIC_ASSERT(offsetof(srx_display__SbcSwapState_t, busy_write_rejects) == 4u, "srx_display__SbcSwapState_t.busy_write_rejects");
SRX_STATIC_ASSERT(offsetof(srx_display__SbcSwapState_t, front_slot) == 8u, "srx_display__SbcSwapState_t.front_slot");
SRX_STATIC_ASSERT(offsetof(srx_display__SbcSwapState_t, slot0_busy) == 9u, "srx_display__SbcSwapState_t.slot0_busy");
SRX_STATIC_ASSERT(offsetof(srx_display__SbcSwapState_t, slot1_busy) == 10u, "srx_display__SbcSwapState_t.slot1_busy");

typedef struct srx_arr_u32_64 {
    uint32_t data[64u];
} srx_arr_u32_64_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_u32_64_t) == 256u, "srx_arr_u32_64_t size");

typedef struct srx_arr_u8_64 {
    uint8_t data[64u];
} srx_arr_u8_64_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_u8_64_t) == 64u, "srx_arr_u8_64_t size");

typedef struct srx_grid__DirtyGrid64 {
    uint32_t origin_x;
    uint32_t origin_y;
    uint32_t cols;
    uint32_t rows;
    srx_arr_u32_64_t cur_x0;
    srx_arr_u32_64_t cur_x1;
    srx_arr_u32_64_t prev_x0;
    srx_arr_u32_64_t prev_x1;
    srx_arr_u8_64_t cur_dirty;
    srx_arr_u8_64_t prev_dirty;
} srx_grid__DirtyGrid64_t;
SRX_STATIC_ASSERT(sizeof(srx_grid__DirtyGrid64_t) == 1168u, "srx_grid__DirtyGrid64_t size");
SRX_STATIC_ASSERT(offsetof(srx_grid__DirtyGrid64_t, origin_x) == 0u, "srx_grid__DirtyGrid64_t.origin_x");
SRX_STATIC_ASSERT(offsetof(srx_grid__DirtyGrid64_t, origin_y) == 4u, "srx_grid__DirtyGrid64_t.origin_y");
SRX_STATIC_ASSERT(offsetof(srx_grid__DirtyGrid64_t, cols) == 8u, "srx_grid__DirtyGrid64_t.cols");
SRX_STATIC_ASSERT(offsetof(srx_grid__DirtyGrid64_t, rows) == 12u, "srx_grid__DirtyGrid64_t.rows");
SRX_STATIC_ASSERT(offsetof(srx_grid__DirtyGrid64_t, cur_x0) == 16u, "srx_grid__DirtyGrid64_t.cur_x0");
SRX_STATIC_ASSERT(offsetof(srx_grid__DirtyGrid64_t, cur_x1) == 272u, "srx_grid__DirtyGrid64_t.cur_x1");
SRX_STATIC_ASSERT(offsetof(srx_grid__DirtyGrid64_t, prev_x0) == 528u, "srx_grid__DirtyGrid64_t.prev_x0");
SRX_STATIC_ASSERT(offsetof(srx_grid__DirtyGrid64_t, prev_x1) == 784u, "srx_grid__DirtyGrid64_t.prev_x1");
SRX_STATIC_ASSERT(offsetof(srx_grid__DirtyGrid64_t, cur_dirty) == 1040u, "srx_grid__DirtyGrid64_t.cur_dirty");
SRX_STATIC_ASSERT(offsetof(srx_grid__DirtyGrid64_t, prev_dirty) == 1104u, "srx_grid__DirtyGrid64_t.prev_dirty");

typedef struct srx_grid__GridDamageRect {
    uint32_t x;
    uint32_t y;
    uint32_t width;
    uint32_t height;
    uint8_t valid;
} srx_grid__GridDamageRect_t;
SRX_STATIC_ASSERT(sizeof(srx_grid__GridDamageRect_t) == 20u, "srx_grid__GridDamageRect_t size");
SRX_STATIC_ASSERT(offsetof(srx_grid__GridDamageRect_t, x) == 0u, "srx_grid__GridDamageRect_t.x");
SRX_STATIC_ASSERT(offsetof(srx_grid__GridDamageRect_t, y) == 4u, "srx_grid__GridDamageRect_t.y");
SRX_STATIC_ASSERT(offsetof(srx_grid__GridDamageRect_t, width) == 8u, "srx_grid__GridDamageRect_t.width");
SRX_STATIC_ASSERT(offsetof(srx_grid__GridDamageRect_t, height) == 12u, "srx_grid__GridDamageRect_t.height");
SRX_STATIC_ASSERT(offsetof(srx_grid__GridDamageRect_t, valid) == 16u, "srx_grid__GridDamageRect_t.valid");

typedef struct srx_arr_u32_8 {
    uint32_t data[8u];
} srx_arr_u32_8_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_u32_8_t) == 32u, "srx_arr_u32_8_t size");

typedef struct srx_input__FocusRing8 {
    uint32_t len;
    uint32_t index;
    srx_arr_u32_8_t panes;
} srx_input__FocusRing8_t;
SRX_STATIC_ASSERT(sizeof(srx_input__FocusRing8_t) == 40u, "srx_input__FocusRing8_t size");
SRX_STATIC_ASSERT(offsetof(srx_input__FocusRing8_t, len) == 0u, "srx_input__FocusRing8_t.len");
SRX_STATIC_ASSERT(offsetof(srx_input__FocusRing8_t, index) == 4u, "srx_input__FocusRing8_t.index");
SRX_STATIC_ASSERT(offsetof(srx_input__FocusRing8_t, panes) == 8u, "srx_input__FocusRing8_t.panes");

typedef struct srx_input__AnsiBuf64 {
    uint32_t len;
    srx_arr_u8_64_t bytes;
} srx_input__AnsiBuf64_t;
SRX_STATIC_ASSERT(sizeof(srx_input__AnsiBuf64_t) == 68u, "srx_input__AnsiBuf64_t size");
SRX_STATIC_ASSERT(offsetof(srx_input__AnsiBuf64_t, len) == 0u, "srx_input__AnsiBuf64_t.len");
SRX_STATIC_ASSERT(offsetof(srx_input__AnsiBuf64_t, bytes) == 4u, "srx_input__AnsiBuf64_t.bytes");

typedef struct srx_arr_u32_32 {
    uint32_t data[32u];
} srx_arr_u32_32_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_u32_32_t) == 128u, "srx_arr_u32_32_t size");

typedef struct srx_arr_u8_32 {
    uint8_t data[32u];
} srx_arr_u8_32_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_u8_32_t) == 32u, "srx_arr_u8_32_t size");

typedef struct srx_input__AnsiKeyList32 {
    uint32_t len;
    srx_arr_u32_32_t codes;
    srx_arr_u8_32_t kinds;
} srx_input__AnsiKeyList32_t;
SRX_STATIC_ASSERT(sizeof(srx_input__AnsiKeyList32_t) == 164u, "srx_input__AnsiKeyList32_t size");
SRX_STATIC_ASSERT(offsetof(srx_input__AnsiKeyList32_t, len) == 0u, "srx_input__AnsiKeyList32_t.len");
SRX_STATIC_ASSERT(offsetof(srx_input__AnsiKeyList32_t, codes) == 4u, "srx_input__AnsiKeyList32_t.codes");
SRX_STATIC_ASSERT(offsetof(srx_input__AnsiKeyList32_t, kinds) == 132u, "srx_input__AnsiKeyList32_t.kinds");

uint16_t sn_color__sbc_pack_rgb565(uint8_t sn_v_r, uint8_t sn_v_g, uint8_t sn_v_b);
srx_color__Rgb8Pod_t sn_color__sbc_unpack_rgb565(uint16_t sn_v_pixel);
srx_color__C8Palette256_t sn_color__c8_palette_new(uint32_t sn_v_bg_canvas_argb);
uint8_t sn_color__c8_palette_has(const srx_color__C8Palette256_t * sn_v_p, uint8_t sn_v_index);
uint32_t sn_color__c8_palette_get(const srx_color__C8Palette256_t * sn_v_p, uint8_t sn_v_index);
srx_color__PaletteSlotOut_t sn_color__c8_palette_push(srx_color__C8Palette256_t * sn_v_p, uint32_t sn_v_argb);
srx_color__PaletteSlotOut_t sn_color__c8_palette_find_exact(const srx_color__C8Palette256_t * sn_v_p, uint32_t sn_v_argb);
srx_color__PaletteSlotOut_t sn_color__c8_palette_find_or_insert(srx_color__C8Palette256_t * sn_v_p, uint32_t sn_v_argb);
uint8_t sn_color__c8_palette_find_nearest(const srx_color__C8Palette256_t * sn_v_p, uint32_t sn_v_argb);
srx_display__G14VerdictPod_t sn_display__g14_evaluate_budget(srx_display__G14SamplePod_t sn_v_sample);
srx_display__SbcSwapState_t sn_display__swap_state_new(void);
uint8_t sn_display__swap_can_write(const srx_display__SbcSwapState_t * sn_v_st, uint8_t sn_v_slot);
uint8_t sn_display__swap_acquire_back(const srx_display__SbcSwapState_t * sn_v_st);
uint8_t sn_display__swap_present(srx_display__SbcSwapState_t * sn_v_st, uint8_t sn_v_slot);
uint8_t sn_display__swap_release(srx_display__SbcSwapState_t * sn_v_st, uint8_t sn_v_slot);
srx_grid__DirtyGrid64_t sn_grid__dirty_grid_new(uint32_t sn_v_origin_x, uint32_t sn_v_origin_y, uint32_t sn_v_cols, uint32_t sn_v_rows);
uint8_t sn_grid__dirty_grid_mark_span(srx_grid__DirtyGrid64_t * sn_v_g, uint32_t sn_v_row, uint32_t sn_v_col_start, uint32_t sn_v_col_count);
uint32_t sn_grid__dirty_grid_mark_all(srx_grid__DirtyGrid64_t * sn_v_g);
uint32_t sn_grid__dirty_grid_dirty_row_count(const srx_grid__DirtyGrid64_t * sn_v_g);
uint8_t sn_grid__dirty_grid_has_pending_damage(const srx_grid__DirtyGrid64_t * sn_v_g);
srx_grid__GridDamageRect_t sn_grid__dirty_grid_row_damage(const srx_grid__DirtyGrid64_t * sn_v_g, uint32_t sn_v_row);
uint32_t sn_grid__dirty_grid_commit_flush(srx_grid__DirtyGrid64_t * sn_v_g);
srx_input__FocusRing8_t sn_input__focus_ring_new(void);
uint8_t sn_input__focus_ring_push(srx_input__FocusRing8_t * sn_v_r, uint32_t sn_v_pane_id);
uint32_t sn_input__focus_ring_active(const srx_input__FocusRing8_t * sn_v_r);
uint32_t sn_input__focus_ring_next(srx_input__FocusRing8_t * sn_v_r);
uint32_t sn_input__focus_ring_prev(srx_input__FocusRing8_t * sn_v_r);
uint8_t sn_input__focus_ring_focus(srx_input__FocusRing8_t * sn_v_r, uint32_t sn_v_pane_id);
uint8_t sn_input__focus_ring_verify_scc(const srx_input__FocusRing8_t * sn_v_r);
srx_input__AnsiBuf64_t sn_input__ansi_buf_new(void);
uint8_t sn_input__ansi_buf_push(srx_input__AnsiBuf64_t * sn_v_b, uint8_t sn_v_byte);
srx_input__AnsiKeyList32_t sn_input__ansi_decode_keys(const srx_input__AnsiBuf64_t * sn_v_buf);
uint32_t sn_sbc_color_verify(void);
uint32_t sn_sbc_grid_verify(void);
uint32_t sn_sbc_input_verify(void);
uint32_t sn_sbc_display_verify(void);

#ifdef __cplusplus
}
#endif

#endif /* SRX_ABI_PN_SBC_H */
