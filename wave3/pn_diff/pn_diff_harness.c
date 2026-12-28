#include <stdio.h>
#include "pn_diff.h"

static_assert(sizeof(srx_fg_iou__FgIouAcc_t) == 40u, "FgIouAcc ABI size");
static_assert(sizeof(srx_fg_iou__FgIouReportPod_t) == 40u, "FgIouReportPod ABI size");

int main(void) {
    if (sn_diff_pixeldiff_verify() != 1u) {
        fprintf(stderr, "diff_pixeldiff_verify failed\n");
        return 1;
    }
    if (sn_diff_ppm_verify() != 1u) {
        fprintf(stderr, "diff_ppm_verify failed\n");
        return 1;
    }
    if (sn_diff_swatch_verify() != 1u) {
        fprintf(stderr, "diff_swatch_verify failed\n");
        return 1;
    }

    srx_pixeldiff__PixelDiffAcc_t acc = sn_pixeldiff__pixeldiff_init(2u, 2u, 10u, 0u);
    (void)sn_pixeldiff__pixeldiff_step(&acc, 10u, 20u, 30u, 255u, 20u, 20u, 30u, 255u);
    (void)sn_pixeldiff__pixeldiff_step(&acc, 10u, 20u, 30u, 255u, 10u, 20u, 30u, 255u);
    (void)sn_pixeldiff__pixeldiff_step(&acc, 10u, 20u, 30u, 255u, 10u, 20u, 30u, 255u);
    (void)sn_pixeldiff__pixeldiff_step(&acc, 10u, 20u, 30u, 255u, 10u, 20u, 30u, 255u);
    srx_pixeldiff__PixelDiffReportPod_t rep = sn_pixeldiff__pixeldiff_finish(&acc);
    if (rep.passed != 1u || rep.diff_pixels != 0u || rep.max_channel_delta_observed != 10u) {
        fprintf(stderr, "pixeldiff tolerance mismatch\n");
        return 1;
    }
    if (rep.has_bbox != 0u) {
        fprintf(stderr, "pixeldiff unexpected bbox\n");
        return 1;
    }
    uint32_t dim_px = sn_pixeldiff__pixeldiff_heatmap_argb(12u, 12u, 12u, 255u, 12u, 12u, 12u, 255u, 0u);
    if (dim_px != 0xFF030303u) {
        fprintf(stderr, "heatmap dimmed pixel mismatch: 0x%08x\n", dim_px);
        return 1;
    }

    srx_ppm__PpmBuf256_t bad = sn_ppm__ppm_buf_new();
    const uint8_t bad_hdr[] = {'P', '6', '\n', '0', ' ', '1', '\n', '2', '5', '5', '\n'};
    for (uint32_t i = 0u; i < 11u; ++i) {
        (void)sn_ppm__ppm_buf_push(&bad, bad_hdr[i]);
    }
    if (sn_ppm__ppm_parse_header_and_hash(&bad, 11u).status != 4u) {
        fprintf(stderr, "ppm zero-dim check failed\n");
        return 1;
    }

    srx_ppm__PpmBuf256_t mv = sn_ppm__ppm_buf_new();
    const uint8_t mv_hdr[] = {'P', '6', '\n', '1', ' ', '1', '\n', '6', '5', '5', '3', '5', '\n'};
    for (uint32_t i = 0u; i < 13u; ++i) {
        (void)sn_ppm__ppm_buf_push(&mv, mv_hdr[i]);
    }
    if (sn_ppm__ppm_parse_header_and_hash(&mv, 13u).status != 3u) {
        fprintf(stderr, "ppm maxval check failed\n");
        return 1;
    }

    /* Zero-width pixeldiff_step must not underflow bbox in pixeldiff_finish. */
    srx_pixeldiff__PixelDiffAcc_t zw = sn_pixeldiff__pixeldiff_init(0u, 0u, 0u, 0u);
    (void)sn_pixeldiff__pixeldiff_step(&zw, 0u, 0u, 0u, 255u, 255u, 0u, 0u, 255u);
    srx_pixeldiff__PixelDiffReportPod_t zw_rep = sn_pixeldiff__pixeldiff_finish(&zw);
    if (zw_rep.has_bbox != 0u || zw_rep.bbox_w != 0u || zw_rep.bbox_h != 0u) {
        fprintf(stderr, "pixeldiff zero-width bbox underflow regression failed\n");
        return 1;
    }

    /* Out-of-row x >= width and huge coordinates must return 0 without wrapping or overflowing. */
    srx_ppm__PpmBuf256_t img = sn_ppm__ppm_buf_new();
    const uint8_t img_bytes[] = {
        'P', '6', '\n', '1', ' ', '2', '\n', '2', '5', '5', '\n',
        10u, 20u, 30u,
        40u, 50u, 60u
    };
    for (uint32_t i = 0u; i < 17u; ++i) {
        (void)sn_ppm__ppm_buf_push(&img, img_bytes[i]);
    }
    if (sn_ppm__ppm_pixel_argb(&img, 11u, 1u, 1u, 0u) != 0u) {
        fprintf(stderr, "ppm out-of-row x >= width wrapped onto next row\n");
        return 1;
    }
    if (sn_ppm__ppm_pixel_argb(&img, 11u, 0u, 0u, 0u) != 0u) {
        fprintf(stderr, "ppm zero-width coordinate was not rejected\n");
        return 1;
    }
    if (sn_ppm__ppm_pixel_argb(&img, 11u, 0xFFFFFFFFu, 0u, 0xFFFFFFFFu) != 0u) {
        fprintf(stderr, "ppm huge coordinate overflow guard failed\n");
        return 1;
    }

    /* Ceiling division parity checks for diff_ratio_ppm. */
    srx_pixeldiff__PixelDiffAcc_t c3 = sn_pixeldiff__pixeldiff_init(3u, 1u, 0u, 333333u);
    (void)sn_pixeldiff__pixeldiff_step(&c3, 10u, 10u, 10u, 255u, 11u, 10u, 10u, 255u);
    (void)sn_pixeldiff__pixeldiff_step(&c3, 10u, 10u, 10u, 255u, 10u, 10u, 10u, 255u);
    (void)sn_pixeldiff__pixeldiff_step(&c3, 10u, 10u, 10u, 255u, 10u, 10u, 10u, 255u);
    srx_pixeldiff__PixelDiffReportPod_t c3_rep = sn_pixeldiff__pixeldiff_finish(&c3);
    if (c3_rep.diff_ratio_ppm != 333334u || c3_rep.passed != 0u) {
        fprintf(stderr, "pixeldiff 3x1 ceil mismatch: ppm=%u passed=%u\n",
                c3_rep.diff_ratio_ppm, c3_rep.passed);
        return 1;
    }

    srx_pixeldiff__PixelDiffAcc_t c16 = sn_pixeldiff__pixeldiff_init(16u, 16u, 0u, 3906u);
    (void)sn_pixeldiff__pixeldiff_step(&c16, 10u, 10u, 10u, 255u, 11u, 10u, 10u, 255u);
    for (uint32_t i = 1u; i < 256u; ++i) {
        (void)sn_pixeldiff__pixeldiff_step(&c16, 10u, 10u, 10u, 255u, 10u, 10u, 10u, 255u);
    }
    srx_pixeldiff__PixelDiffReportPod_t c16_rep = sn_pixeldiff__pixeldiff_finish(&c16);
    if (c16_rep.diff_ratio_ppm != 3907u || c16_rep.passed != 0u) {
        fprintf(stderr, "pixeldiff 16x16 ceil mismatch: ppm=%u passed=%u\n",
                c16_rep.diff_ratio_ppm, c16_rep.passed);
        return 1;
    }

    srx_pixeldiff__PixelDiffAcc_t call = sn_pixeldiff__pixeldiff_init(2u, 2u, 0u, 1000000u);
    for (uint32_t i = 0u; i < 4u; ++i) {
        (void)sn_pixeldiff__pixeldiff_step(&call, 10u, 10u, 10u, 255u, 11u, 10u, 10u, 255u);
    }
    srx_pixeldiff__PixelDiffReportPod_t call_rep = sn_pixeldiff__pixeldiff_finish(&call);
    if (call_rep.diff_ratio_ppm != 1000000u || call_rep.passed != 1u) {
        fprintf(stderr, "pixeldiff 2x2 all-diff clamp mismatch: ppm=%u passed=%u\n",
                call_rep.diff_ratio_ppm, call_rep.passed);
        return 1;
    }

    if (sn_diff_fg_iou_verify() != 1u) {
        fprintf(stderr, "diff_fg_iou_verify failed\n");
        return 1;
    }
    srx_fg_iou__FgIouAcc_t fi = sn_fg_iou__fg_iou_init(0xFF102030u, 2u);
    sn_fg_iou__fg_iou_step(&fi, 0x10u, 0x20u, 0x30u, 0xFFu, 0x12u, 0x20u, 0x30u, 0xFFu); /* within tol */
    sn_fg_iou__fg_iou_step(&fi, 0x40u, 0x20u, 0x30u, 0xFFu, 0x40u, 0x20u, 0x30u, 0xFFu); /* shared fg */
    sn_fg_iou__fg_iou_step(&fi, 0x40u, 0x20u, 0x30u, 0xFFu, 0x10u, 0x20u, 0x30u, 0xFFu); /* left only */
    srx_fg_iou__FgIouReportPod_t fir = sn_fg_iou__fg_iou_finish(&fi);
    if (fir.fg_left_pixels != 2u || fir.fg_right_pixels != 1u ||
        fir.fg_intersection != 1u || fir.fg_union != 2u ||
        fir.fg_iou_ppm != 500000u || sn_fg_iou__fg_iou_passed(&fir, 500000u) == 0u ||
        sn_fg_iou__fg_iou_passed(&fir, 500001u) != 0u) {
        fprintf(stderr, "direct fg_iou mismatch: ppm=%u\n", fir.fg_iou_ppm);
        return 1;
    }
    /* Forged huge U64 counters must not overflow fg_iou_finish. */
    srx_fg_iou__FgIouAcc_t huge = { 1000000000000000ULL, 2000000000000000ULL, 1000000000000000ULL, 2000000000000000ULL, 0u, 0u, 0u, 255u, 0u };
    srx_fg_iou__FgIouReportPod_t huge_rep = sn_fg_iou__fg_iou_finish(&huge);
    if (huge_rep.fg_iou_ppm != 500000u) {
        fprintf(stderr, "huge fg_iou overflow guard mismatch: ppm=%u\n", huge_rep.fg_iou_ppm);
        return 1;
    }

    printf("OK wave3/pn_diff C23 UBSan parity passed\n");
    return 0;
}
