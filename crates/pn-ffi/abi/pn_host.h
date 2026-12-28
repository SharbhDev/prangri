/* SPDX-License-Identifier: Apache-2.0 */
/* Prangri six-surface host ABI header (PN_HOST_ABI_VERSION = 1u). */

#ifndef PN_HOST_H
#define PN_HOST_H

#include <stddef.h>
#include <stdint.h>

#ifndef PN_STATIC_ASSERT
#if defined(__cplusplus)
#define PN_STATIC_ASSERT(cond, msg) static_assert(cond, msg)
#else
#define PN_STATIC_ASSERT(cond, msg) _Static_assert(cond, msg)
#endif
#endif

#ifdef __cplusplus
extern "C" {
#endif

#define PN_HOST_ABI_VERSION 1u
#define PN_FFI_PANIC_STATUS 0xFFFFFFFFu
#define PN_MAX_FFI_FAULT_SLOTS 64u
#define PN_MAX_FFI_LEAVES 8u
#define PN_BREAKER_TRIP_COUNT 3u
#define PN_BREAKER_WINDOW_MS 5000u

typedef enum pn_SurfaceKind_e {
    PN_SURFACE_DESKTOP = 0u,
    PN_SURFACE_WEB = 1u,
    PN_SURFACE_MOBILE = 2u,
    PN_SURFACE_TABLET = 3u,
    PN_SURFACE_TV_10FT = 4u,
    PN_SURFACE_SBC_512MIB = 5u
} pn_SurfaceKind_t;

typedef enum pn_FfiFaultKind_e {
    PN_FAULT_NONE = 0u,
    PN_FAULT_NULL_POINTER = 1u,
    PN_FAULT_ABI_MISMATCH = 2u,
    PN_FAULT_BUFFER_TOO_SMALL = 3u,
    PN_FAULT_CALLBACK_PANIC = 4u,
    PN_FAULT_HOST_ERROR = 5u,
    PN_FAULT_INVALID_UTF8 = 6u,
    PN_FAULT_TIMEOUT = 7u
} pn_FfiFaultKind_t;

typedef struct pn_SurfaceDescriptorV1_s {
    uint8_t kind;
    uint8_t flags;
    uint16_t scale_q8;
    uint32_t width_px;
    uint32_t height_px;
    uint16_t refresh_hz_q8;
    uint16_t reserved;
    uint16_t inset_top_px;
    uint16_t inset_right_px;
    uint16_t inset_bottom_px;
    uint16_t inset_left_px;
    uint64_t surface_epoch;
} pn_SurfaceDescriptorV1_t;

PN_STATIC_ASSERT(sizeof(pn_SurfaceDescriptorV1_t) == 32u, "pn_SurfaceDescriptorV1_t size");
PN_STATIC_ASSERT(offsetof(pn_SurfaceDescriptorV1_t, kind) == 0u, "desc.kind");
PN_STATIC_ASSERT(offsetof(pn_SurfaceDescriptorV1_t, flags) == 1u, "desc.flags");
PN_STATIC_ASSERT(offsetof(pn_SurfaceDescriptorV1_t, scale_q8) == 2u, "desc.scale_q8");
PN_STATIC_ASSERT(offsetof(pn_SurfaceDescriptorV1_t, width_px) == 4u, "desc.width_px");
PN_STATIC_ASSERT(offsetof(pn_SurfaceDescriptorV1_t, height_px) == 8u, "desc.height_px");
PN_STATIC_ASSERT(offsetof(pn_SurfaceDescriptorV1_t, refresh_hz_q8) == 12u, "desc.refresh_hz_q8");
PN_STATIC_ASSERT(offsetof(pn_SurfaceDescriptorV1_t, reserved) == 14u, "desc.reserved");
PN_STATIC_ASSERT(offsetof(pn_SurfaceDescriptorV1_t, inset_top_px) == 16u, "desc.inset_top_px");
PN_STATIC_ASSERT(offsetof(pn_SurfaceDescriptorV1_t, inset_right_px) == 18u, "desc.inset_right_px");
PN_STATIC_ASSERT(offsetof(pn_SurfaceDescriptorV1_t, inset_bottom_px) == 20u, "desc.inset_bottom_px");
PN_STATIC_ASSERT(offsetof(pn_SurfaceDescriptorV1_t, inset_left_px) == 22u, "desc.inset_left_px");
PN_STATIC_ASSERT(offsetof(pn_SurfaceDescriptorV1_t, surface_epoch) == 24u, "desc.surface_epoch");

typedef struct pn_FfiFaultEntry_s {
    uint64_t timestamp_ms;
    uint64_t seq;
    uint32_t leaf_id;
    uint32_t status_code;
    uint32_t extra;
    uint8_t kind;
    uint8_t tripped;
    uint16_t reserved;
} pn_FfiFaultEntry_t;

PN_STATIC_ASSERT(sizeof(pn_FfiFaultEntry_t) == 32u, "pn_FfiFaultEntry_t size");
PN_STATIC_ASSERT(sizeof(pn_FfiFaultEntry_t) * PN_MAX_FFI_FAULT_SLOTS == 2048u, "fault ring size");
PN_STATIC_ASSERT(offsetof(pn_FfiFaultEntry_t, timestamp_ms) == 0u, "fault.timestamp_ms");
PN_STATIC_ASSERT(offsetof(pn_FfiFaultEntry_t, seq) == 8u, "fault.seq");
PN_STATIC_ASSERT(offsetof(pn_FfiFaultEntry_t, leaf_id) == 16u, "fault.leaf_id");
PN_STATIC_ASSERT(offsetof(pn_FfiFaultEntry_t, status_code) == 20u, "fault.status_code");
PN_STATIC_ASSERT(offsetof(pn_FfiFaultEntry_t, extra) == 24u, "fault.extra");
PN_STATIC_ASSERT(offsetof(pn_FfiFaultEntry_t, kind) == 28u, "fault.kind");
PN_STATIC_ASSERT(offsetof(pn_FfiFaultEntry_t, tripped) == 29u, "fault.tripped");
PN_STATIC_ASSERT(offsetof(pn_FfiFaultEntry_t, reserved) == 30u, "fault.reserved");

typedef struct pn_OsLeafVtableV1_s {
    uint32_t struct_size;
    uint32_t abi_version;
    void* user_ctx;
    uint32_t (*present_rgba)(void* ctx, const uint8_t* rgba, uint32_t len, uint32_t stride);
    uint32_t (*request_wake)(void* ctx, uint64_t deadline_us);
    uint32_t (*query_ime_rect)(void* ctx, int32_t* out_xywh4);
    uint32_t (*push_a11y_update)(void* ctx, const uint8_t* utf8_json, uint32_t len);
    uint32_t (*rasterize_glyph)(
        void* ctx,
        uint32_t codepoint,
        uint16_t px_q4,
        uint16_t scale_q8,
        uint8_t* dst_r8,
        uint32_t dst_cap,
        uint16_t* out_wh4
    );
    uint32_t (*read_clipboard_sanitized)(
        void* ctx,
        uint8_t* dst_utf8,
        uint32_t dst_cap,
        uint32_t* out_len
    );
} pn_OsLeafVtableV1_t;

PN_STATIC_ASSERT(
    sizeof(pn_OsLeafVtableV1_t) == 8u + 7u * sizeof(void*),
    "pn_OsLeafVtableV1_t size"
);
PN_STATIC_ASSERT(offsetof(pn_OsLeafVtableV1_t, struct_size) == 0u, "vtable.struct_size");
PN_STATIC_ASSERT(offsetof(pn_OsLeafVtableV1_t, abi_version) == 4u, "vtable.abi_version");
PN_STATIC_ASSERT(offsetof(pn_OsLeafVtableV1_t, user_ctx) == 8u, "vtable.user_ctx");
PN_STATIC_ASSERT(
    offsetof(pn_OsLeafVtableV1_t, present_rgba) == 8u + 1u * sizeof(void*),
    "vtable.present_rgba"
);
PN_STATIC_ASSERT(
    offsetof(pn_OsLeafVtableV1_t, request_wake) == 8u + 2u * sizeof(void*),
    "vtable.request_wake"
);
PN_STATIC_ASSERT(
    offsetof(pn_OsLeafVtableV1_t, query_ime_rect) == 8u + 3u * sizeof(void*),
    "vtable.query_ime_rect"
);
PN_STATIC_ASSERT(
    offsetof(pn_OsLeafVtableV1_t, push_a11y_update) == 8u + 4u * sizeof(void*),
    "vtable.push_a11y_update"
);
PN_STATIC_ASSERT(
    offsetof(pn_OsLeafVtableV1_t, rasterize_glyph) == 8u + 5u * sizeof(void*),
    "vtable.rasterize_glyph"
);
PN_STATIC_ASSERT(
    offsetof(pn_OsLeafVtableV1_t, read_clipboard_sanitized) == 8u + 6u * sizeof(void*),
    "vtable.read_clipboard_sanitized"
);

#ifdef __cplusplus
}
#endif

#endif /* PN_HOST_H */
