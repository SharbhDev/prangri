#ifndef SRX_ABI_PN_DIFF_H
#define SRX_ABI_PN_DIFF_H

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

typedef struct srx_fg_iou__FgIouAcc {
    uint64_t fg_left_pixels;
    uint64_t fg_right_pixels;
    uint64_t fg_intersection;
    uint64_t fg_union;
    uint8_t bg_r;
    uint8_t bg_g;
    uint8_t bg_b;
    uint8_t bg_a;
    uint8_t max_channel_delta;
} srx_fg_iou__FgIouAcc_t;
_Static_assert(sizeof(srx_fg_iou__FgIouAcc_t) == 40u, "srx_fg_iou__FgIouAcc_t size");
_Static_assert(offsetof(srx_fg_iou__FgIouAcc_t, fg_left_pixels) == 0u, "srx_fg_iou__FgIouAcc_t.fg_left_pixels");
_Static_assert(offsetof(srx_fg_iou__FgIouAcc_t, fg_right_pixels) == 8u, "srx_fg_iou__FgIouAcc_t.fg_right_pixels");
_Static_assert(offsetof(srx_fg_iou__FgIouAcc_t, fg_intersection) == 16u, "srx_fg_iou__FgIouAcc_t.fg_intersection");
_Static_assert(offsetof(srx_fg_iou__FgIouAcc_t, fg_union) == 24u, "srx_fg_iou__FgIouAcc_t.fg_union");
_Static_assert(offsetof(srx_fg_iou__FgIouAcc_t, bg_r) == 32u, "srx_fg_iou__FgIouAcc_t.bg_r");
_Static_assert(offsetof(srx_fg_iou__FgIouAcc_t, bg_g) == 33u, "srx_fg_iou__FgIouAcc_t.bg_g");
_Static_assert(offsetof(srx_fg_iou__FgIouAcc_t, bg_b) == 34u, "srx_fg_iou__FgIouAcc_t.bg_b");
_Static_assert(offsetof(srx_fg_iou__FgIouAcc_t, bg_a) == 35u, "srx_fg_iou__FgIouAcc_t.bg_a");
_Static_assert(offsetof(srx_fg_iou__FgIouAcc_t, max_channel_delta) == 36u, "srx_fg_iou__FgIouAcc_t.max_channel_delta");

typedef struct srx_fg_iou__FgIouReportPod {
    uint64_t fg_left_pixels;
    uint64_t fg_right_pixels;
    uint64_t fg_intersection;
    uint64_t fg_union;
    uint32_t fg_iou_ppm;
} srx_fg_iou__FgIouReportPod_t;
_Static_assert(sizeof(srx_fg_iou__FgIouReportPod_t) == 40u, "srx_fg_iou__FgIouReportPod_t size");
_Static_assert(offsetof(srx_fg_iou__FgIouReportPod_t, fg_left_pixels) == 0u, "srx_fg_iou__FgIouReportPod_t.fg_left_pixels");
_Static_assert(offsetof(srx_fg_iou__FgIouReportPod_t, fg_right_pixels) == 8u, "srx_fg_iou__FgIouReportPod_t.fg_right_pixels");
_Static_assert(offsetof(srx_fg_iou__FgIouReportPod_t, fg_intersection) == 16u, "srx_fg_iou__FgIouReportPod_t.fg_intersection");
_Static_assert(offsetof(srx_fg_iou__FgIouReportPod_t, fg_union) == 24u, "srx_fg_iou__FgIouReportPod_t.fg_union");
_Static_assert(offsetof(srx_fg_iou__FgIouReportPod_t, fg_iou_ppm) == 32u, "srx_fg_iou__FgIouReportPod_t.fg_iou_ppm");

typedef struct srx_pixeldiff__PixelDiffAcc {
    uint64_t diff_pixels;
    uint64_t sum_delta;
    uint64_t left_fnv1a64;
    uint64_t right_fnv1a64;
    uint32_t width;
    uint32_t height;
    uint32_t max_diff_ratio_ppm;
    uint32_t idx;
    uint32_t min_x;
    uint32_t min_y;
    uint32_t max_x;
    uint32_t max_y;
    uint8_t max_channel_delta;
    uint8_t max_delta_obs;
} srx_pixeldiff__PixelDiffAcc_t;
_Static_assert(sizeof(srx_pixeldiff__PixelDiffAcc_t) == 72u, "srx_pixeldiff__PixelDiffAcc_t size");
_Static_assert(offsetof(srx_pixeldiff__PixelDiffAcc_t, diff_pixels) == 0u, "srx_pixeldiff__PixelDiffAcc_t.diff_pixels");
_Static_assert(offsetof(srx_pixeldiff__PixelDiffAcc_t, sum_delta) == 8u, "srx_pixeldiff__PixelDiffAcc_t.sum_delta");
_Static_assert(offsetof(srx_pixeldiff__PixelDiffAcc_t, left_fnv1a64) == 16u, "srx_pixeldiff__PixelDiffAcc_t.left_fnv1a64");
_Static_assert(offsetof(srx_pixeldiff__PixelDiffAcc_t, right_fnv1a64) == 24u, "srx_pixeldiff__PixelDiffAcc_t.right_fnv1a64");
_Static_assert(offsetof(srx_pixeldiff__PixelDiffAcc_t, width) == 32u, "srx_pixeldiff__PixelDiffAcc_t.width");
_Static_assert(offsetof(srx_pixeldiff__PixelDiffAcc_t, height) == 36u, "srx_pixeldiff__PixelDiffAcc_t.height");
_Static_assert(offsetof(srx_pixeldiff__PixelDiffAcc_t, max_diff_ratio_ppm) == 40u, "srx_pixeldiff__PixelDiffAcc_t.max_diff_ratio_ppm");
_Static_assert(offsetof(srx_pixeldiff__PixelDiffAcc_t, idx) == 44u, "srx_pixeldiff__PixelDiffAcc_t.idx");
_Static_assert(offsetof(srx_pixeldiff__PixelDiffAcc_t, min_x) == 48u, "srx_pixeldiff__PixelDiffAcc_t.min_x");
_Static_assert(offsetof(srx_pixeldiff__PixelDiffAcc_t, min_y) == 52u, "srx_pixeldiff__PixelDiffAcc_t.min_y");
_Static_assert(offsetof(srx_pixeldiff__PixelDiffAcc_t, max_x) == 56u, "srx_pixeldiff__PixelDiffAcc_t.max_x");
_Static_assert(offsetof(srx_pixeldiff__PixelDiffAcc_t, max_y) == 60u, "srx_pixeldiff__PixelDiffAcc_t.max_y");
_Static_assert(offsetof(srx_pixeldiff__PixelDiffAcc_t, max_channel_delta) == 64u, "srx_pixeldiff__PixelDiffAcc_t.max_channel_delta");
_Static_assert(offsetof(srx_pixeldiff__PixelDiffAcc_t, max_delta_obs) == 65u, "srx_pixeldiff__PixelDiffAcc_t.max_delta_obs");

typedef struct srx_pixeldiff__PixelDiffReportPod {
    uint64_t total_pixels;
    uint64_t diff_pixels;
    uint64_t left_fnv1a64;
    uint64_t right_fnv1a64;
    uint32_t width;
    uint32_t height;
    uint32_t diff_ratio_ppm;
    uint32_t mean_abs_delta_x100;
    int32_t bbox_x;
    int32_t bbox_y;
    uint32_t bbox_w;
    uint32_t bbox_h;
    uint8_t max_channel_delta_observed;
    uint8_t has_bbox;
    uint8_t passed;
} srx_pixeldiff__PixelDiffReportPod_t;
_Static_assert(sizeof(srx_pixeldiff__PixelDiffReportPod_t) == 72u, "srx_pixeldiff__PixelDiffReportPod_t size");
_Static_assert(offsetof(srx_pixeldiff__PixelDiffReportPod_t, total_pixels) == 0u, "srx_pixeldiff__PixelDiffReportPod_t.total_pixels");
_Static_assert(offsetof(srx_pixeldiff__PixelDiffReportPod_t, diff_pixels) == 8u, "srx_pixeldiff__PixelDiffReportPod_t.diff_pixels");
_Static_assert(offsetof(srx_pixeldiff__PixelDiffReportPod_t, left_fnv1a64) == 16u, "srx_pixeldiff__PixelDiffReportPod_t.left_fnv1a64");
_Static_assert(offsetof(srx_pixeldiff__PixelDiffReportPod_t, right_fnv1a64) == 24u, "srx_pixeldiff__PixelDiffReportPod_t.right_fnv1a64");
_Static_assert(offsetof(srx_pixeldiff__PixelDiffReportPod_t, width) == 32u, "srx_pixeldiff__PixelDiffReportPod_t.width");
_Static_assert(offsetof(srx_pixeldiff__PixelDiffReportPod_t, height) == 36u, "srx_pixeldiff__PixelDiffReportPod_t.height");
_Static_assert(offsetof(srx_pixeldiff__PixelDiffReportPod_t, diff_ratio_ppm) == 40u, "srx_pixeldiff__PixelDiffReportPod_t.diff_ratio_ppm");
_Static_assert(offsetof(srx_pixeldiff__PixelDiffReportPod_t, mean_abs_delta_x100) == 44u, "srx_pixeldiff__PixelDiffReportPod_t.mean_abs_delta_x100");
_Static_assert(offsetof(srx_pixeldiff__PixelDiffReportPod_t, bbox_x) == 48u, "srx_pixeldiff__PixelDiffReportPod_t.bbox_x");
_Static_assert(offsetof(srx_pixeldiff__PixelDiffReportPod_t, bbox_y) == 52u, "srx_pixeldiff__PixelDiffReportPod_t.bbox_y");
_Static_assert(offsetof(srx_pixeldiff__PixelDiffReportPod_t, bbox_w) == 56u, "srx_pixeldiff__PixelDiffReportPod_t.bbox_w");
_Static_assert(offsetof(srx_pixeldiff__PixelDiffReportPod_t, bbox_h) == 60u, "srx_pixeldiff__PixelDiffReportPod_t.bbox_h");
_Static_assert(offsetof(srx_pixeldiff__PixelDiffReportPod_t, max_channel_delta_observed) == 64u, "srx_pixeldiff__PixelDiffReportPod_t.max_channel_delta_observed");
_Static_assert(offsetof(srx_pixeldiff__PixelDiffReportPod_t, has_bbox) == 65u, "srx_pixeldiff__PixelDiffReportPod_t.has_bbox");
_Static_assert(offsetof(srx_pixeldiff__PixelDiffReportPod_t, passed) == 66u, "srx_pixeldiff__PixelDiffReportPod_t.passed");

typedef struct srx_arr_u8_256 {
    uint8_t data[256u];
} srx_arr_u8_256_t;
_Static_assert(sizeof(srx_arr_u8_256_t) == 256u, "srx_arr_u8_256_t size");

typedef struct srx_ppm__PpmBuf256 {
    uint32_t len;
    srx_arr_u8_256_t bytes;
} srx_ppm__PpmBuf256_t;
_Static_assert(sizeof(srx_ppm__PpmBuf256_t) == 260u, "srx_ppm__PpmBuf256_t size");
_Static_assert(offsetof(srx_ppm__PpmBuf256_t, len) == 0u, "srx_ppm__PpmBuf256_t.len");
_Static_assert(offsetof(srx_ppm__PpmBuf256_t, bytes) == 4u, "srx_ppm__PpmBuf256_t.bytes");

typedef struct srx_ppm__PpmHeaderOut {
    uint64_t fnv1a64;
    uint32_t width;
    uint32_t height;
    uint32_t maxval;
    uint32_t data_offset;
    uint32_t expected_payload;
    uint32_t actual_payload;
    uint8_t status;
} srx_ppm__PpmHeaderOut_t;
_Static_assert(sizeof(srx_ppm__PpmHeaderOut_t) == 40u, "srx_ppm__PpmHeaderOut_t size");
_Static_assert(offsetof(srx_ppm__PpmHeaderOut_t, fnv1a64) == 0u, "srx_ppm__PpmHeaderOut_t.fnv1a64");
_Static_assert(offsetof(srx_ppm__PpmHeaderOut_t, width) == 8u, "srx_ppm__PpmHeaderOut_t.width");
_Static_assert(offsetof(srx_ppm__PpmHeaderOut_t, height) == 12u, "srx_ppm__PpmHeaderOut_t.height");
_Static_assert(offsetof(srx_ppm__PpmHeaderOut_t, maxval) == 16u, "srx_ppm__PpmHeaderOut_t.maxval");
_Static_assert(offsetof(srx_ppm__PpmHeaderOut_t, data_offset) == 20u, "srx_ppm__PpmHeaderOut_t.data_offset");
_Static_assert(offsetof(srx_ppm__PpmHeaderOut_t, expected_payload) == 24u, "srx_ppm__PpmHeaderOut_t.expected_payload");
_Static_assert(offsetof(srx_ppm__PpmHeaderOut_t, actual_payload) == 28u, "srx_ppm__PpmHeaderOut_t.actual_payload");
_Static_assert(offsetof(srx_ppm__PpmHeaderOut_t, status) == 32u, "srx_ppm__PpmHeaderOut_t.status");

typedef struct srx_ppm__TokenParseOut {
    uint32_t next_pos;
    uint32_t value;
    uint8_t ok;
} srx_ppm__TokenParseOut_t;
_Static_assert(sizeof(srx_ppm__TokenParseOut_t) == 12u, "srx_ppm__TokenParseOut_t size");
_Static_assert(offsetof(srx_ppm__TokenParseOut_t, next_pos) == 0u, "srx_ppm__TokenParseOut_t.next_pos");
_Static_assert(offsetof(srx_ppm__TokenParseOut_t, value) == 4u, "srx_ppm__TokenParseOut_t.value");
_Static_assert(offsetof(srx_ppm__TokenParseOut_t, ok) == 8u, "srx_ppm__TokenParseOut_t.ok");

typedef struct srx_swatch__SwatchColorsPod {
    uint32_t bg_canvas;
    uint32_t bg_recessed;
    uint32_t fg_primary;
    uint32_t fg_muted;
    uint32_t border;
    uint32_t accent;
} srx_swatch__SwatchColorsPod_t;
_Static_assert(sizeof(srx_swatch__SwatchColorsPod_t) == 24u, "srx_swatch__SwatchColorsPod_t size");
_Static_assert(offsetof(srx_swatch__SwatchColorsPod_t, bg_canvas) == 0u, "srx_swatch__SwatchColorsPod_t.bg_canvas");
_Static_assert(offsetof(srx_swatch__SwatchColorsPod_t, bg_recessed) == 4u, "srx_swatch__SwatchColorsPod_t.bg_recessed");
_Static_assert(offsetof(srx_swatch__SwatchColorsPod_t, fg_primary) == 8u, "srx_swatch__SwatchColorsPod_t.fg_primary");
_Static_assert(offsetof(srx_swatch__SwatchColorsPod_t, fg_muted) == 12u, "srx_swatch__SwatchColorsPod_t.fg_muted");
_Static_assert(offsetof(srx_swatch__SwatchColorsPod_t, border) == 16u, "srx_swatch__SwatchColorsPod_t.border");
_Static_assert(offsetof(srx_swatch__SwatchColorsPod_t, accent) == 20u, "srx_swatch__SwatchColorsPod_t.accent");

typedef struct srx_swatch__SafetyCardColorsPod {
    uint32_t bg;
    uint32_t fg;
    uint32_t border;
} srx_swatch__SafetyCardColorsPod_t;
_Static_assert(sizeof(srx_swatch__SafetyCardColorsPod_t) == 12u, "srx_swatch__SafetyCardColorsPod_t size");
_Static_assert(offsetof(srx_swatch__SafetyCardColorsPod_t, bg) == 0u, "srx_swatch__SafetyCardColorsPod_t.bg");
_Static_assert(offsetof(srx_swatch__SafetyCardColorsPod_t, fg) == 4u, "srx_swatch__SafetyCardColorsPod_t.fg");
_Static_assert(offsetof(srx_swatch__SafetyCardColorsPod_t, border) == 8u, "srx_swatch__SafetyCardColorsPod_t.border");

typedef struct srx_swatch__SwatchRectOp {
    int32_t x;
    int32_t y;
    uint32_t w;
    uint32_t h;
    uint32_t color_argb;
    uint16_t radius_px;
    uint8_t band;
    uint8_t valid;
} srx_swatch__SwatchRectOp_t;
_Static_assert(sizeof(srx_swatch__SwatchRectOp_t) == 24u, "srx_swatch__SwatchRectOp_t size");
_Static_assert(offsetof(srx_swatch__SwatchRectOp_t, x) == 0u, "srx_swatch__SwatchRectOp_t.x");
_Static_assert(offsetof(srx_swatch__SwatchRectOp_t, y) == 4u, "srx_swatch__SwatchRectOp_t.y");
_Static_assert(offsetof(srx_swatch__SwatchRectOp_t, w) == 8u, "srx_swatch__SwatchRectOp_t.w");
_Static_assert(offsetof(srx_swatch__SwatchRectOp_t, h) == 12u, "srx_swatch__SwatchRectOp_t.h");
_Static_assert(offsetof(srx_swatch__SwatchRectOp_t, color_argb) == 16u, "srx_swatch__SwatchRectOp_t.color_argb");
_Static_assert(offsetof(srx_swatch__SwatchRectOp_t, radius_px) == 20u, "srx_swatch__SwatchRectOp_t.radius_px");
_Static_assert(offsetof(srx_swatch__SwatchRectOp_t, band) == 22u, "srx_swatch__SwatchRectOp_t.band");
_Static_assert(offsetof(srx_swatch__SwatchRectOp_t, valid) == 23u, "srx_swatch__SwatchRectOp_t.valid");

srx_fg_iou__FgIouAcc_t sn_fg_iou__fg_iou_init(uint32_t sn_v_bg_argb, uint8_t sn_v_max_channel_delta);
void sn_fg_iou__fg_iou_step(srx_fg_iou__FgIouAcc_t * sn_v_acc, uint8_t sn_v_lr, uint8_t sn_v_lg, uint8_t sn_v_lb, uint8_t sn_v_la, uint8_t sn_v_rr, uint8_t sn_v_rg, uint8_t sn_v_rb, uint8_t sn_v_ra);
srx_fg_iou__FgIouReportPod_t sn_fg_iou__fg_iou_finish(const srx_fg_iou__FgIouAcc_t * sn_v_acc);
uint8_t sn_fg_iou__fg_iou_passed(const srx_fg_iou__FgIouReportPod_t * sn_v_report, uint32_t sn_v_min_fg_iou_ppm);
uint8_t sn_pixeldiff__pixeldiff_check_dims(uint32_t sn_v_lw, uint32_t sn_v_lh, uint32_t sn_v_rw, uint32_t sn_v_rh);
uint64_t sn_pixeldiff__pixeldiff_ppm_header_fnv1a64(uint32_t sn_v_width, uint32_t sn_v_height);
uint8_t sn_pixeldiff__pixeldiff_max_delta(uint8_t sn_v_lr, uint8_t sn_v_lg, uint8_t sn_v_lb, uint8_t sn_v_la, uint8_t sn_v_rr, uint8_t sn_v_rg, uint8_t sn_v_rb, uint8_t sn_v_ra);
srx_pixeldiff__PixelDiffAcc_t sn_pixeldiff__pixeldiff_init(uint32_t sn_v_width, uint32_t sn_v_height, uint8_t sn_v_max_channel_delta, uint32_t sn_v_max_diff_ratio_ppm);
uint8_t sn_pixeldiff__pixeldiff_step(srx_pixeldiff__PixelDiffAcc_t * sn_v_acc, uint8_t sn_v_lr, uint8_t sn_v_lg, uint8_t sn_v_lb, uint8_t sn_v_la, uint8_t sn_v_rr, uint8_t sn_v_rg, uint8_t sn_v_rb, uint8_t sn_v_ra);
srx_pixeldiff__PixelDiffReportPod_t sn_pixeldiff__pixeldiff_finish(const srx_pixeldiff__PixelDiffAcc_t * sn_v_acc);
uint32_t sn_pixeldiff__pixeldiff_heatmap_argb(uint8_t sn_v_lr, uint8_t sn_v_lg, uint8_t sn_v_lb, uint8_t sn_v_la, uint8_t sn_v_rr, uint8_t sn_v_rg, uint8_t sn_v_rb, uint8_t sn_v_ra, uint8_t sn_v_max_channel_delta);
srx_ppm__PpmBuf256_t sn_ppm__ppm_buf_new(void);
uint8_t sn_ppm__ppm_buf_push(srx_ppm__PpmBuf256_t * sn_v_b, uint8_t sn_v_byte);
srx_ppm__PpmHeaderOut_t sn_ppm__ppm_parse_header_and_hash(const srx_ppm__PpmBuf256_t * sn_v_buf, uint32_t sn_v_total_bytes);
uint32_t sn_ppm__ppm_pixel_argb(const srx_ppm__PpmBuf256_t * sn_v_buf, uint32_t sn_v_data_offset, uint32_t sn_v_width, uint32_t sn_v_x, uint32_t sn_v_y);
srx_swatch__SwatchRectOp_t sn_swatch__swatch_sheet_op(uint32_t sn_v_index, srx_swatch__SwatchColorsPod_t sn_v_colors, srx_swatch__SafetyCardColorsPod_t sn_v_low, srx_swatch__SafetyCardColorsPod_t sn_v_med, srx_swatch__SafetyCardColorsPod_t sn_v_high, srx_swatch__SafetyCardColorsPod_t sn_v_blocked);
uint32_t sn_diff_pixeldiff_verify(void);
uint32_t sn_diff_ppm_verify(void);
uint32_t sn_diff_swatch_verify(void);
uint32_t sn_diff_fg_iou_verify(void);

#endif /* SRX_ABI_PN_DIFF_H */
