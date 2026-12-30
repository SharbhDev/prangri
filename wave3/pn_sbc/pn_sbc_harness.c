#include <stdio.h>
#include "pn_sbc.h"

int main(void) {
    if (sn_sbc_color_verify() != 1u) {
        fprintf(stderr, "sbc_color_verify failed\n");
        return 1;
    }
    if (sn_sbc_grid_verify() != 1u) {
        fprintf(stderr, "sbc_grid_verify failed\n");
        return 1;
    }
    if (sn_sbc_input_verify() != 1u) {
        fprintf(stderr, "sbc_input_verify failed\n");
        return 1;
    }
    if (sn_sbc_display_verify() != 1u) {
        fprintf(stderr, "sbc_display_verify failed\n");
        return 1;
    }

    srx_color__C8Palette256_t pal = sn_color__c8_palette_new(0xFF000000u);
    for (uint32_t i = 1u; i < 256u; ++i) {
        srx_color__PaletteSlotOut_t slot = sn_color__c8_palette_push(&pal, 0xFF000000u | i);
        if (slot.status != 0u || slot.slot != (uint8_t)i) {
            fprintf(stderr, "palette push mismatch at %u\n", i);
            return 1;
        }
    }
    if (sn_color__c8_palette_push(&pal, 0xFFFFFFFFu).status != 1u) {
        fprintf(stderr, "palette full error missing\n");
        return 1;
    }

    srx_grid__DirtyGrid64_t g = sn_grid__dirty_grid_new(0u, 0u, 10u, 4u);
    (void)sn_grid__dirty_grid_commit_flush(&g);
    (void)sn_grid__dirty_grid_commit_flush(&g);
    if (sn_grid__dirty_grid_has_pending_damage(&g) != 0u) {
        fprintf(stderr, "dirty grid still dirty after 2 flushes\n");
        return 1;
    }
    (void)sn_grid__dirty_grid_mark_span(&g, 2u, 1u, 2u);
    (void)sn_grid__dirty_grid_mark_span(&g, 2u, 5u, 1u);
    srx_grid__GridDamageRect_t d = sn_grid__dirty_grid_row_damage(&g, 2u);
    if (d.valid != 1u || d.x != 8u || d.width != 40u || d.y != 32u) {
        fprintf(stderr, "dirty grid coalesce mismatch\n");
        return 1;
    }

    srx_input__FocusRing8_t ring = sn_input__focus_ring_new();
    (void)sn_input__focus_ring_push(&ring, 1u);
    (void)sn_input__focus_ring_push(&ring, 1u);
    if (sn_input__focus_ring_verify_scc(&ring) != 0u) {
        fprintf(stderr, "duplicate focus ring should fail SCC\n");
        return 1;
    }

    srx_display__G14SamplePod_t bad = {40000000u, 1920u, 1080u, 6000u, 0u, 0u};
    srx_display__G14VerdictPod_t v = sn_display__g14_evaluate_budget(bad);
    if (v.passed != 0u || v.stop_loss_triggered != 1u) {
        fprintf(stderr, "g14 stop-loss mismatch\n");
        return 1;
    }

    /* Regression: large cols must saturate width_px instead of wrapping to 0 */
    srx_grid__DirtyGrid64_t g_big = sn_grid__dirty_grid_new(4294967290u, 4294967290u, 536870912u, 2u);
    if (sn_grid__dirty_grid_dirty_row_count(&g_big) != 2u) {
        fprintf(stderr, "dirty_grid_new wrapped width_px on large cols\n");
        return 1;
    }
    srx_grid__GridDamageRect_t d_big = sn_grid__dirty_grid_row_damage(&g_big, 1u);
    if (d_big.valid != 1u || d_big.width != 4294967295u || d_big.y != 4294967295u) {
        fprintf(stderr, "dirty_grid_row_damage saturation regression\n");
        return 1;
    }

    /* Regression: focus_ring_next/prev clamp forged len > MAX_FOCUS_PANES */
    srx_input__FocusRing8_t ring_forged = sn_input__focus_ring_new();
    for (uint32_t i = 0u; i < 8u; ++i) {
        (void)sn_input__focus_ring_push(&ring_forged, 10u + i);
    }
    ring_forged.len = 20u;
    ring_forged.index = 7u;
    if (sn_input__focus_ring_next(&ring_forged) != 10u || sn_input__focus_ring_prev(&ring_forged) != 17u) {
        fprintf(stderr, "focus_ring clamped wrap regression\n");
        return 1;
    }

    /* Regression: OSC/DCS/C1 CSI/F6/Bidi/Unicode tag hardening in ansi_decode_keys */
    const uint8_t seq[] =
        "\x1b]0;hi\x07"
        "\xC2\x9B" "A"
        "\x1b[17~"
        "\xC2\x9D" "0;x" "\xC2\x9C"
        "\xE2\x80\xAE"
        "\xF3\xA0\x80\x81"
        "z";
    srx_input__AnsiBuf64_t ab = sn_input__ansi_buf_new();
    for (uint32_t i = 0u; i + 1u < (uint32_t)sizeof(seq); ++i) {
        (void)sn_input__ansi_buf_push(&ab, seq[i]);
    }
    srx_input__AnsiKeyList32_t ak = sn_input__ansi_decode_keys(&ab);
    if (ak.len != 3u ||
        ak.kinds.data[0] != 7u ||
        ak.kinds.data[1] != 16u ||
        ak.kinds.data[2] != 1u || ak.codes.data[2] != (uint32_t)'z') {
        fprintf(stderr, "ansi_decode_keys C1/OSC/F6/Bidi hardening failed (len=%u)\n", ak.len);
        return 1;
    }

    /* Regression: PN-ASSURE-03 non-VS16 Variation Selectors, U+206A, U+FFF9 stripped; VS16 kept */
    const uint8_t vs_seq[] =
        "a"
        "\xEF\xB8\x80"
        "\xEF\xB8\x8F"
        "\xF3\xA0\x84\x80"
        "\xE2\x81\xAA"
        "\xEF\xBF\xB9"
        "b";
    srx_input__AnsiBuf64_t vb = sn_input__ansi_buf_new();
    for (uint32_t i = 0u; i + 1u < (uint32_t)sizeof(vs_seq); ++i) {
        (void)sn_input__ansi_buf_push(&vb, vs_seq[i]);
    }
    srx_input__AnsiKeyList32_t vk = sn_input__ansi_decode_keys(&vb);
    if (vk.len != 3u ||
        vk.kinds.data[0] != 1u || vk.codes.data[0] != (uint32_t)'a' ||
        vk.kinds.data[1] != 1u || vk.codes.data[1] != 0xFE0Fu ||
        vk.kinds.data[2] != 1u || vk.codes.data[2] != (uint32_t)'b') {
        fprintf(stderr, "ansi_decode_keys PN-ASSURE-03 VS16 regression failed (len=%u)\n", vk.len);
        return 1;
    }

    /* Regression: PN-ASSURE-03 all eight Cf invisible-format ranges stripped; VS16 kept */
    const uint8_t cf_seq[] =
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
    for (uint32_t i = 0u; i + 1u < (uint32_t)sizeof(cf_seq); ++i) {
        (void)sn_input__ansi_buf_push(&cb, cf_seq[i]);
    }
    srx_input__AnsiKeyList32_t ck = sn_input__ansi_decode_keys(&cb);
    if (ck.len != 3u ||
        ck.kinds.data[0] != 1u || ck.codes.data[0] != (uint32_t)'a' ||
        ck.kinds.data[1] != 1u || ck.codes.data[1] != 0xFE0Fu ||
        ck.kinds.data[2] != 1u || ck.codes.data[2] != (uint32_t)'b') {
        fprintf(stderr, "ansi_decode_keys PN-ASSURE-03 Cf regression failed (len=%u)\n", ck.len);
        return 1;
    }

    /* Regression: ECMA-48 malformed CSI stops before LF; nF & SS3 do not swallow following keys */
    const uint8_t bad_csi[] = "\x1b[31\nhi";
    srx_input__AnsiBuf64_t mb = sn_input__ansi_buf_new();
    for (uint32_t i = 0u; i + 1u < (uint32_t)sizeof(bad_csi); ++i) {
        (void)sn_input__ansi_buf_push(&mb, bad_csi[i]);
    }
    srx_input__AnsiKeyList32_t mk = sn_input__ansi_decode_keys(&mb);
    if (mk.len != 3u ||
        mk.kinds.data[0] != 2u ||
        mk.kinds.data[1] != 1u || mk.codes.data[1] != (uint32_t)'h' ||
        mk.kinds.data[2] != 1u || mk.codes.data[2] != (uint32_t)'i') {
        fprintf(stderr, "ansi_decode_keys malformed CSI regression failed (len=%u)\n", mk.len);
        return 1;
    }
    const uint8_t nf_ss3[] = "\x1b(B\x1b#8\x1b%G\x1b[2 q\x1bO\x1b[A\xC2\x8F\x1b[B";
    srx_input__AnsiBuf64_t nb = sn_input__ansi_buf_new();
    for (uint32_t i = 0u; i + 1u < (uint32_t)sizeof(nf_ss3); ++i) {
        (void)sn_input__ansi_buf_push(&nb, nf_ss3[i]);
    }
    srx_input__AnsiKeyList32_t nk = sn_input__ansi_decode_keys(&nb);
    if (nk.len != 2u || nk.kinds.data[0] != 7u || nk.kinds.data[1] != 8u) {
        fprintf(stderr, "ansi_decode_keys nF/SS3 regression failed (len=%u)\n", nk.len);
        return 1;
    }

    printf("OK wave3/pn_sbc C23 UBSan parity passed\n");
    return 0;
}
