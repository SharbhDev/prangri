#include <cstdint>
#include <cstdio>

#ifndef _Static_assert
#define _Static_assert static_assert
#endif
extern "C" {
#include "pn_widgets.h"
}
#undef _Static_assert

static_assert(sizeof(srx_action_list__ActionList32_t) == 1128u, "ActionList32 ABI size");
static_assert(sizeof(srx_action_list__ActionFilterOut32_t) == 132u, "ActionFilterOut32 ABI size");
static_assert(sizeof(srx_action_list__FoldedBuf64_t) == 260u, "FoldedBuf64 ABI size");

int main() {
    if (sn_widgets_action_list_verify() != 1u) {
        std::fprintf(stderr, "C++23 widgets_action_list_verify failed\n");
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
    std::printf("OK wave3/pn_widgets C++23 UBSan interop passed\n");
    return 0;
}
