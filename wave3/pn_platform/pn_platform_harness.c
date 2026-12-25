#include <stdio.h>
#include "pn_platform.h"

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

    printf("OK wave3/pn_platform C11 UBSan parity passed\n");
    return 0;
}
