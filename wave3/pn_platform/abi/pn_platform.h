#ifndef SRX_ABI_PN_PLATFORM_H
#define SRX_ABI_PN_PLATFORM_H

#include <stddef.h>
#include <stdint.h>

#define SRX_ABI_VERSION 1u

#ifndef SRX_STATIC_ASSERT
#if defined(__cplusplus) || (defined(__STDC_VERSION__) && __STDC_VERSION__ >= 202311L)
#define SRX_STATIC_ASSERT(cond, msg) static_assert(cond, msg)
#else
#define SRX_STATIC_ASSERT(cond, msg) _Static_assert(cond, msg)
#endif
#endif

#ifndef SRX_ZERO_INIT
#if defined(__cplusplus) || (defined(__STDC_VERSION__) && __STDC_VERSION__ >= 202311L)
#define SRX_ZERO_INIT {}
#else
#define SRX_ZERO_INIT {0}
#endif
#endif

#ifndef SRX_SLICE_LIT
#ifdef __cplusplus
#define SRX_SLICE_LIT(len_u) srx_slice_t{0u, 0u, (len_u), 0u}
#else
#define SRX_SLICE_LIT(len_u) (srx_slice_t){0u, 0u, (len_u), 0u}
#endif
#endif

#ifdef __cplusplus
extern "C" {
#endif

#ifndef SRX_SLICE_T_DEFINED
#define SRX_SLICE_T_DEFINED
typedef struct srx_slice {
    uint32_t arena_id;
    uint32_t offset;
    uint32_t len;
    uint32_t reserved;
} srx_slice_t;
SRX_STATIC_ASSERT(sizeof(srx_slice_t) == 16u, "srx_slice_t size");
SRX_STATIC_ASSERT(offsetof(srx_slice_t, offset) == 4u, "srx_slice_t offset");
#endif

typedef struct srx_arr_u8_256 {
    uint8_t data[256u];
} srx_arr_u8_256_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_u8_256_t) == 256u, "srx_arr_u8_256_t size");

typedef struct srx_clipboard__ClipBuf256 {
    uint32_t len;
    srx_arr_u8_256_t bytes;
} srx_clipboard__ClipBuf256_t;
SRX_STATIC_ASSERT(sizeof(srx_clipboard__ClipBuf256_t) == 260u, "srx_clipboard__ClipBuf256_t size");
SRX_STATIC_ASSERT(offsetof(srx_clipboard__ClipBuf256_t, len) == 0u, "srx_clipboard__ClipBuf256_t.len");
SRX_STATIC_ASSERT(offsetof(srx_clipboard__ClipBuf256_t, bytes) == 4u, "srx_clipboard__ClipBuf256_t.bytes");

typedef struct srx_clipboard__ClipTextResult {
    uint8_t status;
    srx_clipboard__ClipBuf256_t out;
} srx_clipboard__ClipTextResult_t;
SRX_STATIC_ASSERT(sizeof(srx_clipboard__ClipTextResult_t) == 264u, "srx_clipboard__ClipTextResult_t size");
SRX_STATIC_ASSERT(offsetof(srx_clipboard__ClipTextResult_t, status) == 0u, "srx_clipboard__ClipTextResult_t.status");
SRX_STATIC_ASSERT(offsetof(srx_clipboard__ClipTextResult_t, out) == 4u, "srx_clipboard__ClipTextResult_t.out");

typedef struct srx_keymap__KeyChordPod {
    uint32_t key_code;
    uint8_t ctrl;
    uint8_t alt;
    uint8_t shift;
    uint8_t meta;
} srx_keymap__KeyChordPod_t;
SRX_STATIC_ASSERT(sizeof(srx_keymap__KeyChordPod_t) == 8u, "srx_keymap__KeyChordPod_t size");
SRX_STATIC_ASSERT(offsetof(srx_keymap__KeyChordPod_t, key_code) == 0u, "srx_keymap__KeyChordPod_t.key_code");
SRX_STATIC_ASSERT(offsetof(srx_keymap__KeyChordPod_t, ctrl) == 4u, "srx_keymap__KeyChordPod_t.ctrl");
SRX_STATIC_ASSERT(offsetof(srx_keymap__KeyChordPod_t, alt) == 5u, "srx_keymap__KeyChordPod_t.alt");
SRX_STATIC_ASSERT(offsetof(srx_keymap__KeyChordPod_t, shift) == 6u, "srx_keymap__KeyChordPod_t.shift");
SRX_STATIC_ASSERT(offsetof(srx_keymap__KeyChordPod_t, meta) == 7u, "srx_keymap__KeyChordPod_t.meta");

typedef struct srx_arr_u8_32 {
    uint8_t data[32u];
} srx_arr_u8_32_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_u8_32_t) == 32u, "srx_arr_u8_32_t size");

typedef struct srx_arr_u32_32 {
    uint32_t data[32u];
} srx_arr_u32_32_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_u32_32_t) == 128u, "srx_arr_u32_32_t size");

typedef struct srx_keymap__KeymapTable32 {
    uint32_t count;
    srx_arr_u8_32_t contexts;
    srx_arr_u32_32_t key_codes;
    srx_arr_u8_32_t mods;
    srx_arr_u8_32_t actions;
} srx_keymap__KeymapTable32_t;
SRX_STATIC_ASSERT(sizeof(srx_keymap__KeymapTable32_t) == 228u, "srx_keymap__KeymapTable32_t size");
SRX_STATIC_ASSERT(offsetof(srx_keymap__KeymapTable32_t, count) == 0u, "srx_keymap__KeymapTable32_t.count");
SRX_STATIC_ASSERT(offsetof(srx_keymap__KeymapTable32_t, contexts) == 4u, "srx_keymap__KeymapTable32_t.contexts");
SRX_STATIC_ASSERT(offsetof(srx_keymap__KeymapTable32_t, key_codes) == 36u, "srx_keymap__KeymapTable32_t.key_codes");
SRX_STATIC_ASSERT(offsetof(srx_keymap__KeymapTable32_t, mods) == 164u, "srx_keymap__KeymapTable32_t.mods");
SRX_STATIC_ASSERT(offsetof(srx_keymap__KeymapTable32_t, actions) == 196u, "srx_keymap__KeymapTable32_t.actions");

typedef struct srx_recovery__HostCapsPod {
    uint8_t has_display;
    uint8_t has_tty;
    uint8_t software_fallback_ok;
    uint8_t is_windows;
} srx_recovery__HostCapsPod_t;
SRX_STATIC_ASSERT(sizeof(srx_recovery__HostCapsPod_t) == 4u, "srx_recovery__HostCapsPod_t size");
SRX_STATIC_ASSERT(offsetof(srx_recovery__HostCapsPod_t, has_display) == 0u, "srx_recovery__HostCapsPod_t.has_display");
SRX_STATIC_ASSERT(offsetof(srx_recovery__HostCapsPod_t, has_tty) == 1u, "srx_recovery__HostCapsPod_t.has_tty");
SRX_STATIC_ASSERT(offsetof(srx_recovery__HostCapsPod_t, software_fallback_ok) == 2u, "srx_recovery__HostCapsPod_t.software_fallback_ok");
SRX_STATIC_ASSERT(offsetof(srx_recovery__HostCapsPod_t, is_windows) == 3u, "srx_recovery__HostCapsPod_t.is_windows");

typedef struct srx_recovery__RecoveryStepOut {
    uint8_t outcome;
    uint8_t active_backend;
    int32_t exit_code;
    uint32_t recent_resets;
    uint64_t wal_flushes;
} srx_recovery__RecoveryStepOut_t;
SRX_STATIC_ASSERT(sizeof(srx_recovery__RecoveryStepOut_t) == 24u, "srx_recovery__RecoveryStepOut_t size");
SRX_STATIC_ASSERT(offsetof(srx_recovery__RecoveryStepOut_t, outcome) == 0u, "srx_recovery__RecoveryStepOut_t.outcome");
SRX_STATIC_ASSERT(offsetof(srx_recovery__RecoveryStepOut_t, active_backend) == 1u, "srx_recovery__RecoveryStepOut_t.active_backend");
SRX_STATIC_ASSERT(offsetof(srx_recovery__RecoveryStepOut_t, exit_code) == 4u, "srx_recovery__RecoveryStepOut_t.exit_code");
SRX_STATIC_ASSERT(offsetof(srx_recovery__RecoveryStepOut_t, recent_resets) == 8u, "srx_recovery__RecoveryStepOut_t.recent_resets");
SRX_STATIC_ASSERT(offsetof(srx_recovery__RecoveryStepOut_t, wal_flushes) == 16u, "srx_recovery__RecoveryStepOut_t.wal_flushes");

typedef struct srx_arr_u64_16 {
    uint64_t data[16u];
} srx_arr_u64_16_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_u64_16_t) == 128u, "srx_arr_u64_16_t size");

typedef struct srx_recovery__GpuRecovery16 {
    uint8_t active_backend;
    uint64_t wal_flushes;
    uint32_t reset_count;
    srx_arr_u64_16_t timestamps;
} srx_recovery__GpuRecovery16_t;
SRX_STATIC_ASSERT(sizeof(srx_recovery__GpuRecovery16_t) == 152u, "srx_recovery__GpuRecovery16_t size");
SRX_STATIC_ASSERT(offsetof(srx_recovery__GpuRecovery16_t, active_backend) == 0u, "srx_recovery__GpuRecovery16_t.active_backend");
SRX_STATIC_ASSERT(offsetof(srx_recovery__GpuRecovery16_t, wal_flushes) == 8u, "srx_recovery__GpuRecovery16_t.wal_flushes");
SRX_STATIC_ASSERT(offsetof(srx_recovery__GpuRecovery16_t, reset_count) == 16u, "srx_recovery__GpuRecovery16_t.reset_count");
SRX_STATIC_ASSERT(offsetof(srx_recovery__GpuRecovery16_t, timestamps) == 24u, "srx_recovery__GpuRecovery16_t.timestamps");

typedef struct srx_arr_u8_64 {
    uint8_t data[64u];
} srx_arr_u8_64_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_u8_64_t) == 64u, "srx_arr_u8_64_t size");

typedef struct srx_shm__ShmPayload64 {
    uint32_t len;
    srx_arr_u8_64_t bytes;
} srx_shm__ShmPayload64_t;
SRX_STATIC_ASSERT(sizeof(srx_shm__ShmPayload64_t) == 68u, "srx_shm__ShmPayload64_t size");
SRX_STATIC_ASSERT(offsetof(srx_shm__ShmPayload64_t, len) == 0u, "srx_shm__ShmPayload64_t.len");
SRX_STATIC_ASSERT(offsetof(srx_shm__ShmPayload64_t, bytes) == 4u, "srx_shm__ShmPayload64_t.bytes");

typedef struct srx_shm__ShmFrameHeader {
    uint32_t magic;
    uint16_t version;
    uint64_t generation;
    uint16_t cols;
    uint16_t rows;
    uint32_t payload_len;
    uint64_t fnv1a64;
} srx_shm__ShmFrameHeader_t;
SRX_STATIC_ASSERT(sizeof(srx_shm__ShmFrameHeader_t) == 32u, "srx_shm__ShmFrameHeader_t size");
SRX_STATIC_ASSERT(offsetof(srx_shm__ShmFrameHeader_t, magic) == 0u, "srx_shm__ShmFrameHeader_t.magic");
SRX_STATIC_ASSERT(offsetof(srx_shm__ShmFrameHeader_t, version) == 4u, "srx_shm__ShmFrameHeader_t.version");
SRX_STATIC_ASSERT(offsetof(srx_shm__ShmFrameHeader_t, generation) == 8u, "srx_shm__ShmFrameHeader_t.generation");
SRX_STATIC_ASSERT(offsetof(srx_shm__ShmFrameHeader_t, cols) == 16u, "srx_shm__ShmFrameHeader_t.cols");
SRX_STATIC_ASSERT(offsetof(srx_shm__ShmFrameHeader_t, rows) == 18u, "srx_shm__ShmFrameHeader_t.rows");
SRX_STATIC_ASSERT(offsetof(srx_shm__ShmFrameHeader_t, payload_len) == 20u, "srx_shm__ShmFrameHeader_t.payload_len");
SRX_STATIC_ASSERT(offsetof(srx_shm__ShmFrameHeader_t, fnv1a64) == 24u, "srx_shm__ShmFrameHeader_t.fnv1a64");

typedef struct srx_shm__ShmReaderState {
    uint8_t has_good;
    uint64_t last_generation;
    uint64_t last_fnv1a64;
    uint64_t dropped_stale_frames;
    uint32_t attempt;
} srx_shm__ShmReaderState_t;
SRX_STATIC_ASSERT(sizeof(srx_shm__ShmReaderState_t) == 40u, "srx_shm__ShmReaderState_t size");
SRX_STATIC_ASSERT(offsetof(srx_shm__ShmReaderState_t, has_good) == 0u, "srx_shm__ShmReaderState_t.has_good");
SRX_STATIC_ASSERT(offsetof(srx_shm__ShmReaderState_t, last_generation) == 8u, "srx_shm__ShmReaderState_t.last_generation");
SRX_STATIC_ASSERT(offsetof(srx_shm__ShmReaderState_t, last_fnv1a64) == 16u, "srx_shm__ShmReaderState_t.last_fnv1a64");
SRX_STATIC_ASSERT(offsetof(srx_shm__ShmReaderState_t, dropped_stale_frames) == 24u, "srx_shm__ShmReaderState_t.dropped_stale_frames");
SRX_STATIC_ASSERT(offsetof(srx_shm__ShmReaderState_t, attempt) == 32u, "srx_shm__ShmReaderState_t.attempt");

srx_clipboard__ClipBuf256_t sn_clipboard__clip_buf_new(void);
uint8_t sn_clipboard__clip_buf_push(srx_clipboard__ClipBuf256_t * sn_v_b, uint8_t sn_v_byte);
srx_clipboard__ClipTextResult_t sn_clipboard__clip_quarantine_text(const srx_clipboard__ClipBuf256_t * sn_v_raw);
typedef struct srx_arr_u8_16 {
    uint8_t data[16u];
} srx_arr_u8_16_t;
SRX_STATIC_ASSERT(sizeof(srx_arr_u8_16_t) == 16u, "srx_arr_u8_16_t size");

uint8_t sn_clipboard__clip_quarantine_image_magic(uint8_t sn_v_mime_kind, srx_arr_u8_16_t sn_v_header16, uint32_t sn_v_byte_len);
srx_keymap__KeymapTable32_t sn_keymap__keymap_new(void);
uint8_t sn_keymap__keymap_bind(srx_keymap__KeymapTable32_t * sn_v_km, uint8_t sn_v_context, srx_keymap__KeyChordPod_t sn_v_chord, uint8_t sn_v_action);
srx_keymap__KeymapTable32_t sn_keymap__keymap_with_defaults(void);
uint8_t sn_keymap__keymap_resolve(const srx_keymap__KeymapTable32_t * sn_v_km, uint8_t sn_v_context, srx_keymap__KeyChordPod_t sn_v_chord);
srx_recovery__GpuRecovery16_t sn_recovery__recovery_new(uint8_t sn_v_initial_backend);
srx_recovery__RecoveryStepOut_t sn_recovery__recovery_on_device_lost(srx_recovery__GpuRecovery16_t * sn_v_r, uint64_t sn_v_now_ms, srx_recovery__HostCapsPod_t sn_v_caps);
srx_shm__ShmPayload64_t sn_shm__shm_payload_new(void);
uint8_t sn_shm__shm_payload_push(srx_shm__ShmPayload64_t * sn_v_p, uint8_t sn_v_byte);
uint64_t sn_shm__shm_viewport_fnv1a64(uint16_t sn_v_cols, uint16_t sn_v_rows, const srx_shm__ShmPayload64_t * sn_v_payload);
srx_shm__ShmReaderState_t sn_shm__shm_reader_new(void);
uint32_t sn_shm__shm_reader_begin(srx_shm__ShmReaderState_t * sn_v_st);
uint8_t sn_shm__shm_reader_step(srx_shm__ShmReaderState_t * sn_v_st, uint32_t sn_v_expected_mapping_bytes, uint64_t sn_v_gen_before, uint64_t sn_v_gen_after, srx_shm__ShmFrameHeader_t sn_v_hdr, const srx_shm__ShmPayload64_t * sn_v_payload);
uint32_t sn_platform_recovery_verify(void);
uint32_t sn_platform_shm_verify(void);
uint32_t sn_platform_clipboard_verify(void);
uint32_t sn_platform_keymap_verify(void);

#ifdef __cplusplus
}
#endif

#endif /* SRX_ABI_PN_PLATFORM_H */
