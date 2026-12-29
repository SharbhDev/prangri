#include <cstdint>
#include <cstdio>

#include "pn_diff.h"

static_assert(sizeof(srx_fg_iou__FgIouAcc_t) == 40u, "FgIouAcc ABI size");
static_assert(sizeof(srx_fg_iou__FgIouReportPod_t) == 40u, "FgIouReportPod ABI size");

int main() {
    if (sn_diff_fg_iou_verify() != 1u) {
        std::fprintf(stderr, "C++23 diff_fg_iou_verify failed\n");
        return 1;
    }
    srx_fg_iou__FgIouAcc_t acc = sn_fg_iou__fg_iou_init(0xFF000000u, 0u);
    sn_fg_iou__fg_iou_step(&acc, 255u, 0u, 0u, 255u, 255u, 0u, 0u, 255u);
    sn_fg_iou__fg_iou_step(&acc, 255u, 0u, 0u, 255u, 0u, 0u, 0u, 255u);
    const srx_fg_iou__FgIouReportPod_t rep = sn_fg_iou__fg_iou_finish(&acc);
    if (rep.fg_iou_ppm != 500000u || sn_fg_iou__fg_iou_passed(&rep, 500000u) == 0u) {
        std::fprintf(stderr, "C++23 fg_iou mismatch\n");
        return 1;
    }
    srx_ppm__PpmBuf256_t pm = sn_ppm__ppm_buf_new();
    const uint8_t p61[] = {'P', '6', '1', ' ', '1', ' ', '2', '5', '5', '\n', 0u, 0u, 0u};
    for (uint8_t b : p61) { (void)sn_ppm__ppm_buf_push(&pm, b); }
    if (sn_ppm__ppm_parse_header_and_hash(&pm, 13u).status != 1u) {
        std::fprintf(stderr, "C++23 ppm missing magic delimiter check failed\n");
        return 1;
    }
    const srx_pixeldiff__PixelDiffAcc_t ph = {
        8000000000000000001ULL, 16000000000000000000ULL, 0ULL, 0ULL,
        4000000000u, 4000000000u, 500000u, 0u,
        2147483648u, 0u, UINT32_MAX, UINT32_MAX, 0u, 0u
    };
    const srx_pixeldiff__PixelDiffReportPod_t pr = sn_pixeldiff__pixeldiff_finish(&ph);
    if (pr.diff_ratio_ppm != 500001u || pr.mean_abs_delta_x100 != 100u ||
        pr.bbox_x != 2147483647 || pr.bbox_h != UINT32_MAX || pr.passed != 0u) {
        std::fprintf(stderr, "C++23 huge pixeldiff overflow/bbox guard mismatch\n");
        return 1;
    }
    std::printf("OK wave3/pn_diff C++23 UBSan interop passed\n");
    return 0;
}
