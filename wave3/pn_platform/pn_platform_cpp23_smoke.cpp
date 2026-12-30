#include <cstdint>
#include <cstdio>

#include "pn_platform.h"

static_assert(sizeof(srx_shm__ShmFrameHeader_t) == 32u, "ShmFrameHeader ABI size");
static_assert(sizeof(srx_shm__ShmReaderState_t) == 40u, "ShmReaderState ABI size");
static_assert(sizeof(srx_clipboard__ClipTextResult_t) == 264u, "ClipTextResult ABI size");

int main() {
    if (sn_platform_recovery_verify() != 1u ||
        sn_platform_shm_verify() != 1u ||
        sn_platform_clipboard_verify() != 1u ||
        sn_platform_keymap_verify() != 1u) {
        std::fprintf(stderr, "C++23 pn_platform verify entry failed\n");
        return 1;
    }
    srx_recovery__GpuRecovery16_t r_skew = sn_recovery__recovery_new(1u);
    srx_recovery__HostCapsPod_t caps = {0u, 1u, 0u, 0u};
    (void)sn_recovery__recovery_on_device_lost(&r_skew, 500000u, caps);
    srx_recovery__RecoveryStepOut_t pruned = sn_recovery__recovery_on_device_lost(&r_skew, 10000u, caps);
    if (pruned.recent_resets != 1u || pruned.outcome != 0u) {
        std::fprintf(stderr, "C++23 recovery clock-regression prune failed\n");
        return 1;
    }
    srx_recovery__GpuRecovery16_t r_sat = sn_recovery__recovery_new(1u);
    r_sat.wal_flushes = UINT64_MAX;
    srx_recovery__RecoveryStepOut_t sat = sn_recovery__recovery_on_device_lost(&r_sat, 1000u, caps);
    if (sat.wal_flushes != UINT64_MAX) {
        std::fprintf(stderr, "C++23 recovery wal_flushes saturation failed\n");
        return 1;
    }
    const uint8_t bad_seqs[4][4] = {
        {0xEFu, 0xB8u, 0x80u, 0u},
        {0xEFu, 0xB8u, 0x8Eu, 0u},
        {0xF3u, 0xA0u, 0x84u, 0x80u},
        {0xF3u, 0xA0u, 0x87u, 0xAFu}
    };
    const uint32_t bad_lens[4] = {3u, 3u, 4u, 4u};
    for (uint32_t s = 0u; s < 4u; ++s) {
        srx_clipboard__ClipBuf256_t sb = sn_clipboard__clip_buf_new();
        for (uint32_t i = 0u; i < bad_lens[s]; ++i) {
            (void)sn_clipboard__clip_buf_push(&sb, bad_seqs[s][i]);
        }
        if (sn_clipboard__clip_quarantine_text(&sb).status != 4u) {
            std::fprintf(stderr, "C++23 clipboard non-VS16 variation selector %u not rejected\n", s);
            return 1;
        }
    }
    const uint8_t vs16_ok[5] = {'a', 0xEFu, 0xB8u, 0x8Fu, 'b'};
    srx_clipboard__ClipBuf256_t ok_b = sn_clipboard__clip_buf_new();
    for (uint32_t i = 0u; i < 5u; ++i) {
        (void)sn_clipboard__clip_buf_push(&ok_b, vs16_ok[i]);
    }
    const srx_clipboard__ClipTextResult_t ok_r = sn_clipboard__clip_quarantine_text(&ok_b);
    if (ok_r.status != 0u || ok_r.out.len != 5u) {
        std::fprintf(stderr, "C++23 clipboard VS16 should be allowed\n");
        return 1;
    }
    const uint8_t cf_seqs[8][4] = {
        {0xD8u, 0x80u, 0u, 0u},
        {0xDBu, 0x9Du, 0u, 0u},
        {0xDCu, 0x8Fu, 0u, 0u},
        {0xE0u, 0xA2u, 0x90u, 0u},
        {0xE0u, 0xA3u, 0xA2u, 0u},
        {0xE1u, 0xA0u, 0x8Bu, 0u},
        {0xF0u, 0x9Bu, 0xB2u, 0xA0u},
        {0xF0u, 0x9Du, 0x85u, 0xB3u}
    };
    const uint32_t cf_lens[8] = {2u, 2u, 2u, 3u, 3u, 3u, 4u, 4u};
    for (uint32_t s = 0u; s < 8u; ++s) {
        srx_clipboard__ClipBuf256_t sb = sn_clipboard__clip_buf_new();
        for (uint32_t i = 0u; i < cf_lens[s]; ++i) {
            (void)sn_clipboard__clip_buf_push(&sb, cf_seqs[s][i]);
        }
        if (sn_clipboard__clip_quarantine_text(&sb).status != 4u) {
            std::fprintf(stderr, "C++23 clipboard Cf invisible-format %u not rejected\n", s);
            return 1;
        }
    }
    srx_shm__ShmPayload64_t shm_p = sn_shm__shm_payload_new();
    srx_shm__ShmFrameHeader_t torn_hdr = {0u, 99u, 3u, 0u, 0u, 128u, 0u};
    srx_shm__ShmReaderState_t shm_st = sn_shm__shm_reader_new();
    (void)sn_shm__shm_reader_begin(&shm_st);
    if (sn_shm__shm_reader_step(&shm_st, 64u, 4u, 4u, torn_hdr, &shm_p) != 4u) {
        std::fprintf(stderr, "C++23 shm_reader_step did not retry torn corrupt header\n");
        return 1;
    }
    std::printf("OK wave3/pn_platform C++23 UBSan interop passed\n");
    return 0;
}
