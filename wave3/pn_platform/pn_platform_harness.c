#include <stdint.h>
#include <stdio.h>
#include "pn_platform.h"

static_assert(sizeof(srx_shm__ShmFrameHeader_t) == 32u, "ShmFrameHeader ABI size");
static_assert(sizeof(srx_shm__ShmReaderState_t) == 40u, "ShmReaderState ABI size");
static_assert(sizeof(srx_clipboard__ClipTextResult_t) == 264u, "ClipTextResult ABI size");

int main(void) {
    if (sn_platform_recovery_verify() != 1u) {
        fprintf(stderr, "platform_recovery_verify failed\n");
        return 1;
    }
    if (sn_platform_shm_verify() != 1u) {
        fprintf(stderr, "platform_shm_verify failed\n");
        return 1;
    }
    if (sn_platform_clipboard_verify() != 1u) {
        fprintf(stderr, "platform_clipboard_verify failed\n");
        return 1;
    }
    if (sn_platform_keymap_verify() != 1u) {
        fprintf(stderr, "platform_keymap_verify failed\n");
        return 1;
    }

    srx_recovery__GpuRecovery16_t r = sn_recovery__recovery_new(1u);
    srx_recovery__HostCapsPod_t caps = {0u, 1u, 0u, 0u};
    (void)sn_recovery__recovery_on_device_lost(&r, 1000u, caps);
    (void)sn_recovery__recovery_on_device_lost(&r, 2000u, caps);
    srx_recovery__RecoveryStepOut_t out = sn_recovery__recovery_on_device_lost(&r, 3000u, caps);
    if (out.outcome != 2u || out.wal_flushes != 3u) {
        fprintf(stderr, "recovery LaunchTui mismatch\n");
        return 1;
    }

    /* Regression: backward clock jump prunes future-skewed timestamps */
    srx_recovery__GpuRecovery16_t r_skew = sn_recovery__recovery_new(1u);
    srx_recovery__RecoveryStepOut_t k0 = sn_recovery__recovery_on_device_lost(&r_skew, 500000u, caps);
    srx_recovery__RecoveryStepOut_t k1 = sn_recovery__recovery_on_device_lost(&r_skew, 10000u, caps);
    srx_recovery__RecoveryStepOut_t k2 = sn_recovery__recovery_on_device_lost(&r_skew, 20000u, caps);
    srx_recovery__RecoveryStepOut_t k3 = sn_recovery__recovery_on_device_lost(&r_skew, 30000u, caps);
    if (k0.recent_resets != 1u || k0.outcome != 0u ||
        k1.recent_resets != 1u || k1.outcome != 0u ||
        k2.recent_resets != 2u || k2.outcome != 0u ||
        k3.recent_resets != 3u || k3.outcome != 2u || k3.wal_flushes != 4u) {
        fprintf(stderr, "recovery clock-regression prune mismatch\n");
        return 1;
    }

    /* Regression: exact 60,000 ms sliding-window boundary */
    srx_recovery__GpuRecovery16_t r_bnd = sn_recovery__recovery_new(1u);
    (void)sn_recovery__recovery_on_device_lost(&r_bnd, 10000u, caps);
    srx_recovery__RecoveryStepOut_t b1 = sn_recovery__recovery_on_device_lost(&r_bnd, 70000u, caps);
    srx_recovery__RecoveryStepOut_t b2 = sn_recovery__recovery_on_device_lost(&r_bnd, 70001u, caps);
    if (b1.recent_resets != 2u || b2.recent_resets != 2u) {
        fprintf(stderr, "recovery 60000ms boundary mismatch\n");
        return 1;
    }

    /* Regression: wal_flushes saturates at UINT64_MAX instead of wrapping */
    srx_recovery__GpuRecovery16_t r_sat = sn_recovery__recovery_new(1u);
    r_sat.wal_flushes = UINT64_MAX - 1u;
    srx_recovery__RecoveryStepOut_t s_max = sn_recovery__recovery_on_device_lost(&r_sat, 1000u, caps);
    srx_recovery__RecoveryStepOut_t s_sat = sn_recovery__recovery_on_device_lost(&r_sat, 2000u, caps);
    if (s_max.wal_flushes != UINT64_MAX || s_sat.wal_flushes != UINT64_MAX) {
        fprintf(stderr, "recovery wal_flushes saturation mismatch\n");
        return 1;
    }

    srx_arr_u8_16_t jpg = {{0xFFu, 0xD8u, 0xFFu, 0xE0u, 0u}};
    if (sn_clipboard__clip_quarantine_image_magic(2u, jpg, 32u) != 0u) {
        fprintf(stderr, "clipboard JPEG magic mismatch\n");
        return 1;
    }
    if (sn_clipboard__clip_quarantine_image_magic(1u, jpg, 32u) != 6u) {
        fprintf(stderr, "clipboard PNG/JPEG mismatch not rejected\n");
        return 1;
    }

    srx_keymap__KeymapTable32_t km = sn_keymap__keymap_with_defaults();
    srx_keymap__KeyChordPod_t esc = {3u, 0u, 0u, 0u, 0u};
    if (sn_keymap__keymap_resolve(&km, 3u, esc) != 6u) {
        fprintf(stderr, "keymap SafetyModal Escape mismatch\n");
        return 1;
    }
    srx_keymap__KeyChordPod_t alt_a = {256u + 97u, 0u, 1u, 0u, 0u};
    if (sn_keymap__keymap_resolve(&km, 3u, alt_a) != 8u ||
        sn_keymap__keymap_resolve(&km, 1u, alt_a) != 8u ||
        sn_keymap__keymap_resolve(&km, 0u, alt_a) != 8u) {
        fprintf(stderr, "keymap SafetyModal Alt+A mismatch\n");
        return 1;
    }

    /* Regression: shm_reader_step must reject payload_len > MAX_SHM_INLINE_BYTES (64) */
    srx_shm__ShmPayload64_t over_p = sn_shm__shm_payload_new();
    over_p.len = 100u;
    uint64_t over_hash = sn_shm__shm_viewport_fnv1a64(80u, 24u, &over_p);
    srx_shm__ShmFrameHeader_t over_hdr = {1397905494u, 1u, 2u, 80u, 24u, 100u, over_hash};
    srx_shm__ShmReaderState_t shm_st = sn_shm__shm_reader_new();
    if (sn_shm__shm_reader_step(&shm_st, 4096u, 2u, 2u, over_hdr, &over_p) != 3u) {
        fprintf(stderr, "shm_reader_step accepted payload exceeding inline buffer\n");
        return 1;
    }

    /* Regression: torn reads with corrupt header fields must retry (4), not hard-fail */
    srx_shm__ShmFrameHeader_t torn_hdr = {0u, 99u, 3u, 0u, 0u, 128u, 0u};
    (void)sn_shm__shm_reader_begin(&shm_st);
    if (sn_shm__shm_reader_step(&shm_st, 64u, 3u, 3u, torn_hdr, &over_p) != 4u ||
        sn_shm__shm_reader_step(&shm_st, 64u, 2u, 4u, torn_hdr, &over_p) != 4u ||
        sn_shm__shm_reader_step(&shm_st, 64u, 0u, 0u, torn_hdr, &over_p) != 4u) {
        fprintf(stderr, "shm_reader_step did not retry torn corrupt header\n");
        return 1;
    }
    (void)sn_shm__shm_reader_begin(&shm_st);
    if (sn_shm__shm_reader_step(&shm_st, 64u, 4u, 4u, torn_hdr, &over_p) != 4u) {
        fprintf(stderr, "shm_reader_step did not retry gen_after != hdr.generation with corrupt magic\n");
        return 1;
    }

    /* Regression: stale rollback retries after committing a newer generation */
    srx_shm__ShmPayload64_t ok_p = sn_shm__shm_payload_new();
    (void)sn_shm__shm_payload_push(&ok_p, (uint8_t)'o');
    (void)sn_shm__shm_payload_push(&ok_p, (uint8_t)'k');
    uint64_t ok_hash = sn_shm__shm_viewport_fnv1a64(80u, 24u, &ok_p);
    srx_shm__ShmFrameHeader_t g4 = {1397905494u, 1u, 4u, 80u, 24u, 2u, ok_hash};
    srx_shm__ShmFrameHeader_t g2 = {1397905494u, 1u, 2u, 80u, 24u, 2u, ok_hash};
    (void)sn_shm__shm_reader_begin(&shm_st);
    if (sn_shm__shm_reader_step(&shm_st, 64u, 4u, 4u, g4, &ok_p) != 0u ||
        sn_shm__shm_reader_step(&shm_st, 64u, 2u, 2u, g2, &ok_p) != 4u) {
        fprintf(stderr, "shm_reader_step stale rollback check failed\n");
        return 1;
    }

    /* Regression: C1 CSI bracketed paste and extended format/annotation/tag rejection */
    srx_clipboard__ClipBuf256_t cb = sn_clipboard__clip_buf_new();
    const uint8_t c1_bp[] = {0xC2u, 0x9Bu, '2', '0', '0', '~'};
    for (uint32_t i = 0u; i < 6u; ++i) {
        (void)sn_clipboard__clip_buf_push(&cb, c1_bp[i]);
    }
    if (sn_clipboard__clip_quarantine_text(&cb).status != 3u) {
        fprintf(stderr, "clipboard C1 CSI bracketed paste not blocked\n");
        return 1;
    }
    const uint8_t bad_seqs[][4] = {
        {0xE2u, 0x81u, 0xAAu, 0u}, /* U+206A */
        {0xEFu, 0xBFu, 0xB9u, 0u}, /* U+FFF9 */
        {0xF3u, 0xA0u, 0x80u, 0x81u}, /* U+E0001 */
        {0xEFu, 0xB8u, 0x80u, 0u}, /* U+FE00 */
        {0xEFu, 0xB8u, 0x8Eu, 0u}, /* U+FE0E */
        {0xF3u, 0xA0u, 0x84u, 0x80u}, /* U+E0100 */
        {0xF3u, 0xA0u, 0x87u, 0xAFu} /* U+E01EF */
    };
    const uint32_t bad_lens[7] = {3u, 3u, 4u, 3u, 3u, 4u, 4u};
    for (uint32_t s = 0u; s < 7u; ++s) {
        srx_clipboard__ClipBuf256_t sb = sn_clipboard__clip_buf_new();
        for (uint32_t i = 0u; i < bad_lens[s]; ++i) {
            (void)sn_clipboard__clip_buf_push(&sb, bad_seqs[s][i]);
        }
        if (sn_clipboard__clip_quarantine_text(&sb).status != 4u) {
            fprintf(stderr, "clipboard disallowed scalar seq %u not rejected\n", s);
            return 1;
        }
    }
    const uint8_t vs16_ok[5] = {'a', 0xEFu, 0xB8u, 0x8Fu, 'b'};
    srx_clipboard__ClipBuf256_t ok_b = sn_clipboard__clip_buf_new();
    for (uint32_t i = 0u; i < 5u; ++i) {
        (void)sn_clipboard__clip_buf_push(&ok_b, vs16_ok[i]);
    }
    srx_clipboard__ClipTextResult_t ok_r = sn_clipboard__clip_quarantine_text(&ok_b);
    if (ok_r.status != 0u || ok_r.out.len != 5u) {
        fprintf(stderr, "clipboard VS16 should be allowed\n");
        return 1;
    }
    const uint8_t cf_seqs[8][4] = {
        {0xD8u, 0x80u, 0u, 0u},       /* U+0600 */
        {0xDBu, 0x9Du, 0u, 0u},       /* U+06DD */
        {0xDCu, 0x8Fu, 0u, 0u},       /* U+070F */
        {0xE0u, 0xA2u, 0x90u, 0u},    /* U+0890 */
        {0xE0u, 0xA3u, 0xA2u, 0u},    /* U+08E2 */
        {0xE1u, 0xA0u, 0x8Bu, 0u},    /* U+180B */
        {0xF0u, 0x9Bu, 0xB2u, 0xA0u}, /* U+1BCA0 */
        {0xF0u, 0x9Du, 0x85u, 0xB3u}  /* U+1D173 */
    };
    const uint32_t cf_lens[8] = {2u, 2u, 2u, 3u, 3u, 3u, 4u, 4u};
    for (uint32_t s = 0u; s < 8u; ++s) {
        srx_clipboard__ClipBuf256_t sb = sn_clipboard__clip_buf_new();
        for (uint32_t i = 0u; i < cf_lens[s]; ++i) {
            (void)sn_clipboard__clip_buf_push(&sb, cf_seqs[s][i]);
        }
        if (sn_clipboard__clip_quarantine_text(&sb).status != 4u) {
            fprintf(stderr, "clipboard Cf invisible-format seq %u not rejected\n", s);
            return 1;
        }
    }

    printf("OK wave3/pn_platform C23 UBSan parity passed\n");
    return 0;
}
