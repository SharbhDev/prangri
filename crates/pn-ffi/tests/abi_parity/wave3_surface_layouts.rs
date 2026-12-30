// Wave 3 layouts: diff, web, sbc, and shell packages.

fn wave3_surface_layouts(m: &mut BTreeMap<&'static str, StructLayout>) {
    use pn_ffi::wave3::*;

    // wave3/pn_diff
    m.insert(
        "srx_pixeldiff__PixelDiffAcc_t",
        StructLayout {
            size: size_of::<SrxPixelDiffAcc>(),
            offsets: &[
                ("diff_pixels", offset_of!(SrxPixelDiffAcc, diff_pixels)),
                ("sum_delta", offset_of!(SrxPixelDiffAcc, sum_delta)),
                ("left_fnv1a64", offset_of!(SrxPixelDiffAcc, left_fnv1a64)),
                ("right_fnv1a64", offset_of!(SrxPixelDiffAcc, right_fnv1a64)),
                ("width", offset_of!(SrxPixelDiffAcc, width)),
                ("height", offset_of!(SrxPixelDiffAcc, height)),
                (
                    "max_diff_ratio_ppm",
                    offset_of!(SrxPixelDiffAcc, max_diff_ratio_ppm),
                ),
                ("idx", offset_of!(SrxPixelDiffAcc, idx)),
                ("min_x", offset_of!(SrxPixelDiffAcc, min_x)),
                ("min_y", offset_of!(SrxPixelDiffAcc, min_y)),
                ("max_x", offset_of!(SrxPixelDiffAcc, max_x)),
                ("max_y", offset_of!(SrxPixelDiffAcc, max_y)),
                (
                    "max_channel_delta",
                    offset_of!(SrxPixelDiffAcc, max_channel_delta),
                ),
                ("max_delta_obs", offset_of!(SrxPixelDiffAcc, max_delta_obs)),
            ],
        },
    );
    m.insert(
        "srx_fg_iou__FgIouAcc_t",
        StructLayout {
            size: size_of::<SrxFgIouAcc>(),
            offsets: &[
                ("fg_left_pixels", offset_of!(SrxFgIouAcc, fg_left_pixels)),
                ("fg_right_pixels", offset_of!(SrxFgIouAcc, fg_right_pixels)),
                ("fg_intersection", offset_of!(SrxFgIouAcc, fg_intersection)),
                ("fg_union", offset_of!(SrxFgIouAcc, fg_union)),
                ("bg_r", offset_of!(SrxFgIouAcc, bg_r)),
                ("bg_g", offset_of!(SrxFgIouAcc, bg_g)),
                ("bg_b", offset_of!(SrxFgIouAcc, bg_b)),
                ("bg_a", offset_of!(SrxFgIouAcc, bg_a)),
                (
                    "max_channel_delta",
                    offset_of!(SrxFgIouAcc, max_channel_delta),
                ),
            ],
        },
    );
    m.insert(
        "srx_fg_iou__FgIouReportPod_t",
        StructLayout {
            size: size_of::<SrxFgIouReportPod>(),
            offsets: &[
                (
                    "fg_left_pixels",
                    offset_of!(SrxFgIouReportPod, fg_left_pixels),
                ),
                (
                    "fg_right_pixels",
                    offset_of!(SrxFgIouReportPod, fg_right_pixels),
                ),
                (
                    "fg_intersection",
                    offset_of!(SrxFgIouReportPod, fg_intersection),
                ),
                ("fg_union", offset_of!(SrxFgIouReportPod, fg_union)),
                ("fg_iou_ppm", offset_of!(SrxFgIouReportPod, fg_iou_ppm)),
            ],
        },
    );
    m.insert(
        "srx_pixeldiff__PixelDiffReportPod_t",
        StructLayout {
            size: size_of::<SrxPixelDiffReportPod>(),
            offsets: &[
                (
                    "total_pixels",
                    offset_of!(SrxPixelDiffReportPod, total_pixels),
                ),
                (
                    "diff_pixels",
                    offset_of!(SrxPixelDiffReportPod, diff_pixels),
                ),
                (
                    "left_fnv1a64",
                    offset_of!(SrxPixelDiffReportPod, left_fnv1a64),
                ),
                (
                    "right_fnv1a64",
                    offset_of!(SrxPixelDiffReportPod, right_fnv1a64),
                ),
                ("width", offset_of!(SrxPixelDiffReportPod, width)),
                ("height", offset_of!(SrxPixelDiffReportPod, height)),
                (
                    "diff_ratio_ppm",
                    offset_of!(SrxPixelDiffReportPod, diff_ratio_ppm),
                ),
                (
                    "mean_abs_delta_x100",
                    offset_of!(SrxPixelDiffReportPod, mean_abs_delta_x100),
                ),
                ("bbox_x", offset_of!(SrxPixelDiffReportPod, bbox_x)),
                ("bbox_y", offset_of!(SrxPixelDiffReportPod, bbox_y)),
                ("bbox_w", offset_of!(SrxPixelDiffReportPod, bbox_w)),
                ("bbox_h", offset_of!(SrxPixelDiffReportPod, bbox_h)),
                (
                    "max_channel_delta_observed",
                    offset_of!(SrxPixelDiffReportPod, max_channel_delta_observed),
                ),
                ("has_bbox", offset_of!(SrxPixelDiffReportPod, has_bbox)),
                ("passed", offset_of!(SrxPixelDiffReportPod, passed)),
            ],
        },
    );
    m.insert(
        "srx_ppm__PpmBuf256_t",
        StructLayout {
            size: size_of::<SrxPpmBuf256>(),
            offsets: &[
                ("len", offset_of!(SrxPpmBuf256, len)),
                ("bytes", offset_of!(SrxPpmBuf256, bytes)),
            ],
        },
    );
    m.insert(
        "srx_ppm__PpmHeaderOut_t",
        StructLayout {
            size: size_of::<SrxPpmHeaderOut>(),
            offsets: &[
                ("fnv1a64", offset_of!(SrxPpmHeaderOut, fnv1a64)),
                ("width", offset_of!(SrxPpmHeaderOut, width)),
                ("height", offset_of!(SrxPpmHeaderOut, height)),
                ("maxval", offset_of!(SrxPpmHeaderOut, maxval)),
                ("data_offset", offset_of!(SrxPpmHeaderOut, data_offset)),
                (
                    "expected_payload",
                    offset_of!(SrxPpmHeaderOut, expected_payload),
                ),
                (
                    "actual_payload",
                    offset_of!(SrxPpmHeaderOut, actual_payload),
                ),
                ("status", offset_of!(SrxPpmHeaderOut, status)),
            ],
        },
    );
    m.insert(
        "srx_ppm__TokenParseOut_t",
        StructLayout {
            size: size_of::<SrxTokenParseOut>(),
            offsets: &[
                ("next_pos", offset_of!(SrxTokenParseOut, next_pos)),
                ("value", offset_of!(SrxTokenParseOut, value)),
                ("ok", offset_of!(SrxTokenParseOut, ok)),
            ],
        },
    );
    m.insert(
        "srx_swatch__SwatchColorsPod_t",
        StructLayout {
            size: size_of::<SrxSwatchColorsPod>(),
            offsets: &[
                ("bg_canvas", offset_of!(SrxSwatchColorsPod, bg_canvas)),
                ("bg_recessed", offset_of!(SrxSwatchColorsPod, bg_recessed)),
                ("fg_primary", offset_of!(SrxSwatchColorsPod, fg_primary)),
                ("fg_muted", offset_of!(SrxSwatchColorsPod, fg_muted)),
                ("border", offset_of!(SrxSwatchColorsPod, border)),
                ("accent", offset_of!(SrxSwatchColorsPod, accent)),
            ],
        },
    );
    m.insert(
        "srx_swatch__SafetyCardColorsPod_t",
        StructLayout {
            size: size_of::<SrxSafetyCardColorsPod>(),
            offsets: &[
                ("bg", offset_of!(SrxSafetyCardColorsPod, bg)),
                ("fg", offset_of!(SrxSafetyCardColorsPod, fg)),
                ("border", offset_of!(SrxSafetyCardColorsPod, border)),
            ],
        },
    );
    m.insert(
        "srx_swatch__SwatchRectOp_t",
        StructLayout {
            size: size_of::<SrxSwatchRectOp>(),
            offsets: &[
                ("x", offset_of!(SrxSwatchRectOp, x)),
                ("y", offset_of!(SrxSwatchRectOp, y)),
                ("w", offset_of!(SrxSwatchRectOp, w)),
                ("h", offset_of!(SrxSwatchRectOp, h)),
                ("color_argb", offset_of!(SrxSwatchRectOp, color_argb)),
                ("radius_px", offset_of!(SrxSwatchRectOp, radius_px)),
                ("band", offset_of!(SrxSwatchRectOp, band)),
                ("valid", offset_of!(SrxSwatchRectOp, valid)),
            ],
        },
    );
    // wave3/pn_web
    m.insert(
        "srx_camera__CameraGuard32_t",
        StructLayout {
            size: size_of::<SrxCameraGuard32>(),
            offsets: &[
                ("active_count", offset_of!(SrxCameraGuard32, active_count)),
                (
                    "stopped_tracks",
                    offset_of!(SrxCameraGuard32, stopped_tracks),
                ),
                (
                    "explicit_user_click",
                    offset_of!(SrxCameraGuard32, explicit_user_click),
                ),
                ("tracks", offset_of!(SrxCameraGuard32, tracks)),
            ],
        },
    );
    m.insert(
        "srx_dom__DomBridge256_t",
        StructLayout {
            size: size_of::<SrxDomBridge256>(),
            offsets: &[
                ("focused", offset_of!(SrxDomBridge256, focused)),
                (
                    "preedit_active",
                    offset_of!(SrxDomBridge256, preedit_active),
                ),
                ("caret_x_px", offset_of!(SrxDomBridge256, caret_x_px)),
                ("caret_y_px", offset_of!(SrxDomBridge256, caret_y_px)),
                ("caret_h_px", offset_of!(SrxDomBridge256, caret_h_px)),
                ("sel_u16_start", offset_of!(SrxDomBridge256, sel_u16_start)),
                ("sel_u16_end", offset_of!(SrxDomBridge256, sel_u16_end)),
                ("aria_seq", offset_of!(SrxDomBridge256, aria_seq)),
                ("last_aria_len", offset_of!(SrxDomBridge256, last_aria_len)),
                ("buf_len", offset_of!(SrxDomBridge256, buf_len)),
                ("buf", offset_of!(SrxDomBridge256, buf)),
            ],
        },
    );
    m.insert(
        "srx_dom__FindStats_t",
        StructLayout {
            size: size_of::<SrxFindStats>(),
            offsets: &[
                ("count", offset_of!(SrxFindStats, count)),
                ("first_start", offset_of!(SrxFindStats, first_start)),
                ("first_end", offset_of!(SrxFindStats, first_end)),
                ("found", offset_of!(SrxFindStats, found)),
            ],
        },
    );
    // wave3/pn_sbc
    m.insert(
        "srx_color__C8Palette256_t",
        StructLayout {
            size: size_of::<SrxC8Palette256>(),
            offsets: &[
                ("len", offset_of!(SrxC8Palette256, len)),
                ("entries", offset_of!(SrxC8Palette256, entries)),
            ],
        },
    );
    m.insert(
        "srx_color__Rgb8Pod_t",
        StructLayout {
            size: size_of::<SrxRgb8Pod>(),
            offsets: &[
                ("r", offset_of!(SrxRgb8Pod, r)),
                ("g", offset_of!(SrxRgb8Pod, g)),
                ("b", offset_of!(SrxRgb8Pod, b)),
                ("pad", offset_of!(SrxRgb8Pod, pad)),
            ],
        },
    );
    m.insert(
        "srx_color__PaletteSlotOut_t",
        StructLayout {
            size: size_of::<SrxPaletteSlotOut>(),
            offsets: &[
                ("slot", offset_of!(SrxPaletteSlotOut, slot)),
                ("status", offset_of!(SrxPaletteSlotOut, status)),
            ],
        },
    );
    m.insert(
        "srx_display__G14SamplePod_t",
        StructLayout {
            size: size_of::<SrxG14SamplePod>(),
            offsets: &[
                (
                    "idle_rss_bytes",
                    offset_of!(SrxG14SamplePod, idle_rss_bytes),
                ),
                ("width", offset_of!(SrxG14SamplePod, width)),
                ("height", offset_of!(SrxG14SamplePod, height)),
                (
                    "dormant_cpu_millipct",
                    offset_of!(SrxG14SamplePod, dormant_cpu_millipct),
                ),
                ("idle_timers", offset_of!(SrxG14SamplePod, idle_timers)),
                (
                    "busy_write_rejects",
                    offset_of!(SrxG14SamplePod, busy_write_rejects),
                ),
            ],
        },
    );
    m.insert(
        "srx_display__G14VerdictPod_t",
        StructLayout {
            size: size_of::<SrxG14VerdictPod>(),
            offsets: &[
                (
                    "within_probe_rss_target",
                    offset_of!(SrxG14VerdictPod, within_probe_rss_target),
                ),
                (
                    "within_dormant_cpu_target",
                    offset_of!(SrxG14VerdictPod, within_dormant_cpu_target),
                ),
                (
                    "within_1080p_cap",
                    offset_of!(SrxG14VerdictPod, within_1080p_cap),
                ),
                (
                    "stop_loss_triggered",
                    offset_of!(SrxG14VerdictPod, stop_loss_triggered),
                ),
                ("passed", offset_of!(SrxG14VerdictPod, passed)),
            ],
        },
    );
    m.insert(
        "srx_display__SbcSwapState_t",
        StructLayout {
            size: size_of::<SrxSbcSwapState>(),
            offsets: &[
                (
                    "frames_presented",
                    offset_of!(SrxSbcSwapState, frames_presented),
                ),
                (
                    "busy_write_rejects",
                    offset_of!(SrxSbcSwapState, busy_write_rejects),
                ),
                ("front_slot", offset_of!(SrxSbcSwapState, front_slot)),
                ("slot0_busy", offset_of!(SrxSbcSwapState, slot0_busy)),
                ("slot1_busy", offset_of!(SrxSbcSwapState, slot1_busy)),
            ],
        },
    );
    m.insert(
        "srx_grid__DirtyGrid64_t",
        StructLayout {
            size: size_of::<SrxDirtyGrid64>(),
            offsets: &[
                ("origin_x", offset_of!(SrxDirtyGrid64, origin_x)),
                ("origin_y", offset_of!(SrxDirtyGrid64, origin_y)),
                ("cols", offset_of!(SrxDirtyGrid64, cols)),
                ("rows", offset_of!(SrxDirtyGrid64, rows)),
                ("cur_x0", offset_of!(SrxDirtyGrid64, cur_x0)),
                ("cur_x1", offset_of!(SrxDirtyGrid64, cur_x1)),
                ("prev_x0", offset_of!(SrxDirtyGrid64, prev_x0)),
                ("prev_x1", offset_of!(SrxDirtyGrid64, prev_x1)),
                ("cur_dirty", offset_of!(SrxDirtyGrid64, cur_dirty)),
                ("prev_dirty", offset_of!(SrxDirtyGrid64, prev_dirty)),
            ],
        },
    );
    m.insert(
        "srx_grid__GridDamageRect_t",
        StructLayout {
            size: size_of::<SrxGridDamageRect>(),
            offsets: &[
                ("x", offset_of!(SrxGridDamageRect, x)),
                ("y", offset_of!(SrxGridDamageRect, y)),
                ("width", offset_of!(SrxGridDamageRect, width)),
                ("height", offset_of!(SrxGridDamageRect, height)),
                ("valid", offset_of!(SrxGridDamageRect, valid)),
            ],
        },
    );
    m.insert(
        "srx_input__FocusRing8_t",
        StructLayout {
            size: size_of::<SrxFocusRing8>(),
            offsets: &[
                ("len", offset_of!(SrxFocusRing8, len)),
                ("index", offset_of!(SrxFocusRing8, index)),
                ("panes", offset_of!(SrxFocusRing8, panes)),
            ],
        },
    );
    m.insert(
        "srx_input__AnsiBuf64_t",
        StructLayout {
            size: size_of::<SrxAnsiBuf64>(),
            offsets: &[
                ("len", offset_of!(SrxAnsiBuf64, len)),
                ("bytes", offset_of!(SrxAnsiBuf64, bytes)),
            ],
        },
    );
    m.insert(
        "srx_input__AnsiKeyList32_t",
        StructLayout {
            size: size_of::<SrxAnsiKeyList32>(),
            offsets: &[
                ("len", offset_of!(SrxAnsiKeyList32, len)),
                ("codes", offset_of!(SrxAnsiKeyList32, codes)),
                ("kinds", offset_of!(SrxAnsiKeyList32, kinds)),
            ],
        },
    );
    // wave3/pn_shell
    m.insert(
        "srx_gates__GateSuiteState_t",
        StructLayout {
            size: size_of::<SrxGateSuiteState>(),
            offsets: &[
                (
                    "recorded_mask",
                    offset_of!(SrxGateSuiteState, recorded_mask),
                ),
                ("passed_mask", offset_of!(SrxGateSuiteState, passed_mask)),
                (
                    "hard_fail_mask",
                    offset_of!(SrxGateSuiteState, hard_fail_mask),
                ),
                ("total_gates", offset_of!(SrxGateSuiteState, total_gates)),
            ],
        },
    );
    m.insert(
        "srx_gates__GateSuiteVerdict_t",
        StructLayout {
            size: size_of::<SrxGateSuiteVerdict>(),
            offsets: &[
                ("total_gates", offset_of!(SrxGateSuiteVerdict, total_gates)),
                (
                    "passed_count",
                    offset_of!(SrxGateSuiteVerdict, passed_count),
                ),
                (
                    "failed_count",
                    offset_of!(SrxGateSuiteVerdict, failed_count),
                ),
                ("tier0_pass", offset_of!(SrxGateSuiteVerdict, tier0_pass)),
                (
                    "hard_fail_breached",
                    offset_of!(SrxGateSuiteVerdict, hard_fail_breached),
                ),
                ("all_passed", offset_of!(SrxGateSuiteVerdict, all_passed)),
            ],
        },
    );
    m.insert(
        "srx_modals__ModalBoundsPod_t",
        StructLayout {
            size: size_of::<SrxModalBoundsPod>(),
            offsets: &[
                ("x", offset_of!(SrxModalBoundsPod, x)),
                ("y", offset_of!(SrxModalBoundsPod, y)),
                ("w", offset_of!(SrxModalBoundsPod, w)),
                ("h", offset_of!(SrxModalBoundsPod, h)),
            ],
        },
    );
    m.insert(
        "srx_modals__ShellModalState_t",
        StructLayout {
            size: size_of::<SrxShellModalState>(),
            offsets: &[
                ("width", offset_of!(SrxShellModalState, width)),
                ("height", offset_of!(SrxShellModalState, height)),
                (
                    "active_safety_mask",
                    offset_of!(SrxShellModalState, active_safety_mask),
                ),
                ("palette_open", offset_of!(SrxShellModalState, palette_open)),
                (
                    "lane_b_active",
                    offset_of!(SrxShellModalState, lane_b_active),
                ),
                (
                    "lane_b_hazards_stripped",
                    offset_of!(SrxShellModalState, lane_b_hazards_stripped),
                ),
                (
                    "optical_active",
                    offset_of!(SrxShellModalState, optical_active),
                ),
                (
                    "optical_frames",
                    offset_of!(SrxShellModalState, optical_frames),
                ),
                (
                    "optical_sig_verified",
                    offset_of!(SrxShellModalState, optical_sig_verified),
                ),
                (
                    "optical_airgap_enforced",
                    offset_of!(SrxShellModalState, optical_airgap_enforced),
                ),
                (
                    "receipt_pending",
                    offset_of!(SrxShellModalState, receipt_pending),
                ),
                (
                    "pairing_pending",
                    offset_of!(SrxShellModalState, pairing_pending),
                ),
            ],
        },
    );
    m.insert(
        "srx_posture__DtnSpoolHudPod_t",
        StructLayout {
            size: size_of::<SrxDtnSpoolHudPod>(),
            offsets: &[
                (
                    "queued_bundles",
                    offset_of!(SrxDtnSpoolHudPod, queued_bundles),
                ),
                (
                    "control_bundles",
                    offset_of!(SrxDtnSpoolHudPod, control_bundles),
                ),
                ("bulk_bundles", offset_of!(SrxDtnSpoolHudPod, bulk_bundles)),
                ("tombstones", offset_of!(SrxDtnSpoolHudPod, tombstones)),
                ("transport", offset_of!(SrxDtnSpoolHudPod, transport)),
            ],
        },
    );
    m.insert(
        "srx_posture__PostureState_t",
        StructLayout {
            size: size_of::<SrxPostureState>(),
            offsets: &[
                ("dtn", offset_of!(SrxPostureState, dtn)),
                ("egress_state", offset_of!(SrxPostureState, egress_state)),
                ("radio_active", offset_of!(SrxPostureState, radio_active)),
            ],
        },
    );
    m.insert(
        "srx_posture__PostureBadgeFlags_t",
        StructLayout {
            size: size_of::<SrxPostureBadgeFlags>(),
            offsets: &[
                ("show_airgap", offset_of!(SrxPostureBadgeFlags, show_airgap)),
                (
                    "show_proximity",
                    offset_of!(SrxPostureBadgeFlags, show_proximity),
                ),
                (
                    "show_dtn_hud",
                    offset_of!(SrxPostureBadgeFlags, show_dtn_hud),
                ),
                (
                    "pairing_allowed",
                    offset_of!(SrxPostureBadgeFlags, pairing_allowed),
                ),
            ],
        },
    );
    m.insert(
        "srx_workbench__PaneRectPod_t",
        StructLayout {
            size: size_of::<SrxPaneRectPod>(),
            offsets: &[
                ("x", offset_of!(SrxPaneRectPod, x)),
                ("y", offset_of!(SrxPaneRectPod, y)),
                ("w", offset_of!(SrxPaneRectPod, w)),
                ("h", offset_of!(SrxPaneRectPod, h)),
                ("visible", offset_of!(SrxPaneRectPod, visible)),
            ],
        },
    );
    m.insert(
        "srx_workbench__WorkbenchState_t",
        StructLayout {
            size: size_of::<SrxWorkbenchState>(),
            offsets: &[
                ("buffer_rev", offset_of!(SrxWorkbenchState, buffer_rev)),
                (
                    "frames_painted",
                    offset_of!(SrxWorkbenchState, frames_painted),
                ),
                ("width", offset_of!(SrxWorkbenchState, width)),
                ("height", offset_of!(SrxWorkbenchState, height)),
                ("workspace", offset_of!(SrxWorkbenchState, workspace)),
                ("focused", offset_of!(SrxWorkbenchState, focused)),
                ("dirty_rail", offset_of!(SrxWorkbenchState, dirty_rail)),
                ("dirty_editor", offset_of!(SrxWorkbenchState, dirty_editor)),
                ("dirty_diff", offset_of!(SrxWorkbenchState, dirty_diff)),
                ("dirty_term", offset_of!(SrxWorkbenchState, dirty_term)),
                ("chrome_dirty", offset_of!(SrxWorkbenchState, chrome_dirty)),
                (
                    "overlay_dirty",
                    offset_of!(SrxWorkbenchState, overlay_dirty),
                ),
                ("ime_preedit", offset_of!(SrxWorkbenchState, ime_preedit)),
            ],
        },
    );
    m.insert(
        "srx_workbench__FrameStepOut_t",
        StructLayout {
            size: size_of::<SrxFrameStepOut>(),
            offsets: &[
                ("buffer_rev", offset_of!(SrxFrameStepOut, buffer_rev)),
                ("dirty_panes", offset_of!(SrxFrameStepOut, dirty_panes)),
                (
                    "untouched_panes",
                    offset_of!(SrxFrameStepOut, untouched_panes),
                ),
                ("visible_panes", offset_of!(SrxFrameStepOut, visible_panes)),
                ("painted", offset_of!(SrxFrameStepOut, painted)),
            ],
        },
    );
    m.insert(
        "srx_workbench__SettleOut_t",
        StructLayout {
            size: size_of::<SrxSettleOut>(),
            offsets: &[
                ("frames_painted", offset_of!(SrxSettleOut, frames_painted)),
                ("buffer_rev", offset_of!(SrxSettleOut, buffer_rev)),
                ("ticks_executed", offset_of!(SrxSettleOut, ticks_executed)),
                ("settled", offset_of!(SrxSettleOut, settled)),
            ],
        },
    );
}
