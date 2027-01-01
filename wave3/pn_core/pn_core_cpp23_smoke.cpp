#include <cstdint>
#include <cstdio>

#include "pn_core.h"

static_assert(sizeof(srx_text_fold__TextFoldOut_t) == 16u, "TextFoldOut ABI size");
static_assert(sizeof(srx_a11y_guard__LocalEditGuardPod_t) == 48u, "LocalEditGuardPod ABI size");
static_assert(sizeof(srx_theme__OklabQ16Pod_t) == 16u, "OklabQ16Pod ABI size");
static_assert(sizeof(srx_theme_pack__ThemePackHeaderOut_t) == 24u, "ThemePackHeaderOut ABI size");

int main() {
    if (sn_core_text_fold_verify() != 1u) {
        std::fprintf(stderr, "C++23 core_text_fold_verify failed\n");
        return 1;
    }
    const srx_text_fold__TextFoldOut_t out = sn_text_fold__text_fold_scalar(0xFB03u);
    if (out.len != 3u || out.c0 != 'f' || out.c1 != 'f' || out.c2 != 'i') {
        std::fprintf(stderr, "C++23 text_fold_scalar(0xFB03) mismatch\n");
        return 1;
    }
    if (sn_core_a11y_guard_verify() != 1u) {
        std::fprintf(stderr, "C++23 core_a11y_guard_verify failed\n");
        return 1;
    }
    const srx_a11y_guard__LocalEditGuardPod_t guard = {
        7ULL, 7ULL, 2ULL, 2ULL, 1023u, 1u, 1u, 0u, 0u, 0u
    };
    if (sn_a11y_guard__validate_local_edit(&guard) == 0u) {
        std::fprintf(stderr, "C++23 validate_local_edit mismatch\n");
        return 1;
    }
    if (sn_core_inv_gui_08_overlay_verify() != 1u) {
        std::fprintf(stderr, "C++23 core_inv_gui_08_overlay_verify failed\n");
        return 1;
    }
    if (sn_core_theme_lut_verify() != 1u) {
        std::fprintf(stderr, "C++23 core_theme_lut_verify failed\n");
        return 1;
    }
    if (sn_core_theme_pack_verify() != 1u ||
        sn_theme_pack__theme_pack_composite_srgb_bps(0xFFFFFFFFu, 0xFF000000u, 5000u) != 0xFF808080u) {
        std::fprintf(stderr, "C++23 core_theme_pack_verify failed\n");
        return 1;
    }
    srx_overlay__OverlayStack32_t os = sn_overlay__overlay_stack_new();
    if (sn_overlay__overlay_push(&os, 42u, 1u, 0u).is_ok == 0u ||
        sn_overlay__overlay_mount_generation(&os, 42u) != 1u) {
        std::fprintf(stderr, "C++23 overlay_mount_generation mismatch\n");
        return 1;
    }
    os.next_order = UINT64_MAX;
    const srx_res_u32_overlay__OverlayErr_t ov_err = sn_overlay__overlay_push(&os, 43u, 1u, 0u);
    if (ov_err.is_ok != 0u ||
        ov_err.data.err != SRX_OVERLAY__OVERLAYERR_OVERLAY__GENERATIONOVERFLOW) {
        std::fprintf(stderr, "C++23 overlay GenerationOverflow mismatch\n");
        return 1;
    }
    std::printf("OK wave3/pn_core C++23 UBSan interop passed\n");
    return 0;
}
