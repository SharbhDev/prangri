#include <cstdint>
#include <cstdio>

#include "pn_widgets.h"

static_assert(sizeof(srx_action_list__ActionList32_t) == 1128u, "ActionList32 ABI size");
static_assert(sizeof(srx_action_list__ActionFilterOut32_t) == 132u, "ActionFilterOut32 ABI size");
static_assert(sizeof(srx_action_list__FoldedBuf64_t) == 260u, "FoldedBuf64 ABI size");

int main() {
    if (sn_widgets_action_list_verify() != 1u) {
        std::fprintf(stderr, "C++23 widgets_action_list_verify failed\n");
        return 1;
    }
    if (sn_widgets_palette_verify() != 1u) {
        std::fprintf(stderr, "C++23 widgets_palette_verify failed\n");
        return 1;
    }
    srx_palette__Palette32_t upal = sn_palette__palette_new(5u);
    const uint32_t u0 = sn_palette__palette_push_empty_item(&upal);
    const char *ul0 = "Caf\xC3\xA9";
    for (uint32_t i = 0u; ul0[i] != '\0'; i++) {
        (void)sn_palette__palette_append_label_byte(&upal, u0, static_cast<uint8_t>(ul0[i]));
    }
    const uint32_t u1 = sn_palette__palette_push_empty_item(&upal);
    const char *ul1 = "Stra\xC3\x9F" "e";
    for (uint32_t i = 0u; ul1[i] != '\0'; i++) {
        (void)sn_palette__palette_append_label_byte(&upal, u1, static_cast<uint8_t>(ul1[i]));
    }
    const uint32_t u2 = sn_palette__palette_push_empty_item(&upal);
    const char *ul2 = "o\xEF\xAC\x83" "ce";
    for (uint32_t i = 0u; ul2[i] != '\0'; i++) {
        (void)sn_palette__palette_append_label_byte(&upal, u2, static_cast<uint8_t>(ul2[i]));
    }
    const srx_arr_u8_16_t uq_cafe = {{'c', 'a', 'f', 'e', 0u}};
    const srx_arr_u8_16_t uq_ss = {{'s', 's', 0u}};
    const srx_arr_u8_16_t uq_ffi = {{'f', 'f', 'i', 0u}};
    const srx_palette__PaletteMatch_t um0 = sn_palette__palette_score_item(&upal, u0, uq_cafe, 4u);
    const srx_palette__PaletteMatch_t um1 = sn_palette__palette_score_item(&upal, u1, uq_ss, 2u);
    const srx_palette__PaletteMatch_t um2 = sn_palette__palette_score_item(&upal, u2, uq_ffi, 3u);
    if (um0.matched == 0u || um0.score != 79 ||
        um1.matched == 0u || um1.score != 35 ||
        um2.matched == 0u || um2.score != 45 ||
        sn_palette__palette_filter(&upal, uq_cafe, 4u) != 1u) {
        std::fprintf(stderr, "C++23 palette unicode folded scoring mismatch\n");
        return 1;
    }
    srx_action_list__ActionList32_t al = sn_action_list__action_list_new();
    const uint32_t idx = sn_action_list__action_list_push_item(&al, 0u);
    const char *label = "Caf\xC3\xA9";
    for (uint32_t i = 0u; label[i] != '\0'; i++) {
        (void)sn_action_list__action_list_append_label_byte(&al, idx, static_cast<uint8_t>(label[i]));
    }
    srx_arr_u8_16_t query = {{'c', 'a', 'f', 'e', 0u}};
    const srx_action_list__ActionFilterOut32_t out = sn_action_list__action_list_filter(&al, query, 4u);
    if (out.count != 1u || out.indices.data[0] != idx) {
        std::fprintf(stderr, "C++23 action_list_filter mismatch\n");
        return 1;
    }
    if (sn_widgets_focus_verify() != 1u) {
        std::fprintf(stderr, "C++23 widgets_focus_verify failed\n");
        return 1;
    }
    if (sn_focus__focus_ring_visible(0u, 0u, 1u, 1u, 255u) == 0u ||
        sn_focus__focus_ring_visible(0u, 0u, 2u, 0u, 0u) != 0u) {
        std::fprintf(stderr, "C++23 focus_ring_visible mismatch\n");
        return 1;
    }
    if (sn_widgets_input_verify() != 1u || sn_widgets_split_ratio_verify() != 1u) {
        std::fprintf(stderr, "C++23 input/split_ratio verify failed\n");
        return 1;
    }
    if (sn_input__esc_precedence_resolve(1u, 0u, 1u, 0u, 0u, 0u) != 0u ||
        sn_split_ratio__split_clamp_ratio_bp(99999u) != 9500u) {
        std::fprintf(stderr, "C++23 direct input/split_ratio mismatch\n");
        return 1;
    }
    srx_viewport__VirtualViewport128_t vp = sn_viewport__viewport_new(UINT32_MAX);
    (void)sn_viewport__viewport_push_line(&vp, 2147483647u);
    (void)sn_viewport__viewport_push_line(&vp, 2147483647u);
    (void)sn_viewport__viewport_push_line(&vp, 1u);
    (void)sn_viewport__viewport_push_line(&vp, 100u);
    const srx_viewport__VisibleRange_t vr = sn_viewport__viewport_visible_range(&vp);
    if (vr.start_line != 0u || vr.end_line != 4u) {
        std::fprintf(stderr, "C++23 saturated viewport_visible_range mismatch\n");
        return 1;
    }
    srx_editor__CodeEditor128_t ed = sn_editor__editor_new(32u, 16u);
    ed.buffer_rev = UINT64_MAX;
    ed.line_count = 999u;
    if (sn_editor__editor_record_edit(&ed) != UINT64_MAX ||
        sn_editor__editor_set_selection(&ed, 1u, 128u, 0u) != 0u) {
        std::fprintf(stderr, "C++23 editor saturation/clamp failed\n");
        return 1;
    }
    srx_diff__UnifiedDiff64_t df = sn_diff__diff_new();
    df.summary.additions = UINT32_MAX;
    (void)sn_diff__diff_push_line(&df, 1u);
    if (sn_diff__diff_summary(&df).additions != UINT32_MAX) {
        std::fprintf(stderr, "C++23 diff summary saturation failed\n");
        return 1;
    }
    std::printf("OK wave3/pn_widgets C++23 UBSan interop passed\n");
    return 0;
}
