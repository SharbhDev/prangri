#include <cstdint>
#include <cstdio>

#include "pn_sbc.h"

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
    const char *vs_seq =
        "a"
        "\xEF\xB8\x80"
        "\xEF\xB8\x8F"
        "\xF3\xA0\x84\x80"
        "\xE2\x81\xAA"
        "\xEF\xBF\xB9"
        "b";
    srx_input__AnsiBuf64_t vb = sn_input__ansi_buf_new();
    for (uint32_t i = 0u; vs_seq[i] != '\0'; ++i) {
        (void)sn_input__ansi_buf_push(&vb, static_cast<uint8_t>(vs_seq[i]));
    }
    const srx_input__AnsiKeyList32_t vk = sn_input__ansi_decode_keys(&vb);
    if (vk.len != 3u ||
        vk.kinds.data[0] != 1u || vk.codes.data[0] != static_cast<uint32_t>('a') ||
        vk.kinds.data[1] != 1u || vk.codes.data[1] != 0xFE0Fu ||
        vk.kinds.data[2] != 1u || vk.codes.data[2] != static_cast<uint32_t>('b')) {
        std::fprintf(stderr, "C++23 ansi_decode_keys PN-ASSURE-03 VS16 mismatch\n");
        return 1;
    }
    const char *cf_seq =
        "a"
        "\xD8\x80"
        "\xDB\x9D"
        "\xDC\x8F"
        "\xE0\xA2\x90"
        "\xE0\xA3\xA2"
        "\xE1\xA0\x8B"
        "\xEF\xB8\x8F"
        "\xF0\x9B\xB2\xA0"
        "\xF0\x9D\x85\xB3"
        "b";
    srx_input__AnsiBuf64_t cb = sn_input__ansi_buf_new();
    for (uint32_t i = 0u; cf_seq[i] != '\0'; ++i) {
        (void)sn_input__ansi_buf_push(&cb, static_cast<uint8_t>(cf_seq[i]));
    }
    const srx_input__AnsiKeyList32_t ck = sn_input__ansi_decode_keys(&cb);
    if (ck.len != 3u ||
        ck.kinds.data[0] != 1u || ck.codes.data[0] != static_cast<uint32_t>('a') ||
        ck.kinds.data[1] != 1u || ck.codes.data[1] != 0xFE0Fu ||
        ck.kinds.data[2] != 1u || ck.codes.data[2] != static_cast<uint32_t>('b')) {
        std::fprintf(stderr, "C++23 ansi_decode_keys PN-ASSURE-03 Cf mismatch\n");
        return 1;
    }
    const char *bad_csi = "\x1b[31\nhi";
    srx_input__AnsiBuf64_t mb = sn_input__ansi_buf_new();
    for (uint32_t i = 0u; bad_csi[i] != '\0'; ++i) {
        (void)sn_input__ansi_buf_push(&mb, static_cast<uint8_t>(bad_csi[i]));
    }
    const srx_input__AnsiKeyList32_t mk = sn_input__ansi_decode_keys(&mb);
    if (mk.len != 3u ||
        mk.kinds.data[0] != 2u ||
        mk.kinds.data[1] != 1u || mk.codes.data[1] != static_cast<uint32_t>('h') ||
        mk.kinds.data[2] != 1u || mk.codes.data[2] != static_cast<uint32_t>('i')) {
        std::fprintf(stderr, "C++23 ansi_decode_keys malformed CSI mismatch\n");
        return 1;
    }
    const char *nf_ss3 = "\x1b(B\x1b#8\x1b%G\x1b[2 q\x1bO\x1b[A\xC2\x8F\x1b[B";
    srx_input__AnsiBuf64_t nb = sn_input__ansi_buf_new();
    for (uint32_t i = 0u; nf_ss3[i] != '\0'; ++i) {
        (void)sn_input__ansi_buf_push(&nb, static_cast<uint8_t>(nf_ss3[i]));
    }
    const srx_input__AnsiKeyList32_t nk = sn_input__ansi_decode_keys(&nb);
    if (nk.len != 2u || nk.kinds.data[0] != 7u || nk.kinds.data[1] != 8u) {
        std::fprintf(stderr, "C++23 ansi_decode_keys nF/SS3 mismatch\n");
        return 1;
    }
    std::printf("OK wave3/pn_sbc C++23 UBSan interop passed\n");
    return 0;
}
