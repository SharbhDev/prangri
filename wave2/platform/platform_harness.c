/*
 * Wave 2 Prangri platform boundary parity harness (strict ISO C11).
 * Verifies wave2/platform/platform.sn generated C11 under -fsanitize=undefined
 * against the Rust bootstrap oracles (pn-platform, pn-core::telemetry).
 */

#include "platform.h"

#include <stdint.h>
#include <stdio.h>

_Static_assert(SRX_ABI_VERSION == 1u, "SRX_ABI_VERSION mismatch");
_Static_assert(sizeof(srx_PackedViewportHeaderPod_t) == 40u, "PackedViewportHeaderPod size");
_Static_assert(sizeof(srx_SeqlockReaderState_t) == 32u, "SeqlockReaderState size");
_Static_assert(sizeof(srx_SeqlockStepResult_t) == 40u, "SeqlockStepResult size");
_Static_assert(sizeof(srx_KeyChordPod_t) == 8u, "KeyChordPod size");
_Static_assert(sizeof(srx_TelemetryRateState_t) == 24u, "TelemetryRateState size");
_Static_assert(sizeof(srx_TelemetryDecision_t) == 32u, "TelemetryDecision size");

static uint64_t ref_hdr_fnv1a64(uint16_t cols, uint16_t rows) {
    uint8_t bytes[4];
    uint64_t h = 0xcbf29ce484222325ull;
    size_t i = 0u;
    bytes[0] = (uint8_t)(cols & 0xFFu);
    bytes[1] = (uint8_t)((cols >> 8) & 0xFFu);
    bytes[2] = (uint8_t)(rows & 0xFFu);
    bytes[3] = (uint8_t)((rows >> 8) & 0xFFu);
    for (i = 0u; i < 4u; ++i) {
        h = (h ^ (uint64_t)bytes[i]) * 0x00000100000001b3ull;
    }
    return h;
}

static int check_shm_seqlock(void) {
    srx_SeqlockReaderState_t st = sn_shm_reader_init();
    uint64_t exp_hash = ref_hdr_fnv1a64(80u, 24u);
    uint64_t got_hash = sn_shm_viewport_header_fnv1a64(80u, 24u);
    if (got_hash != exp_hash) {
        fprintf(stderr, "shm fnv1a mismatch got=%016llx exp=%016llx\n",
            (unsigned long long)got_hash, (unsigned long long)exp_hash);
        return 1;
    }

    srx_PackedViewportHeaderPod_t hdr = {
        0x53525856u, 1u, 80u, 24u, 0u, 0u, 2ull, 1920ull, got_hash
    };

    /* Bad magic */
    srx_PackedViewportHeaderPod_t bad = hdr;
    bad.magic = 0xDEADBEEFu;
    if (sn_shm_validate_sample(st, bad, 2ull, 2ull, 4096ull, got_hash).status != SRX_SHMSTATUS_SHMINVALIDMAGIC) {
        fprintf(stderr, "shm bad magic not rejected\n");
        return 1;
    }

    /* Bad version */
    bad = hdr;
    bad.version = 2u;
    if (sn_shm_validate_sample(st, bad, 2ull, 2ull, 4096ull, got_hash).status != SRX_SHMSTATUS_SHMUNSUPPORTEDVERSION) {
        fprintf(stderr, "shm bad version not rejected\n");
        return 1;
    }

    /* Oversized payload */
    bad = hdr;
    bad.payload_len = 8192ull;
    if (sn_shm_validate_sample(st, bad, 2ull, 2ull, 4096ull, got_hash).status != SRX_SHMSTATUS_SHMSIZEMISMATCH) {
        fprintf(stderr, "shm oversized payload not rejected\n");
        return 1;
    }

    /* Commit valid even generation */
    srx_SeqlockStepResult_t ok = sn_shm_validate_sample(st, hdr, 2ull, 2ull, 4096ull, got_hash);
    if (ok.status != SRX_SHMSTATUS_SHMOK
        || ok.state.has_last_good != 1u
        || ok.state.last_good_generation != 2ull
        || ok.state.last_good_fnv1a64 != got_hash) {
        fprintf(stderr, "shm valid commit mismatch\n");
        return 1;
    }
    st = ok.state;

    /* 3 torn retries + 4th exhaustion preserve last_good */
    uint32_t i = 0u;
    for (i = 0u; i < 3u; ++i) {
        srx_SeqlockStepResult_t torn = sn_shm_validate_sample(st, hdr, 3ull, 3ull, 4096ull, got_hash);
        if (torn.status != SRX_SHMSTATUS_SHMTORNRETRY
            || torn.state.last_good_generation != 2ull) {
            fprintf(stderr, "shm torn retry %u mismatch\n", i);
            return 1;
        }
        st = torn.state;
    }
    srx_SeqlockStepResult_t exh = sn_shm_validate_sample(st, hdr, 2ull, 4ull, 4096ull, got_hash);
    if (exh.status != SRX_SHMSTATUS_SHMSEQLOCKEXHAUSTED
        || exh.state.dropped_stale_frames != 1ull
        || exh.state.consecutive_retries != 0u
        || exh.state.last_good_generation != 2ull) {
        fprintf(stderr, "shm exhaustion mismatch\n");
        return 1;
    }

    /* Checksum mismatch */
    srx_SeqlockStepResult_t csum = sn_shm_validate_sample(exh.state, hdr, 2ull, 2ull, 4096ull, got_hash ^ 1ull);
    if (csum.status != SRX_SHMSTATUS_SHMCHECKSUMMISMATCH) {
        fprintf(stderr, "shm checksum mismatch not rejected\n");
        return 1;
    }

    /* Counter saturation: forged UINT32_MAX consecutive_retries and UINT64_MAX dropped_stale_frames */
    srx_SeqlockReaderState_t max_st = exh.state;
    max_st.consecutive_retries = UINT32_MAX;
    max_st.dropped_stale_frames = UINT64_MAX;
    srx_SeqlockStepResult_t sat_exh = sn_shm_validate_sample(max_st, hdr, 3ull, 3ull, 4096ull, got_hash);
    if (sat_exh.status != SRX_SHMSTATUS_SHMSEQLOCKEXHAUSTED
        || sat_exh.state.dropped_stale_frames != UINT64_MAX
        || sat_exh.state.consecutive_retries != 0u) {
        fprintf(stderr, "shm retry/drop saturation mismatch\n");
        return 1;
    }
    return 0;
}

static int check_clipboard(void) {
    if (sn_clip_check_text_byte(0x09u) != SRX_CLIPBOARDSTATUS_CLIPOK
        || sn_clip_check_text_byte(0x0Au) != SRX_CLIPBOARDSTATUS_CLIPOK
        || sn_clip_check_text_byte(0x0Du) != SRX_CLIPBOARDSTATUS_CLIPOK
        || sn_clip_check_text_byte(0x41u) != SRX_CLIPBOARDSTATUS_CLIPOK
        || sn_clip_check_text_byte(0xE2u) != SRX_CLIPBOARDSTATUS_CLIPOK) {
        fprintf(stderr, "clipboard valid text byte rejected\n");
        return 1;
    }
    if (sn_clip_check_text_byte(0x00u) != SRX_CLIPBOARDSTATUS_CLIPCONTROLINJECTION
        || sn_clip_check_text_byte(0x1Bu) != SRX_CLIPBOARDSTATUS_CLIPCONTROLINJECTION
        || sn_clip_check_text_byte(0x7Fu) != SRX_CLIPBOARDSTATUS_CLIPCONTROLINJECTION) {
        fprintf(stderr, "clipboard control byte not rejected\n");
        return 1;
    }
    if (sn_clip_check_text_len(0ull) != SRX_CLIPBOARDSTATUS_CLIPOVERSIZEDOREMPTY
        || sn_clip_check_text_len(1048576ull) != SRX_CLIPBOARDSTATUS_CLIPOK
        || sn_clip_check_text_len(1048577ull) != SRX_CLIPBOARDSTATUS_CLIPOVERSIZEDOREMPTY) {
        fprintf(stderr, "clipboard text length guard mismatch\n");
        return 1;
    }
    if (sn_clip_check_image_header(SRX_CLIPBOARDIMAGEMIME_MIMEPNG, 64ull, 0x89504E47u, 0x0D0A1A0Au, 0u) != SRX_CLIPBOARDSTATUS_CLIPOK
        || sn_clip_check_image_header(SRX_CLIPBOARDIMAGEMIME_MIMEPNG, 64ull, 0x89504E48u, 0x0D0A1A0Au, 0u) != SRX_CLIPBOARDSTATUS_CLIPMAGICMISMATCH
        || sn_clip_check_image_header(SRX_CLIPBOARDIMAGEMIME_MIMEJPEG, 64ull, 0xFFD8FFE0u, 0u, 0u) != SRX_CLIPBOARDSTATUS_CLIPOK
        || sn_clip_check_image_header(SRX_CLIPBOARDIMAGEMIME_MIMEWEBP, 64ull, 0x52494646u, 0x00000020u, 0x57454250u) != SRX_CLIPBOARDSTATUS_CLIPOK
        || sn_clip_check_image_header(SRX_CLIPBOARDIMAGEMIME_MIMESVGBLOCKED, 64ull, 0x3C737667u, 0u, 0u) != SRX_CLIPBOARDSTATUS_CLIPBLOCKEDMIME
        || sn_clip_check_image_header(SRX_CLIPBOARDIMAGEMIME_MIMEPNG, 0ull, 0x89504E47u, 0x0D0A1A0Au, 0u) != SRX_CLIPBOARDSTATUS_CLIPOVERSIZEDOREMPTY
        || sn_clip_check_image_header(SRX_CLIPBOARDIMAGEMIME_MIMEPNG, 16777217ull, 0x89504E47u, 0x0D0A1A0Au, 0u) != SRX_CLIPBOARDSTATUS_CLIPOVERSIZEDOREMPTY) {
        fprintf(stderr, "clipboard image header check mismatch\n");
        return 1;
    }
    return 0;
}

static int check_keymap_state_and_telemetry(void) {
    srx_KeyChordPod_t enter = { SRX_KEYCODEKIND_KEYENTER, 0u, 0u, 0u, 0u };
    srx_KeyChordPod_t esc = { SRX_KEYCODEKIND_KEYESCAPE, 0u, 0u, 0u, 0u };
    srx_KeyChordPod_t tab = { SRX_KEYCODEKIND_KEYTAB, 0u, 0u, 0u, 0u };
    srx_KeyChordPod_t btab = { SRX_KEYCODEKIND_KEYBACKTAB, 0u, 0u, 0u, 0u };
    srx_KeyChordPod_t ctrl_b = { SRX_KEYCODEKIND_KEYCHARB, 1u, 0u, 0u, 0u };
    srx_KeyChordPod_t ctrl_m = { SRX_KEYCODEKIND_KEYCHARM, 1u, 0u, 0u, 0u };
    srx_KeyChordPod_t ctrl_p = { SRX_KEYCODEKIND_KEYCHARP, 1u, 0u, 0u, 0u };

    if (sn_keymap_resolve_default(SRX_KEYCONTEXTKIND_CTXSAFETYMODAL, enter) != SRX_KEYACTIONKIND_ACTIONCONFIRMSAFETYMODAL
        || sn_keymap_resolve_default(SRX_KEYCONTEXTKIND_CTXSAFETYMODAL, esc) != SRX_KEYACTIONKIND_ACTIONDISMISSOVERLAY
        || sn_keymap_resolve_default(SRX_KEYCONTEXTKIND_CTXSAFETYMODAL, ctrl_p) != SRX_KEYACTIONKIND_ACTIONNONE
        || sn_keymap_resolve_default(SRX_KEYCONTEXTKIND_CTXSAFETYMODAL, ctrl_b) != SRX_KEYACTIONKIND_ACTIONNONE
        || sn_keymap_resolve_default(SRX_KEYCONTEXTKIND_CTXSAFETYMODAL, ctrl_m) != SRX_KEYACTIONKIND_ACTIONNONE
        || sn_keymap_resolve_default(SRX_KEYCONTEXTKIND_CTXSAFETYMODAL, tab) != SRX_KEYACTIONKIND_ACTIONNONE
        || sn_keymap_resolve_default(SRX_KEYCONTEXTKIND_CTXSAFETYMODAL, btab) != SRX_KEYACTIONKIND_ACTIONNONE) {
        fprintf(stderr, "keymap SafetyModal isolation mismatch\n");
        return 1;
    }

    if (sn_keymap_resolve_default(SRX_KEYCONTEXTKIND_CTXEDITOR, tab) != SRX_KEYACTIONKIND_ACTIONFOCUSNEXT
        || sn_keymap_resolve_default(SRX_KEYCONTEXTKIND_CTXEDITOR, btab) != SRX_KEYACTIONKIND_ACTIONFOCUSPREV
        || sn_keymap_resolve_default(SRX_KEYCONTEXTKIND_CTXGLOBAL, ctrl_b) != SRX_KEYACTIONKIND_ACTIONTOGGLERAIL
        || sn_keymap_resolve_default(SRX_KEYCONTEXTKIND_CTXGLOBAL, ctrl_m) != SRX_KEYACTIONKIND_ACTIONMORPHWORKSPACE
        || sn_keymap_resolve_default(SRX_KEYCONTEXTKIND_CTXGLOBAL, ctrl_p) != SRX_KEYACTIONKIND_ACTIONOPENCOMMANDPALETTE) {
        fprintf(stderr, "keymap default shortcut mismatch\n");
        return 1;
    }

    if (sn_ui_state_validate_header(1u, 0u, 2000u) != SRX_UISTATESTATUS_UISTATEOK
        || sn_ui_state_validate_header(1u, 1u, 9500u) != SRX_UISTATESTATUS_UISTATEOK
        || sn_ui_state_validate_header(2u, 0u, 2000u) != SRX_UISTATESTATUS_UISTATEUNSUPPORTEDVERSION
        || sn_ui_state_validate_header(1u, 2u, 2000u) != SRX_UISTATESTATUS_UISTATEINVALIDMODE
        || sn_ui_state_validate_header(1u, 0u, 499u) != SRX_UISTATESTATUS_UISTATERATIOOUTOFRANGE
        || sn_ui_state_validate_header(1u, 0u, 9501u) != SRX_UISTATESTATUS_UISTATERATIOOUTOFRANGE) {
        fprintf(stderr, "ui_state header validation mismatch\n");
        return 1;
    }

    srx_TelemetryRateState_t t = sn_telemetry_init();
    srx_TelemetryDecision_t d = sn_telemetry_record_device_lost(t, 100ull);
    if (d.accepted != 1u) { fprintf(stderr, "tel burst 1\n"); return 1; }
    d = sn_telemetry_record_device_lost(d.state, 101ull);
    if (d.accepted != 1u) { fprintf(stderr, "tel burst 2\n"); return 1; }
    d = sn_telemetry_record_device_lost(d.state, 102ull);
    if (d.accepted != 1u) { fprintf(stderr, "tel burst 3\n"); return 1; }
    d = sn_telemetry_record_device_lost(d.state, 500ull);
    if (d.accepted != 0u) { fprintf(stderr, "tel drop 500\n"); return 1; }
    d = sn_telemetry_record_device_lost(d.state, 1101ull);
    if (d.accepted != 0u) { fprintf(stderr, "tel drop 1101\n"); return 1; }
    d = sn_telemetry_record_device_lost(d.state, 1102ull);
    if (d.accepted != 1u
        || d.state.device_lost_seen != 6u
        || d.state.recorded_count != 4u
        || d.state.dropped_count != 2u) {
        fprintf(stderr, "tel accept 1102 mismatch\n");
        return 1;
    }

    /* Counter saturation: UINT32_MAX recorded_count must not wrap to 0 and bypass rate limit */
    srx_TelemetryRateState_t t_max = { UINT32_MAX, UINT32_MAX, UINT32_MAX, 0u, 1000ull };
    srx_TelemetryDecision_t d_drop = sn_telemetry_record_device_lost(t_max, 1500ull);
    if (d_drop.accepted != 0u
        || d_drop.state.device_lost_seen != UINT32_MAX
        || d_drop.state.recorded_count != UINT32_MAX
        || d_drop.state.dropped_count != UINT32_MAX) {
        fprintf(stderr, "tel drop saturation mismatch\n");
        return 1;
    }
    srx_TelemetryDecision_t d_acc = sn_telemetry_record_device_lost(t_max, 2500ull);
    if (d_acc.accepted != 1u
        || d_acc.state.device_lost_seen != UINT32_MAX
        || d_acc.state.recorded_count != UINT32_MAX) {
        fprintf(stderr, "tel accept saturation mismatch\n");
        return 1;
    }
    return 0;
}

int main(void) {
    if (check_shm_seqlock() != 0) { return 1; }
    if (check_clipboard() != 0) { return 1; }
    if (check_keymap_state_and_telemetry() != 0) { return 1; }
    printf("OK wave2/platform C11 UBSan parity passed\n");
    return 0;
}
