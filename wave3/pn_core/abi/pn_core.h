#ifndef SRX_ABI_PN_CORE_H
#define SRX_ABI_PN_CORE_H

#include <stddef.h>
#include <stdint.h>

#define SRX_ABI_VERSION 1u

typedef struct srx_slice {
    uint32_t arena_id;
    uint32_t offset;
    uint32_t len;
    uint32_t reserved;
} srx_slice_t;
_Static_assert(sizeof(srx_slice_t) == 16u, "srx_slice_t size");
_Static_assert(offsetof(srx_slice_t, offset) == 4u, "srx_slice_t offset");

enum srx_overlay__OverlayErr {
    SRX_OVERLAY__OVERLAYERR_OVERLAY__STACKFULL = 0u,
    SRX_OVERLAY__OVERLAYERR_OVERLAY__DUPLICATEID = 1u,
    SRX_OVERLAY__OVERLAYERR_OVERLAY__NOTFOUND = 2u,
    SRX_OVERLAY__OVERLAYERR_OVERLAY__GENERATIONOVERFLOW = 3u
};

enum srx_signals__SignalErr {
    SRX_SIGNALS__SIGNALERR_SIGNALS__CAPACITYEXCEEDED = 0u,
    SRX_SIGNALS__SIGNALERR_SIGNALS__UNKNOWNSIGNAL = 1u,
    SRX_SIGNALS__SIGNALERR_SIGNALS__CYCLEDETECTED = 2u
};

enum srx_tv__TvErr {
    SRX_TV__TVERR_TV__ZERODIMENSIONS = 0u,
    SRX_TV__TVERR_TV__DUPLICATETILEID = 1u,
    SRX_TV__TVERR_TV__OUTOFBOUNDS = 2u,
    SRX_TV__TVERR_TV__OVERLAPPINGTILE = 3u,
    SRX_TV__TVERR_TV__CAPACITYEXCEEDED = 4u
};

typedef struct srx_a11y_guard__LocalEditGuardPod {
    uint64_t expected_rev;
    uint64_t current_rev;
    uint64_t expected_gen;
    uint64_t current_gen;
    uint32_t utf8_bytes;
    uint8_t is_focused;
    uint8_t is_enabled;
    uint8_t is_readonly;
    uint8_t safety_modal_active;
    uint8_t ime_preedit_active;
} srx_a11y_guard__LocalEditGuardPod_t;
_Static_assert(sizeof(srx_a11y_guard__LocalEditGuardPod_t) == 48u, "srx_a11y_guard__LocalEditGuardPod_t size");
_Static_assert(offsetof(srx_a11y_guard__LocalEditGuardPod_t, expected_rev) == 0u, "srx_a11y_guard__LocalEditGuardPod_t.expected_rev");
_Static_assert(offsetof(srx_a11y_guard__LocalEditGuardPod_t, current_rev) == 8u, "srx_a11y_guard__LocalEditGuardPod_t.current_rev");
_Static_assert(offsetof(srx_a11y_guard__LocalEditGuardPod_t, expected_gen) == 16u, "srx_a11y_guard__LocalEditGuardPod_t.expected_gen");
_Static_assert(offsetof(srx_a11y_guard__LocalEditGuardPod_t, current_gen) == 24u, "srx_a11y_guard__LocalEditGuardPod_t.current_gen");
_Static_assert(offsetof(srx_a11y_guard__LocalEditGuardPod_t, utf8_bytes) == 32u, "srx_a11y_guard__LocalEditGuardPod_t.utf8_bytes");
_Static_assert(offsetof(srx_a11y_guard__LocalEditGuardPod_t, is_focused) == 36u, "srx_a11y_guard__LocalEditGuardPod_t.is_focused");
_Static_assert(offsetof(srx_a11y_guard__LocalEditGuardPod_t, is_enabled) == 37u, "srx_a11y_guard__LocalEditGuardPod_t.is_enabled");
_Static_assert(offsetof(srx_a11y_guard__LocalEditGuardPod_t, is_readonly) == 38u, "srx_a11y_guard__LocalEditGuardPod_t.is_readonly");
_Static_assert(offsetof(srx_a11y_guard__LocalEditGuardPod_t, safety_modal_active) == 39u, "srx_a11y_guard__LocalEditGuardPod_t.safety_modal_active");
_Static_assert(offsetof(srx_a11y_guard__LocalEditGuardPod_t, ime_preedit_active) == 40u, "srx_a11y_guard__LocalEditGuardPod_t.ime_preedit_active");

typedef struct srx_arr_u16_32 {
    uint16_t data[32u];
} srx_arr_u16_32_t;
_Static_assert(sizeof(srx_arr_u16_32_t) == 64u, "srx_arr_u16_32_t size");

typedef struct srx_arr_u8_10 {
    uint8_t data[10u];
} srx_arr_u8_10_t;
_Static_assert(sizeof(srx_arr_u8_10_t) == 10u, "srx_arr_u8_10_t size");

typedef struct srx_arr_u16_10 {
    uint16_t data[10u];
} srx_arr_u16_10_t;
_Static_assert(sizeof(srx_arr_u16_10_t) == 20u, "srx_arr_u16_10_t size");

typedef struct srx_arr_u64_10 {
    uint64_t data[10u];
} srx_arr_u64_10_t;
_Static_assert(sizeof(srx_arr_u64_10_t) == 80u, "srx_arr_u64_10_t size");

typedef struct srx_fidelity__FidelityPolicyState {
    uint8_t min_tier;
    uint8_t max_tier;
    uint32_t refresh_mhz;
    uint8_t adapter_kind;
    uint8_t power_source;
    uint8_t thermal_level;
    uint8_t remote_kind;
    uint8_t probe_ok;
    uint8_t backdrop_mode;
    uint8_t theme_index;
    uint8_t reduced_motion;
    uint8_t reduced_transparency;
    uint8_t high_contrast;
    uint8_t true_black_oled;
    uint8_t memory_pressure;
    uint8_t software_fallback;
    uint8_t mode;
    uint8_t pinned_tier;
    uint8_t effective;
    uint8_t budget_tier;
    uint16_t clamp_mask;
    uint8_t has_host_ceiling;
    uint8_t host_max_tier;
    uint8_t latched_backdrop;
    uint8_t ewma_initialized;
    uint8_t oscillation_level;
    uint8_t session_latched;
    uint64_t window_start_ms;
    uint64_t ewma_p95_us;
    uint64_t last_timestamp_ms;
    uint64_t last_transition_ms;
    uint64_t quiescent_wall_ms;
    uint64_t clean_active_ms;
    uint32_t clean_active_frames;
    uint64_t active_cooldown_ms;
    srx_arr_u16_32_t bins;
    srx_arr_u8_10_t tx_from;
    srx_arr_u8_10_t tx_to;
    srx_arr_u16_10_t tx_mask;
    srx_arr_u64_10_t tx_ts;
    uint32_t tx_head;
    uint32_t tx_len;
} srx_fidelity__FidelityPolicyState_t;
_Static_assert(sizeof(srx_fidelity__FidelityPolicyState_t) == 296u, "srx_fidelity__FidelityPolicyState_t size");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, min_tier) == 0u, "srx_fidelity__FidelityPolicyState_t.min_tier");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, max_tier) == 1u, "srx_fidelity__FidelityPolicyState_t.max_tier");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, refresh_mhz) == 4u, "srx_fidelity__FidelityPolicyState_t.refresh_mhz");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, adapter_kind) == 8u, "srx_fidelity__FidelityPolicyState_t.adapter_kind");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, power_source) == 9u, "srx_fidelity__FidelityPolicyState_t.power_source");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, thermal_level) == 10u, "srx_fidelity__FidelityPolicyState_t.thermal_level");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, remote_kind) == 11u, "srx_fidelity__FidelityPolicyState_t.remote_kind");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, probe_ok) == 12u, "srx_fidelity__FidelityPolicyState_t.probe_ok");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, backdrop_mode) == 13u, "srx_fidelity__FidelityPolicyState_t.backdrop_mode");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, theme_index) == 14u, "srx_fidelity__FidelityPolicyState_t.theme_index");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, reduced_motion) == 15u, "srx_fidelity__FidelityPolicyState_t.reduced_motion");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, reduced_transparency) == 16u, "srx_fidelity__FidelityPolicyState_t.reduced_transparency");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, high_contrast) == 17u, "srx_fidelity__FidelityPolicyState_t.high_contrast");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, true_black_oled) == 18u, "srx_fidelity__FidelityPolicyState_t.true_black_oled");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, memory_pressure) == 19u, "srx_fidelity__FidelityPolicyState_t.memory_pressure");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, software_fallback) == 20u, "srx_fidelity__FidelityPolicyState_t.software_fallback");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, mode) == 21u, "srx_fidelity__FidelityPolicyState_t.mode");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, pinned_tier) == 22u, "srx_fidelity__FidelityPolicyState_t.pinned_tier");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, effective) == 23u, "srx_fidelity__FidelityPolicyState_t.effective");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, budget_tier) == 24u, "srx_fidelity__FidelityPolicyState_t.budget_tier");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, clamp_mask) == 26u, "srx_fidelity__FidelityPolicyState_t.clamp_mask");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, has_host_ceiling) == 28u, "srx_fidelity__FidelityPolicyState_t.has_host_ceiling");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, host_max_tier) == 29u, "srx_fidelity__FidelityPolicyState_t.host_max_tier");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, latched_backdrop) == 30u, "srx_fidelity__FidelityPolicyState_t.latched_backdrop");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, ewma_initialized) == 31u, "srx_fidelity__FidelityPolicyState_t.ewma_initialized");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, oscillation_level) == 32u, "srx_fidelity__FidelityPolicyState_t.oscillation_level");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, session_latched) == 33u, "srx_fidelity__FidelityPolicyState_t.session_latched");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, window_start_ms) == 40u, "srx_fidelity__FidelityPolicyState_t.window_start_ms");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, ewma_p95_us) == 48u, "srx_fidelity__FidelityPolicyState_t.ewma_p95_us");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, last_timestamp_ms) == 56u, "srx_fidelity__FidelityPolicyState_t.last_timestamp_ms");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, last_transition_ms) == 64u, "srx_fidelity__FidelityPolicyState_t.last_transition_ms");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, quiescent_wall_ms) == 72u, "srx_fidelity__FidelityPolicyState_t.quiescent_wall_ms");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, clean_active_ms) == 80u, "srx_fidelity__FidelityPolicyState_t.clean_active_ms");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, clean_active_frames) == 88u, "srx_fidelity__FidelityPolicyState_t.clean_active_frames");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, active_cooldown_ms) == 96u, "srx_fidelity__FidelityPolicyState_t.active_cooldown_ms");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, bins) == 104u, "srx_fidelity__FidelityPolicyState_t.bins");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, tx_from) == 168u, "srx_fidelity__FidelityPolicyState_t.tx_from");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, tx_to) == 178u, "srx_fidelity__FidelityPolicyState_t.tx_to");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, tx_mask) == 188u, "srx_fidelity__FidelityPolicyState_t.tx_mask");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, tx_ts) == 208u, "srx_fidelity__FidelityPolicyState_t.tx_ts");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, tx_head) == 288u, "srx_fidelity__FidelityPolicyState_t.tx_head");
_Static_assert(offsetof(srx_fidelity__FidelityPolicyState_t, tx_len) == 292u, "srx_fidelity__FidelityPolicyState_t.tx_len");

typedef struct srx_fidelity__FidelityPressurePod {
    uint8_t has_host_ceiling;
    uint8_t host_max_tier;
    uint8_t software_fallback;
    uint8_t memory_pressure;
    uint8_t has_thermal;
    uint8_t thermal_level;
    uint8_t has_power;
    uint8_t power_source;
    uint8_t pressure_active;
} srx_fidelity__FidelityPressurePod_t;
_Static_assert(sizeof(srx_fidelity__FidelityPressurePod_t) == 9u, "srx_fidelity__FidelityPressurePod_t size");
_Static_assert(offsetof(srx_fidelity__FidelityPressurePod_t, has_host_ceiling) == 0u, "srx_fidelity__FidelityPressurePod_t.has_host_ceiling");
_Static_assert(offsetof(srx_fidelity__FidelityPressurePod_t, host_max_tier) == 1u, "srx_fidelity__FidelityPressurePod_t.host_max_tier");
_Static_assert(offsetof(srx_fidelity__FidelityPressurePod_t, software_fallback) == 2u, "srx_fidelity__FidelityPressurePod_t.software_fallback");
_Static_assert(offsetof(srx_fidelity__FidelityPressurePod_t, memory_pressure) == 3u, "srx_fidelity__FidelityPressurePod_t.memory_pressure");
_Static_assert(offsetof(srx_fidelity__FidelityPressurePod_t, has_thermal) == 4u, "srx_fidelity__FidelityPressurePod_t.has_thermal");
_Static_assert(offsetof(srx_fidelity__FidelityPressurePod_t, thermal_level) == 5u, "srx_fidelity__FidelityPressurePod_t.thermal_level");
_Static_assert(offsetof(srx_fidelity__FidelityPressurePod_t, has_power) == 6u, "srx_fidelity__FidelityPressurePod_t.has_power");
_Static_assert(offsetof(srx_fidelity__FidelityPressurePod_t, power_source) == 7u, "srx_fidelity__FidelityPressurePod_t.power_source");
_Static_assert(offsetof(srx_fidelity__FidelityPressurePod_t, pressure_active) == 8u, "srx_fidelity__FidelityPressurePod_t.pressure_active");

typedef struct srx_fidelity__FidelitySnapshotPod {
    uint8_t min_tier;
    uint8_t max_tier;
    uint32_t refresh_mhz;
    uint8_t adapter_kind;
    uint8_t power_source;
    uint8_t thermal_level;
    uint8_t remote_kind;
    uint8_t probe_ok;
    uint8_t backdrop_mode;
    uint8_t theme_index;
    uint8_t reduced_motion;
    uint8_t reduced_transparency;
    uint8_t high_contrast;
    uint8_t true_black_oled;
    uint8_t memory_pressure;
    uint8_t software_fallback;
} srx_fidelity__FidelitySnapshotPod_t;
_Static_assert(sizeof(srx_fidelity__FidelitySnapshotPod_t) == 24u, "srx_fidelity__FidelitySnapshotPod_t size");
_Static_assert(offsetof(srx_fidelity__FidelitySnapshotPod_t, min_tier) == 0u, "srx_fidelity__FidelitySnapshotPod_t.min_tier");
_Static_assert(offsetof(srx_fidelity__FidelitySnapshotPod_t, max_tier) == 1u, "srx_fidelity__FidelitySnapshotPod_t.max_tier");
_Static_assert(offsetof(srx_fidelity__FidelitySnapshotPod_t, refresh_mhz) == 4u, "srx_fidelity__FidelitySnapshotPod_t.refresh_mhz");
_Static_assert(offsetof(srx_fidelity__FidelitySnapshotPod_t, adapter_kind) == 8u, "srx_fidelity__FidelitySnapshotPod_t.adapter_kind");
_Static_assert(offsetof(srx_fidelity__FidelitySnapshotPod_t, power_source) == 9u, "srx_fidelity__FidelitySnapshotPod_t.power_source");
_Static_assert(offsetof(srx_fidelity__FidelitySnapshotPod_t, thermal_level) == 10u, "srx_fidelity__FidelitySnapshotPod_t.thermal_level");
_Static_assert(offsetof(srx_fidelity__FidelitySnapshotPod_t, remote_kind) == 11u, "srx_fidelity__FidelitySnapshotPod_t.remote_kind");
_Static_assert(offsetof(srx_fidelity__FidelitySnapshotPod_t, probe_ok) == 12u, "srx_fidelity__FidelitySnapshotPod_t.probe_ok");
_Static_assert(offsetof(srx_fidelity__FidelitySnapshotPod_t, backdrop_mode) == 13u, "srx_fidelity__FidelitySnapshotPod_t.backdrop_mode");
_Static_assert(offsetof(srx_fidelity__FidelitySnapshotPod_t, theme_index) == 14u, "srx_fidelity__FidelitySnapshotPod_t.theme_index");
_Static_assert(offsetof(srx_fidelity__FidelitySnapshotPod_t, reduced_motion) == 15u, "srx_fidelity__FidelitySnapshotPod_t.reduced_motion");
_Static_assert(offsetof(srx_fidelity__FidelitySnapshotPod_t, reduced_transparency) == 16u, "srx_fidelity__FidelitySnapshotPod_t.reduced_transparency");
_Static_assert(offsetof(srx_fidelity__FidelitySnapshotPod_t, high_contrast) == 17u, "srx_fidelity__FidelitySnapshotPod_t.high_contrast");
_Static_assert(offsetof(srx_fidelity__FidelitySnapshotPod_t, true_black_oled) == 18u, "srx_fidelity__FidelitySnapshotPod_t.true_black_oled");
_Static_assert(offsetof(srx_fidelity__FidelitySnapshotPod_t, memory_pressure) == 19u, "srx_fidelity__FidelitySnapshotPod_t.memory_pressure");
_Static_assert(offsetof(srx_fidelity__FidelitySnapshotPod_t, software_fallback) == 20u, "srx_fidelity__FidelitySnapshotPod_t.software_fallback");

typedef struct srx_fidelity__FidelityStateOut {
    uint8_t mode;
    uint8_t requested;
    uint8_t effective;
    uint16_t clamp_mask;
    uint8_t latched_backdrop;
    uint8_t backdrop_opaque;
    uint16_t scrim_min_bps;
    uint8_t oscillation_level;
    uint8_t session_latched;
    uint64_t ewma_p95_us;
} srx_fidelity__FidelityStateOut_t;
_Static_assert(sizeof(srx_fidelity__FidelityStateOut_t) == 24u, "srx_fidelity__FidelityStateOut_t size");
_Static_assert(offsetof(srx_fidelity__FidelityStateOut_t, mode) == 0u, "srx_fidelity__FidelityStateOut_t.mode");
_Static_assert(offsetof(srx_fidelity__FidelityStateOut_t, requested) == 1u, "srx_fidelity__FidelityStateOut_t.requested");
_Static_assert(offsetof(srx_fidelity__FidelityStateOut_t, effective) == 2u, "srx_fidelity__FidelityStateOut_t.effective");
_Static_assert(offsetof(srx_fidelity__FidelityStateOut_t, clamp_mask) == 4u, "srx_fidelity__FidelityStateOut_t.clamp_mask");
_Static_assert(offsetof(srx_fidelity__FidelityStateOut_t, latched_backdrop) == 6u, "srx_fidelity__FidelityStateOut_t.latched_backdrop");
_Static_assert(offsetof(srx_fidelity__FidelityStateOut_t, backdrop_opaque) == 7u, "srx_fidelity__FidelityStateOut_t.backdrop_opaque");
_Static_assert(offsetof(srx_fidelity__FidelityStateOut_t, scrim_min_bps) == 8u, "srx_fidelity__FidelityStateOut_t.scrim_min_bps");
_Static_assert(offsetof(srx_fidelity__FidelityStateOut_t, oscillation_level) == 10u, "srx_fidelity__FidelityStateOut_t.oscillation_level");
_Static_assert(offsetof(srx_fidelity__FidelityStateOut_t, session_latched) == 11u, "srx_fidelity__FidelityStateOut_t.session_latched");
_Static_assert(offsetof(srx_fidelity__FidelityStateOut_t, ewma_p95_us) == 16u, "srx_fidelity__FidelityStateOut_t.ewma_p95_us");

typedef struct srx_fidelity__VramHeadroomPod {
    uint8_t has_budget;
    uint8_t has_usage;
    uint64_t budget_bytes;
    uint64_t usage_bytes;
} srx_fidelity__VramHeadroomPod_t;
_Static_assert(sizeof(srx_fidelity__VramHeadroomPod_t) == 24u, "srx_fidelity__VramHeadroomPod_t size");
_Static_assert(offsetof(srx_fidelity__VramHeadroomPod_t, has_budget) == 0u, "srx_fidelity__VramHeadroomPod_t.has_budget");
_Static_assert(offsetof(srx_fidelity__VramHeadroomPod_t, has_usage) == 1u, "srx_fidelity__VramHeadroomPod_t.has_usage");
_Static_assert(offsetof(srx_fidelity__VramHeadroomPod_t, budget_bytes) == 8u, "srx_fidelity__VramHeadroomPod_t.budget_bytes");
_Static_assert(offsetof(srx_fidelity__VramHeadroomPod_t, usage_bytes) == 16u, "srx_fidelity__VramHeadroomPod_t.usage_bytes");

typedef struct srx_arr_u64_32 {
    uint64_t data[32u];
} srx_arr_u64_32_t;
_Static_assert(sizeof(srx_arr_u64_32_t) == 256u, "srx_arr_u64_32_t size");

typedef struct srx_arr_u8_32 {
    uint8_t data[32u];
} srx_arr_u8_32_t;
_Static_assert(sizeof(srx_arr_u8_32_t) == 32u, "srx_arr_u8_32_t size");

typedef struct srx_overlay__OverlayStack32 {
    srx_arr_u64_32_t ids;
    srx_arr_u64_32_t orders;
    srx_arr_u8_32_t layers;
    srx_arr_u8_32_t traps_focus;
    uint32_t len;
    uint64_t next_order;
} srx_overlay__OverlayStack32_t;
_Static_assert(sizeof(srx_overlay__OverlayStack32_t) == 592u, "srx_overlay__OverlayStack32_t size");
_Static_assert(offsetof(srx_overlay__OverlayStack32_t, ids) == 0u, "srx_overlay__OverlayStack32_t.ids");
_Static_assert(offsetof(srx_overlay__OverlayStack32_t, orders) == 256u, "srx_overlay__OverlayStack32_t.orders");
_Static_assert(offsetof(srx_overlay__OverlayStack32_t, layers) == 512u, "srx_overlay__OverlayStack32_t.layers");
_Static_assert(offsetof(srx_overlay__OverlayStack32_t, traps_focus) == 544u, "srx_overlay__OverlayStack32_t.traps_focus");
_Static_assert(offsetof(srx_overlay__OverlayStack32_t, len) == 576u, "srx_overlay__OverlayStack32_t.len");
_Static_assert(offsetof(srx_overlay__OverlayStack32_t, next_order) == 584u, "srx_overlay__OverlayStack32_t.next_order");

typedef struct srx_arr_u32_64 {
    uint32_t data[64u];
} srx_arr_u32_64_t;
_Static_assert(sizeof(srx_arr_u32_64_t) == 256u, "srx_arr_u32_64_t size");

typedef struct srx_arr_u64_64 {
    uint64_t data[64u];
} srx_arr_u64_64_t;
_Static_assert(sizeof(srx_arr_u64_64_t) == 512u, "srx_arr_u64_64_t size");

typedef struct srx_arr_u8_64 {
    uint8_t data[64u];
} srx_arr_u8_64_t;
_Static_assert(sizeof(srx_arr_u8_64_t) == 64u, "srx_arr_u8_64_t size");

typedef struct srx_signals__SignalGraph64 {
    srx_arr_u32_64_t owners;
    srx_arr_u64_64_t values;
    srx_arr_u8_64_t live;
    srx_arr_u64_64_t dep_mask;
    srx_arr_u64_64_t parent_mask;
    uint32_t live_count;
} srx_signals__SignalGraph64_t;
_Static_assert(sizeof(srx_signals__SignalGraph64_t) == 1864u, "srx_signals__SignalGraph64_t size");
_Static_assert(offsetof(srx_signals__SignalGraph64_t, owners) == 0u, "srx_signals__SignalGraph64_t.owners");
_Static_assert(offsetof(srx_signals__SignalGraph64_t, values) == 256u, "srx_signals__SignalGraph64_t.values");
_Static_assert(offsetof(srx_signals__SignalGraph64_t, live) == 768u, "srx_signals__SignalGraph64_t.live");
_Static_assert(offsetof(srx_signals__SignalGraph64_t, dep_mask) == 832u, "srx_signals__SignalGraph64_t.dep_mask");
_Static_assert(offsetof(srx_signals__SignalGraph64_t, parent_mask) == 1344u, "srx_signals__SignalGraph64_t.parent_mask");
_Static_assert(offsetof(srx_signals__SignalGraph64_t, live_count) == 1856u, "srx_signals__SignalGraph64_t.live_count");

typedef struct srx_text_fold__TextFoldOut {
    uint32_t c0;
    uint32_t c1;
    uint32_t c2;
    uint8_t len;
    uint8_t pad0;
    uint8_t pad1;
    uint8_t pad2;
} srx_text_fold__TextFoldOut_t;
_Static_assert(sizeof(srx_text_fold__TextFoldOut_t) == 16u, "srx_text_fold__TextFoldOut_t size");
_Static_assert(offsetof(srx_text_fold__TextFoldOut_t, c0) == 0u, "srx_text_fold__TextFoldOut_t.c0");
_Static_assert(offsetof(srx_text_fold__TextFoldOut_t, c1) == 4u, "srx_text_fold__TextFoldOut_t.c1");
_Static_assert(offsetof(srx_text_fold__TextFoldOut_t, c2) == 8u, "srx_text_fold__TextFoldOut_t.c2");
_Static_assert(offsetof(srx_text_fold__TextFoldOut_t, len) == 12u, "srx_text_fold__TextFoldOut_t.len");
_Static_assert(offsetof(srx_text_fold__TextFoldOut_t, pad0) == 13u, "srx_text_fold__TextFoldOut_t.pad0");
_Static_assert(offsetof(srx_text_fold__TextFoldOut_t, pad1) == 14u, "srx_text_fold__TextFoldOut_t.pad1");
_Static_assert(offsetof(srx_text_fold__TextFoldOut_t, pad2) == 15u, "srx_text_fold__TextFoldOut_t.pad2");

typedef struct srx_arr_u32_16 {
    uint32_t data[16u];
} srx_arr_u32_16_t;
_Static_assert(sizeof(srx_arr_u32_16_t) == 64u, "srx_arr_u32_16_t size");

typedef struct srx_arr_u8_16 {
    uint8_t data[16u];
} srx_arr_u8_16_t;
_Static_assert(sizeof(srx_arr_u8_16_t) == 16u, "srx_arr_u8_16_t size");

typedef struct srx_tv__TvGrid16 {
    uint8_t cols;
    uint8_t rows;
    uint32_t count;
    uint8_t has_focus;
    uint32_t focused_id;
    srx_arr_u32_16_t ids;
    srx_arr_u8_16_t tx;
    srx_arr_u8_16_t ty;
    srx_arr_u8_16_t cw;
    srx_arr_u8_16_t ch;
    srx_arr_u8_16_t stale;
    srx_arr_u8_64_t occ;
} srx_tv__TvGrid16_t;
_Static_assert(sizeof(srx_tv__TvGrid16_t) == 224u, "srx_tv__TvGrid16_t size");
_Static_assert(offsetof(srx_tv__TvGrid16_t, cols) == 0u, "srx_tv__TvGrid16_t.cols");
_Static_assert(offsetof(srx_tv__TvGrid16_t, rows) == 1u, "srx_tv__TvGrid16_t.rows");
_Static_assert(offsetof(srx_tv__TvGrid16_t, count) == 4u, "srx_tv__TvGrid16_t.count");
_Static_assert(offsetof(srx_tv__TvGrid16_t, has_focus) == 8u, "srx_tv__TvGrid16_t.has_focus");
_Static_assert(offsetof(srx_tv__TvGrid16_t, focused_id) == 12u, "srx_tv__TvGrid16_t.focused_id");
_Static_assert(offsetof(srx_tv__TvGrid16_t, ids) == 16u, "srx_tv__TvGrid16_t.ids");
_Static_assert(offsetof(srx_tv__TvGrid16_t, tx) == 80u, "srx_tv__TvGrid16_t.tx");
_Static_assert(offsetof(srx_tv__TvGrid16_t, ty) == 96u, "srx_tv__TvGrid16_t.ty");
_Static_assert(offsetof(srx_tv__TvGrid16_t, cw) == 112u, "srx_tv__TvGrid16_t.cw");
_Static_assert(offsetof(srx_tv__TvGrid16_t, ch) == 128u, "srx_tv__TvGrid16_t.ch");
_Static_assert(offsetof(srx_tv__TvGrid16_t, stale) == 144u, "srx_tv__TvGrid16_t.stale");
_Static_assert(offsetof(srx_tv__TvGrid16_t, occ) == 160u, "srx_tv__TvGrid16_t.occ");

uint8_t sn_a11y_guard__validate_local_edit(const srx_a11y_guard__LocalEditGuardPod_t * sn_v_g);
uint32_t sn_fidelity__fidelity_clamp_refresh_mhz(uint32_t sn_v_raw_mhz);
uint16_t sn_fidelity__fidelity_theme_scrim_min_bps(uint8_t sn_v_theme_index);
srx_fidelity__FidelityStateOut_t sn_fidelity__fidelity_state(const srx_fidelity__FidelityPolicyState_t * sn_v_st);
srx_fidelity__FidelityPolicyState_t sn_fidelity__fidelity_engine_new(srx_fidelity__FidelitySnapshotPod_t sn_v_snap, uint64_t sn_v_now_ms);
srx_fidelity__FidelityStateOut_t sn_fidelity__fidelity_set_mode(srx_fidelity__FidelityPolicyState_t * sn_v_st, uint8_t sn_v_mode, uint8_t sn_v_pinned_tier, uint64_t sn_v_now_ms);
srx_fidelity__FidelityStateOut_t sn_fidelity__fidelity_apply_pressure(srx_fidelity__FidelityPolicyState_t * sn_v_st, srx_fidelity__FidelityPressurePod_t sn_v_ev, uint64_t sn_v_now_ms);
srx_fidelity__FidelityStateOut_t sn_fidelity__fidelity_record_frame(srx_fidelity__FidelityPolicyState_t * sn_v_st, uint64_t sn_v_frame_us, uint64_t sn_v_now_ms);
uint8_t sn_fidelity__fidelity_classify_vram_pressure(srx_fidelity__VramHeadroomPod_t sn_v_vram);
srx_fidelity__FidelityStateOut_t sn_fidelity__fidelity_apply_vram_to_state(srx_fidelity__FidelityStateOut_t sn_v_state, srx_fidelity__VramHeadroomPod_t sn_v_vram);
srx_overlay__OverlayStack32_t sn_overlay__overlay_stack_new(void);
typedef struct srx_res_u32_overlay__OverlayErr {
    uint8_t is_ok;
    union {
        uint32_t ok;
        uint64_t err;
    } data;
} srx_res_u32_overlay__OverlayErr_t;
_Static_assert(sizeof(srx_res_u32_overlay__OverlayErr_t) == 16u, "srx_res_u32_overlay__OverlayErr_t size");

srx_res_u32_overlay__OverlayErr_t sn_overlay__overlay_push(srx_overlay__OverlayStack32_t * sn_v_s, uint64_t sn_v_id, uint8_t sn_v_layer, uint8_t sn_v_traps_focus);
uint64_t sn_overlay__overlay_mount_generation(const srx_overlay__OverlayStack32_t * sn_v_s, uint64_t sn_v_id);
srx_res_u32_overlay__OverlayErr_t sn_overlay__overlay_dismiss(srx_overlay__OverlayStack32_t * sn_v_s, uint64_t sn_v_id);
srx_res_u32_overlay__OverlayErr_t sn_overlay__overlay_resolve_safety_modal(srx_overlay__OverlayStack32_t * sn_v_s, uint64_t sn_v_id);
uint8_t sn_overlay__overlay_set_minimized(srx_overlay__OverlayStack32_t * sn_v_s, uint64_t sn_v_id, uint8_t sn_v_minimized);
uint8_t sn_overlay__overlay_is_minimized(const srx_overlay__OverlayStack32_t * sn_v_s, uint64_t sn_v_id);
typedef struct srx_res_u64_overlay__OverlayErr {
    uint8_t is_ok;
    union {
        uint64_t ok;
        uint64_t err;
    } data;
} srx_res_u64_overlay__OverlayErr_t;
_Static_assert(sizeof(srx_res_u64_overlay__OverlayErr_t) == 16u, "srx_res_u64_overlay__OverlayErr_t size");

srx_res_u64_overlay__OverlayErr_t sn_overlay__overlay_restore_minimized_safety_modal(srx_overlay__OverlayStack32_t * sn_v_s);
srx_res_u64_overlay__OverlayErr_t sn_overlay__overlay_pop_protected(srx_overlay__OverlayStack32_t * sn_v_s);
uint8_t sn_overlay__overlay_is_webview_occluded(const srx_overlay__OverlayStack32_t * sn_v_s);
srx_res_u64_overlay__OverlayErr_t sn_overlay__overlay_active_focus_owner(const srx_overlay__OverlayStack32_t * sn_v_s);
srx_signals__SignalGraph64_t sn_signals__signal_graph_new(void);
uint32_t sn_signals__signal_live_for_owner(const srx_signals__SignalGraph64_t * sn_v_g, uint32_t sn_v_owner);
typedef struct srx_res_u32_signals__SignalErr {
    uint8_t is_ok;
    union {
        uint32_t ok;
        uint64_t err;
    } data;
} srx_res_u32_signals__SignalErr_t;
_Static_assert(sizeof(srx_res_u32_signals__SignalErr_t) == 16u, "srx_res_u32_signals__SignalErr_t size");

srx_res_u32_signals__SignalErr_t sn_signals__signal_create(srx_signals__SignalGraph64_t * sn_v_g, uint32_t sn_v_owner, uint64_t sn_v_initial);
typedef struct srx_res_u64_signals__SignalErr {
    uint8_t is_ok;
    union {
        uint64_t ok;
        uint64_t err;
    } data;
} srx_res_u64_signals__SignalErr_t;
_Static_assert(sizeof(srx_res_u64_signals__SignalErr_t) == 16u, "srx_res_u64_signals__SignalErr_t size");

srx_res_u64_signals__SignalErr_t sn_signals__signal_get(const srx_signals__SignalGraph64_t * sn_v_g, uint32_t sn_v_id);
srx_res_u32_signals__SignalErr_t sn_signals__signal_add_dep(srx_signals__SignalGraph64_t * sn_v_g, uint32_t sn_v_derived, uint32_t sn_v_dep);
srx_res_u64_signals__SignalErr_t sn_signals__signal_set(srx_signals__SignalGraph64_t * sn_v_g, uint32_t sn_v_id, uint64_t sn_v_value);
uint32_t sn_signals__signal_dispose_owner(srx_signals__SignalGraph64_t * sn_v_g, uint32_t sn_v_owner);
uint8_t sn_text_fold__text_fold_is_combining(uint32_t sn_v_code);
srx_text_fold__TextFoldOut_t sn_text_fold__text_fold_scalar(uint32_t sn_v_code);
typedef struct srx_res_tv__TvGrid16_tv__TvErr {
    uint8_t is_ok;
    union {
        srx_tv__TvGrid16_t ok;
        uint64_t err;
    } data;
} srx_res_tv__TvGrid16_tv__TvErr_t;
_Static_assert(sizeof(srx_res_tv__TvGrid16_tv__TvErr_t) == 232u, "srx_res_tv__TvGrid16_tv__TvErr_t size");

srx_res_tv__TvGrid16_tv__TvErr_t sn_tv__tv_grid_new(uint8_t sn_v_cols, uint8_t sn_v_rows);
typedef struct srx_res_u32_tv__TvErr {
    uint8_t is_ok;
    union {
        uint32_t ok;
        uint64_t err;
    } data;
} srx_res_u32_tv__TvErr_t;
_Static_assert(sizeof(srx_res_u32_tv__TvErr_t) == 16u, "srx_res_u32_tv__TvErr_t size");

srx_res_u32_tv__TvErr_t sn_tv__tv_grid_add_tile(srx_tv__TvGrid16_t * sn_v_g, uint32_t sn_v_id, uint8_t sn_v_col, uint8_t sn_v_row, uint8_t sn_v_col_span, uint8_t sn_v_row_span);
uint32_t sn_tv__tv_grid_neighbor_idx(const srx_tv__TvGrid16_t * sn_v_g, uint32_t sn_v_from_idx, uint32_t sn_v_dir);
uint32_t sn_tv__tv_grid_scc_count(const srx_tv__TvGrid16_t * sn_v_g);
uint8_t sn_tv__tv_grid_is_strongly_connected(const srx_tv__TvGrid16_t * sn_v_g);
uint32_t sn_tv__tv_grid_update_offline(srx_tv__TvGrid16_t * sn_v_g, uint64_t sn_v_offline_secs);
uint32_t sn_core_g12_signals_verify(void);
uint32_t sn_core_inv_gui_08_overlay_verify(void);
uint32_t sn_core_ver_surf_50_tv_scc_verify(void);
uint32_t sn_core_fidelity_verify(void);
uint32_t sn_core_text_fold_verify(void);
uint32_t sn_core_a11y_guard_verify(void);

#endif /* SRX_ABI_PN_CORE_H */
