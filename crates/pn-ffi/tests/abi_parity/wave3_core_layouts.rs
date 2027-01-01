// Wave 3 layouts: seam and core packages.

fn wave3_core_layouts(m: &mut BTreeMap<&'static str, StructLayout>) {
    use pn_ffi::wave3::*;

    m.insert(
        "srx_arr_u16_32_t",
        StructLayout {
            size: size_of::<SrxArrU16_32>(),
            offsets: &[("data", offset_of!(SrxArrU16_32, data))],
        },
    );
    m.insert(
        "srx_arr_u8_10_t",
        StructLayout {
            size: size_of::<SrxArrU8_10>(),
            offsets: &[("data", offset_of!(SrxArrU8_10, data))],
        },
    );
    m.insert(
        "srx_arr_u16_10_t",
        StructLayout {
            size: size_of::<SrxArrU16_10>(),
            offsets: &[("data", offset_of!(SrxArrU16_10, data))],
        },
    );
    m.insert(
        "srx_arr_u64_10_t",
        StructLayout {
            size: size_of::<SrxArrU64_10>(),
            offsets: &[("data", offset_of!(SrxArrU64_10, data))],
        },
    );
    m.insert(
        "srx_fidelity__FidelitySnapshotPod_t",
        StructLayout {
            size: size_of::<SrxFidelitySnapshotPod>(),
            offsets: &[
                ("min_tier", offset_of!(SrxFidelitySnapshotPod, min_tier)),
                ("max_tier", offset_of!(SrxFidelitySnapshotPod, max_tier)),
                (
                    "refresh_mhz",
                    offset_of!(SrxFidelitySnapshotPod, refresh_mhz),
                ),
                (
                    "adapter_kind",
                    offset_of!(SrxFidelitySnapshotPod, adapter_kind),
                ),
                (
                    "power_source",
                    offset_of!(SrxFidelitySnapshotPod, power_source),
                ),
                (
                    "thermal_level",
                    offset_of!(SrxFidelitySnapshotPod, thermal_level),
                ),
                (
                    "remote_kind",
                    offset_of!(SrxFidelitySnapshotPod, remote_kind),
                ),
                ("probe_ok", offset_of!(SrxFidelitySnapshotPod, probe_ok)),
                (
                    "backdrop_mode",
                    offset_of!(SrxFidelitySnapshotPod, backdrop_mode),
                ),
                (
                    "theme_index",
                    offset_of!(SrxFidelitySnapshotPod, theme_index),
                ),
                (
                    "reduced_motion",
                    offset_of!(SrxFidelitySnapshotPod, reduced_motion),
                ),
                (
                    "reduced_transparency",
                    offset_of!(SrxFidelitySnapshotPod, reduced_transparency),
                ),
                (
                    "high_contrast",
                    offset_of!(SrxFidelitySnapshotPod, high_contrast),
                ),
                (
                    "true_black_oled",
                    offset_of!(SrxFidelitySnapshotPod, true_black_oled),
                ),
                (
                    "memory_pressure",
                    offset_of!(SrxFidelitySnapshotPod, memory_pressure),
                ),
                (
                    "software_fallback",
                    offset_of!(SrxFidelitySnapshotPod, software_fallback),
                ),
            ],
        },
    );
    m.insert(
        "srx_fidelity__FidelityPressurePod_t",
        StructLayout {
            size: size_of::<SrxFidelityPressurePod>(),
            offsets: &[
                (
                    "has_host_ceiling",
                    offset_of!(SrxFidelityPressurePod, has_host_ceiling),
                ),
                (
                    "host_max_tier",
                    offset_of!(SrxFidelityPressurePod, host_max_tier),
                ),
                (
                    "software_fallback",
                    offset_of!(SrxFidelityPressurePod, software_fallback),
                ),
                (
                    "memory_pressure",
                    offset_of!(SrxFidelityPressurePod, memory_pressure),
                ),
                (
                    "has_thermal",
                    offset_of!(SrxFidelityPressurePod, has_thermal),
                ),
                (
                    "thermal_level",
                    offset_of!(SrxFidelityPressurePod, thermal_level),
                ),
                ("has_power", offset_of!(SrxFidelityPressurePod, has_power)),
                (
                    "power_source",
                    offset_of!(SrxFidelityPressurePod, power_source),
                ),
                (
                    "pressure_active",
                    offset_of!(SrxFidelityPressurePod, pressure_active),
                ),
            ],
        },
    );
    m.insert(
        "srx_fidelity__FidelityStateOut_t",
        StructLayout {
            size: size_of::<SrxFidelityStateOut>(),
            offsets: &[
                ("mode", offset_of!(SrxFidelityStateOut, mode)),
                ("requested", offset_of!(SrxFidelityStateOut, requested)),
                ("effective", offset_of!(SrxFidelityStateOut, effective)),
                ("clamp_mask", offset_of!(SrxFidelityStateOut, clamp_mask)),
                (
                    "latched_backdrop",
                    offset_of!(SrxFidelityStateOut, latched_backdrop),
                ),
                (
                    "backdrop_opaque",
                    offset_of!(SrxFidelityStateOut, backdrop_opaque),
                ),
                (
                    "scrim_min_bps",
                    offset_of!(SrxFidelityStateOut, scrim_min_bps),
                ),
                (
                    "oscillation_level",
                    offset_of!(SrxFidelityStateOut, oscillation_level),
                ),
                (
                    "session_latched",
                    offset_of!(SrxFidelityStateOut, session_latched),
                ),
                ("ewma_p95_us", offset_of!(SrxFidelityStateOut, ewma_p95_us)),
            ],
        },
    );
    m.insert(
        "srx_fidelity__VramHeadroomPod_t",
        StructLayout {
            size: size_of::<SrxVramHeadroomPod>(),
            offsets: &[
                ("has_budget", offset_of!(SrxVramHeadroomPod, has_budget)),
                ("has_usage", offset_of!(SrxVramHeadroomPod, has_usage)),
                ("budget_bytes", offset_of!(SrxVramHeadroomPod, budget_bytes)),
                ("usage_bytes", offset_of!(SrxVramHeadroomPod, usage_bytes)),
            ],
        },
    );
    m.insert(
        "srx_fidelity__FidelityPolicyState_t",
        StructLayout {
            size: size_of::<SrxFidelityPolicyState>(),
            offsets: &[
                ("min_tier", offset_of!(SrxFidelityPolicyState, min_tier)),
                ("max_tier", offset_of!(SrxFidelityPolicyState, max_tier)),
                (
                    "refresh_mhz",
                    offset_of!(SrxFidelityPolicyState, refresh_mhz),
                ),
                (
                    "adapter_kind",
                    offset_of!(SrxFidelityPolicyState, adapter_kind),
                ),
                (
                    "power_source",
                    offset_of!(SrxFidelityPolicyState, power_source),
                ),
                (
                    "thermal_level",
                    offset_of!(SrxFidelityPolicyState, thermal_level),
                ),
                (
                    "remote_kind",
                    offset_of!(SrxFidelityPolicyState, remote_kind),
                ),
                ("probe_ok", offset_of!(SrxFidelityPolicyState, probe_ok)),
                (
                    "backdrop_mode",
                    offset_of!(SrxFidelityPolicyState, backdrop_mode),
                ),
                (
                    "theme_index",
                    offset_of!(SrxFidelityPolicyState, theme_index),
                ),
                (
                    "reduced_motion",
                    offset_of!(SrxFidelityPolicyState, reduced_motion),
                ),
                (
                    "reduced_transparency",
                    offset_of!(SrxFidelityPolicyState, reduced_transparency),
                ),
                (
                    "high_contrast",
                    offset_of!(SrxFidelityPolicyState, high_contrast),
                ),
                (
                    "true_black_oled",
                    offset_of!(SrxFidelityPolicyState, true_black_oled),
                ),
                (
                    "memory_pressure",
                    offset_of!(SrxFidelityPolicyState, memory_pressure),
                ),
                (
                    "software_fallback",
                    offset_of!(SrxFidelityPolicyState, software_fallback),
                ),
                ("mode", offset_of!(SrxFidelityPolicyState, mode)),
                (
                    "pinned_tier",
                    offset_of!(SrxFidelityPolicyState, pinned_tier),
                ),
                ("effective", offset_of!(SrxFidelityPolicyState, effective)),
                (
                    "budget_tier",
                    offset_of!(SrxFidelityPolicyState, budget_tier),
                ),
                ("clamp_mask", offset_of!(SrxFidelityPolicyState, clamp_mask)),
                (
                    "has_host_ceiling",
                    offset_of!(SrxFidelityPolicyState, has_host_ceiling),
                ),
                (
                    "host_max_tier",
                    offset_of!(SrxFidelityPolicyState, host_max_tier),
                ),
                (
                    "latched_backdrop",
                    offset_of!(SrxFidelityPolicyState, latched_backdrop),
                ),
                (
                    "ewma_initialized",
                    offset_of!(SrxFidelityPolicyState, ewma_initialized),
                ),
                (
                    "oscillation_level",
                    offset_of!(SrxFidelityPolicyState, oscillation_level),
                ),
                (
                    "session_latched",
                    offset_of!(SrxFidelityPolicyState, session_latched),
                ),
                (
                    "window_start_ms",
                    offset_of!(SrxFidelityPolicyState, window_start_ms),
                ),
                (
                    "ewma_p95_us",
                    offset_of!(SrxFidelityPolicyState, ewma_p95_us),
                ),
                (
                    "last_timestamp_ms",
                    offset_of!(SrxFidelityPolicyState, last_timestamp_ms),
                ),
                (
                    "last_transition_ms",
                    offset_of!(SrxFidelityPolicyState, last_transition_ms),
                ),
                (
                    "quiescent_wall_ms",
                    offset_of!(SrxFidelityPolicyState, quiescent_wall_ms),
                ),
                (
                    "clean_active_ms",
                    offset_of!(SrxFidelityPolicyState, clean_active_ms),
                ),
                (
                    "clean_active_frames",
                    offset_of!(SrxFidelityPolicyState, clean_active_frames),
                ),
                (
                    "active_cooldown_ms",
                    offset_of!(SrxFidelityPolicyState, active_cooldown_ms),
                ),
                ("bins", offset_of!(SrxFidelityPolicyState, bins)),
                ("tx_from", offset_of!(SrxFidelityPolicyState, tx_from)),
                ("tx_to", offset_of!(SrxFidelityPolicyState, tx_to)),
                ("tx_mask", offset_of!(SrxFidelityPolicyState, tx_mask)),
                ("tx_ts", offset_of!(SrxFidelityPolicyState, tx_ts)),
                ("tx_head", offset_of!(SrxFidelityPolicyState, tx_head)),
                ("tx_len", offset_of!(SrxFidelityPolicyState, tx_len)),
            ],
        },
    );
    m.insert(
        "srx_pacer__NativeDeadlineResult_t",
        StructLayout {
            size: size_of::<SrxNativeDeadlineResult>(),
            offsets: &[
                (
                    "has_deadline",
                    offset_of!(SrxNativeDeadlineResult, has_deadline),
                ),
                (
                    "deadline_ns",
                    offset_of!(SrxNativeDeadlineResult, deadline_ns),
                ),
            ],
        },
    );
    m.insert(
        "srx_pacer__NativeFramePacerState_t",
        StructLayout {
            size: size_of::<SrxNativeFramePacerState>(),
            offsets: &[
                ("mode", offset_of!(SrxNativeFramePacerState, mode)),
                (
                    "has_last_present",
                    offset_of!(SrxNativeFramePacerState, has_last_present),
                ),
                (
                    "refresh_mhz",
                    offset_of!(SrxNativeFramePacerState, refresh_mhz),
                ),
                (
                    "last_present_ns",
                    offset_of!(SrxNativeFramePacerState, last_present_ns),
                ),
            ],
        },
    );
    m.insert(
        "srx_slice_t",
        StructLayout {
            size: size_of::<SrxSlice>(),
            offsets: &[
                ("arena_id", offset_of!(SrxSlice, arena_id)),
                ("offset", offset_of!(SrxSlice, offset)),
                ("len", offset_of!(SrxSlice, len)),
                ("reserved", offset_of!(SrxSlice, reserved)),
            ],
        },
    );
    m.insert(
        "srx_arr_u8_4096_t",
        StructLayout {
            size: size_of::<SrxArrU8_4096>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_arr_u32_64_t",
        StructLayout {
            size: size_of::<SrxArrU32_64>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_arr_u8_64_t",
        StructLayout {
            size: size_of::<SrxArrU8_64>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_arr_u32_256_t",
        StructLayout {
            size: size_of::<SrxArrU32_256>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_arr_u64_32_t",
        StructLayout {
            size: size_of::<SrxArrU64_32>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_arr_u8_32_t",
        StructLayout {
            size: size_of::<SrxArrU8_32>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_arr_u64_64_t",
        StructLayout {
            size: size_of::<SrxArrU64_64>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_arr_u32_16_t",
        StructLayout {
            size: size_of::<SrxArrU32_16>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_arr_u8_16_t",
        StructLayout {
            size: size_of::<SrxArrU8_16>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_arena__FrameSlab4096_t",
        StructLayout {
            size: size_of::<SrxFrameSlab4096>(),
            offsets: &[
                ("arena_id", offset_of!(SrxFrameSlab4096, arena_id)),
                ("cursor", offset_of!(SrxFrameSlab4096, cursor)),
                ("peak", offset_of!(SrxFrameSlab4096, peak)),
                ("resets", offset_of!(SrxFrameSlab4096, resets)),
                ("oom_rejects", offset_of!(SrxFrameSlab4096, oom_rejects)),
                ("buf", offset_of!(SrxFrameSlab4096, buf)),
            ],
        },
    );
    m.insert(
        "srx_arena__FrameSlice_t",
        StructLayout {
            size: size_of::<SrxFrameSlice>(),
            offsets: &[
                ("arena_id", offset_of!(SrxFrameSlice, arena_id)),
                ("offset", offset_of!(SrxFrameSlice, offset)),
                ("len", offset_of!(SrxFrameSlice, len)),
                ("reserved", offset_of!(SrxFrameSlice, reserved)),
            ],
        },
    );
    m.insert(
        "srx_epoch__ObserverTable64_t",
        StructLayout {
            size: size_of::<SrxObserverTable64>(),
            offsets: &[
                ("workspace", offset_of!(SrxObserverTable64, workspace)),
                ("live_count", offset_of!(SrxObserverTable64, live_count)),
                (
                    "total_reclaimed",
                    offset_of!(SrxObserverTable64, total_reclaimed),
                ),
                ("panes", offset_of!(SrxObserverTable64, panes)),
                ("gens", offset_of!(SrxObserverTable64, gens)),
                ("live", offset_of!(SrxObserverTable64, live)),
            ],
        },
    );
    m.insert(
        "srx_intent__IntentItem_t",
        StructLayout {
            size: size_of::<SrxIntentItem>(),
            offsets: &[
                ("op_tag", offset_of!(SrxIntentItem, op_tag)),
                ("payload", offset_of!(SrxIntentItem, payload)),
            ],
        },
    );
    m.insert(
        "srx_intent__IntentRing256_t",
        StructLayout {
            size: size_of::<SrxIntentRing256>(),
            offsets: &[
                ("ops", offset_of!(SrxIntentRing256, ops)),
                ("payloads", offset_of!(SrxIntentRing256, payloads)),
                ("head", offset_of!(SrxIntentRing256, head)),
                ("tail", offset_of!(SrxIntentRing256, tail)),
                ("len", offset_of!(SrxIntentRing256, len)),
                ("draining", offset_of!(SrxIntentRing256, draining)),
                ("total_pushed", offset_of!(SrxIntentRing256, total_pushed)),
                ("total_drained", offset_of!(SrxIntentRing256, total_drained)),
                ("rejected_full", offset_of!(SrxIntentRing256, rejected_full)),
                (
                    "rejected_reentrant",
                    offset_of!(SrxIntentRing256, rejected_reentrant),
                ),
            ],
        },
    );
    m.insert(
        "srx_res_arena__FrameSlice_arena__ArenaErr_t",
        StructLayout {
            size: size_of::<SrxResFrameSliceArenaErr>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_res_u32_arena__ArenaErr_t",
        StructLayout {
            size: size_of::<SrxResU32ArenaErr>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_res_u8_arena__ArenaErr_t",
        StructLayout {
            size: size_of::<SrxResU8ArenaErr>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_res_handle_u64_epoch__EpochErr_t",
        StructLayout {
            size: size_of::<SrxResHandleU64EpochErr>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_res_u32_intent__IntentErr_t",
        StructLayout {
            size: size_of::<SrxResU32IntentErr>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_res_intent__IntentItem_intent__IntentErr_t",
        StructLayout {
            size: size_of::<SrxResIntentItemIntentErr>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_overlay__OverlayStack32_t",
        StructLayout {
            size: size_of::<SrxOverlayStack32>(),
            offsets: &[
                ("ids", offset_of!(SrxOverlayStack32, ids)),
                ("orders", offset_of!(SrxOverlayStack32, orders)),
                ("layers", offset_of!(SrxOverlayStack32, layers)),
                ("traps_focus", offset_of!(SrxOverlayStack32, traps_focus)),
                ("len", offset_of!(SrxOverlayStack32, len)),
                ("next_order", offset_of!(SrxOverlayStack32, next_order)),
                ("xs", offset_of!(SrxOverlayStack32, xs)),
                ("ys", offset_of!(SrxOverlayStack32, ys)),
                ("ws", offset_of!(SrxOverlayStack32, ws)),
                ("hs", offset_of!(SrxOverlayStack32, hs)),
            ],
        },
    );
    m.insert(
        "srx_signals__SignalGraph64_t",
        StructLayout {
            size: size_of::<SrxSignalGraph64>(),
            offsets: &[
                ("owners", offset_of!(SrxSignalGraph64, owners)),
                ("values", offset_of!(SrxSignalGraph64, values)),
                ("live", offset_of!(SrxSignalGraph64, live)),
                ("dep_mask", offset_of!(SrxSignalGraph64, dep_mask)),
                ("parent_mask", offset_of!(SrxSignalGraph64, parent_mask)),
                ("live_count", offset_of!(SrxSignalGraph64, live_count)),
            ],
        },
    );
    m.insert(
        "srx_a11y_guard__LocalEditGuardPod_t",
        StructLayout {
            size: size_of::<SrxLocalEditGuardPod>(),
            offsets: &[
                (
                    "expected_rev",
                    offset_of!(SrxLocalEditGuardPod, expected_rev),
                ),
                ("current_rev", offset_of!(SrxLocalEditGuardPod, current_rev)),
                (
                    "expected_gen",
                    offset_of!(SrxLocalEditGuardPod, expected_gen),
                ),
                ("current_gen", offset_of!(SrxLocalEditGuardPod, current_gen)),
                ("utf8_bytes", offset_of!(SrxLocalEditGuardPod, utf8_bytes)),
                ("is_focused", offset_of!(SrxLocalEditGuardPod, is_focused)),
                ("is_enabled", offset_of!(SrxLocalEditGuardPod, is_enabled)),
                ("is_readonly", offset_of!(SrxLocalEditGuardPod, is_readonly)),
                (
                    "safety_modal_active",
                    offset_of!(SrxLocalEditGuardPod, safety_modal_active),
                ),
                (
                    "ime_preedit_active",
                    offset_of!(SrxLocalEditGuardPod, ime_preedit_active),
                ),
            ],
        },
    );
    m.insert(
        "srx_text_fold__TextFoldOut_t",
        StructLayout {
            size: size_of::<SrxTextFoldOut>(),
            offsets: &[
                ("c0", offset_of!(SrxTextFoldOut, c0)),
                ("c1", offset_of!(SrxTextFoldOut, c1)),
                ("c2", offset_of!(SrxTextFoldOut, c2)),
                ("len", offset_of!(SrxTextFoldOut, len)),
                ("pad0", offset_of!(SrxTextFoldOut, pad0)),
                ("pad1", offset_of!(SrxTextFoldOut, pad1)),
                ("pad2", offset_of!(SrxTextFoldOut, pad2)),
            ],
        },
    );
    m.insert(
        "srx_theme__OklabQ16Pod_t",
        StructLayout {
            size: size_of::<SrxOklabQ16Pod>(),
            offsets: &[
                ("l", offset_of!(SrxOklabQ16Pod, l)),
                ("a", offset_of!(SrxOklabQ16Pod, a)),
                ("b", offset_of!(SrxOklabQ16Pod, b)),
                ("pad", offset_of!(SrxOklabQ16Pod, pad)),
            ],
        },
    );
    m.insert(
        "srx_theme__U128Pair_t",
        StructLayout {
            size: size_of::<SrxThemeU128Pair>(),
            offsets: &[
                ("sn_f_hi", offset_of!(SrxThemeU128Pair, sn_f_hi)),
                ("sn_f_lo", offset_of!(SrxThemeU128Pair, sn_f_lo)),
            ],
        },
    );
    m.insert(
        "srx_tv__TvGrid16_t",
        StructLayout {
            size: size_of::<SrxTvGrid16>(),
            offsets: &[
                ("cols", offset_of!(SrxTvGrid16, cols)),
                ("rows", offset_of!(SrxTvGrid16, rows)),
                ("count", offset_of!(SrxTvGrid16, count)),
                ("has_focus", offset_of!(SrxTvGrid16, has_focus)),
                ("focused_id", offset_of!(SrxTvGrid16, focused_id)),
                ("ids", offset_of!(SrxTvGrid16, ids)),
                ("tx", offset_of!(SrxTvGrid16, tx)),
                ("ty", offset_of!(SrxTvGrid16, ty)),
                ("cw", offset_of!(SrxTvGrid16, cw)),
                ("ch", offset_of!(SrxTvGrid16, ch)),
                ("stale", offset_of!(SrxTvGrid16, stale)),
                ("occ", offset_of!(SrxTvGrid16, occ)),
            ],
        },
    );
    m.insert(
        "srx_res_u32_overlay__OverlayErr_t",
        StructLayout {
            size: size_of::<SrxResU32OverlayErr>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_res_u64_overlay__OverlayErr_t",
        StructLayout {
            size: size_of::<SrxResU64OverlayErr>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_res_u32_signals__SignalErr_t",
        StructLayout {
            size: size_of::<SrxResU32SignalErr>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_res_u64_signals__SignalErr_t",
        StructLayout {
            size: size_of::<SrxResU64SignalErr>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_res_tv__TvGrid16_tv__TvErr_t",
        StructLayout {
            size: size_of::<SrxResTvGrid16TvErr>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_res_u32_tv__TvErr_t",
        StructLayout {
            size: size_of::<SrxResU32TvErr>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_theme_pack__ThemePackHeaderOut_t",
        StructLayout {
            size: size_of::<SrxThemePackHeaderOut>(),
            offsets: &[
                ("fnv1a64", offset_of!(SrxThemePackHeaderOut, fnv1a64)),
                ("payload_len", offset_of!(SrxThemePackHeaderOut, payload_len)),
                ("version", offset_of!(SrxThemePackHeaderOut, version)),
                ("flags", offset_of!(SrxThemePackHeaderOut, flags)),
                ("err_code", offset_of!(SrxThemePackHeaderOut, err_code)),
                ("polarity", offset_of!(SrxThemePackHeaderOut, polarity)),
                ("pad0", offset_of!(SrxThemePackHeaderOut, pad0)),
                ("pad1", offset_of!(SrxThemePackHeaderOut, pad1)),
                ("pad2", offset_of!(SrxThemePackHeaderOut, pad2)),
                ("pad3", offset_of!(SrxThemePackHeaderOut, pad3)),
                ("pad4", offset_of!(SrxThemePackHeaderOut, pad4)),
                ("pad5", offset_of!(SrxThemePackHeaderOut, pad5)),
            ],
        },
    );
}
