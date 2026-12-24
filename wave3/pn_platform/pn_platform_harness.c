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

    printf("OK wave3/pn_platform C11 UBSan parity passed\n");
    return 0;
}
