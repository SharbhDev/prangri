#include <cstdint>
#include <cstdio>

#ifndef _Static_assert
#define _Static_assert static_assert
#endif
extern "C" {
#include "pn_diff.h"
}
#undef _Static_assert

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
    std::printf("OK wave3/pn_diff C++23 UBSan interop passed\n");
    return 0;
}
