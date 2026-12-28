#include <cstdint>
#include <cstdio>

#ifndef _Static_assert
#define _Static_assert static_assert
#endif
extern "C" {
#include "pn_sbc.h"
}
#undef _Static_assert

static_assert(sizeof(srx_input__FocusRing8_t) == 40u, "FocusRing8 ABI size");
static_assert(sizeof(srx_input__AnsiBuf64_t) == 68u, "AnsiBuf64 ABI size");
static_assert(sizeof(srx_input__AnsiKeyList32_t) == 164u, "AnsiKeyList32 ABI size");

int main() {
    if (sn_sbc_color_verify() != 1u ||
        sn_sbc_grid_verify() != 1u ||
        sn_sbc_input_verify() != 1u ||
        sn_sbc_display_verify() != 1u) {
        std::fprintf(stderr, "C++23 pn_sbc verify entry failed\n");
        return 1;
    }
    const char *seq =
        "\x1b]0;hi\x07"
        "\xC2\x9B" "A"
        "\x1b[17~"
        "\xC2\x9D" "0;x" "\xC2\x9C"
        "\xE2\x80\xAE"
        "\xF3\xA0\x80\x81"
        "z";
    srx_input__AnsiBuf64_t ab = sn_input__ansi_buf_new();
    for (uint32_t i = 0u; seq[i] != '\0'; ++i) {
        (void)sn_input__ansi_buf_push(&ab, static_cast<uint8_t>(seq[i]));
    }
    const srx_input__AnsiKeyList32_t ak = sn_input__ansi_decode_keys(&ab);
    if (ak.len != 3u ||
        ak.kinds.data[0] != 7u ||
        ak.kinds.data[1] != 16u ||
        ak.kinds.data[2] != 1u || ak.codes.data[2] != static_cast<uint32_t>('z')) {
        std::fprintf(stderr, "C++23 ansi_decode_keys C1/OSC/F6/Bidi mismatch\n");
        return 1;
    }
    std::printf("OK wave3/pn_sbc C++23 UBSan interop passed\n");
    return 0;
}
