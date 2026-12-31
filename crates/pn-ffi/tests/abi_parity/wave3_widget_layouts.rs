// Wave 3 layouts: widgets, layout, render, and platform packages.

fn wave3_widget_layouts(m: &mut BTreeMap<&'static str, StructLayout>) {
    use pn_ffi::wave3::*;

    // wave3/pn_widgets
    m.insert(
        "srx_arr_u8_512_t",
        StructLayout {
            size: size_of::<SrxArrU8_512>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_arr_u32_32_t",
        StructLayout {
            size: size_of::<SrxArrU32_32>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_arr_i32_32_t",
        StructLayout {
            size: size_of::<SrxArrI32_32>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_arr_u32_129_t",
        StructLayout {
            size: size_of::<SrxArrU32_129>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_diff__DiffSummary_t",
        StructLayout {
            size: size_of::<SrxDiffSummary>(),
            offsets: &[
                ("additions", offset_of!(SrxDiffSummary, additions)),
                ("deletions", offset_of!(SrxDiffSummary, deletions)),
                ("hunks", offset_of!(SrxDiffSummary, hunks)),
                ("context_lines", offset_of!(SrxDiffSummary, context_lines)),
            ],
        },
    );
    m.insert(
        "srx_diff__UnifiedDiff64_t",
        StructLayout {
            size: size_of::<SrxUnifiedDiff64>(),
            offsets: &[
                ("kinds", offset_of!(SrxUnifiedDiff64, kinds)),
                ("sigils", offset_of!(SrxUnifiedDiff64, sigils)),
                ("count", offset_of!(SrxUnifiedDiff64, count)),
                ("summary", offset_of!(SrxUnifiedDiff64, summary)),
            ],
        },
    );
    m.insert(
        "srx_action_list__ActionList32_t",
        StructLayout {
            size: size_of::<SrxActionList32>(),
            offsets: &[
                ("count", offset_of!(SrxActionList32, count)),
                ("focus_idx", offset_of!(SrxActionList32, focus_idx)),
                ("disabled", offset_of!(SrxActionList32, disabled)),
                ("label_lens", offset_of!(SrxActionList32, label_lens)),
                ("detail_lens", offset_of!(SrxActionList32, detail_lens)),
                ("labels", offset_of!(SrxActionList32, labels)),
                ("details", offset_of!(SrxActionList32, details)),
            ],
        },
    );
    m.insert(
        "srx_action_list__ActionFilterOut32_t",
        StructLayout {
            size: size_of::<SrxActionFilterOut32>(),
            offsets: &[
                ("count", offset_of!(SrxActionFilterOut32, count)),
                ("indices", offset_of!(SrxActionFilterOut32, indices)),
            ],
        },
    );
    m.insert(
        "srx_action_list__FoldedBuf64_t",
        StructLayout {
            size: size_of::<SrxFoldedBuf64>(),
            offsets: &[
                ("data", offset_of!(SrxFoldedBuf64, data)),
                ("len", offset_of!(SrxFoldedBuf64, len)),
            ],
        },
    );
    m.insert(
        "srx_input__PointerCapturePod_t",
        StructLayout {
            size: size_of::<SrxPointerCapturePod>(),
            offsets: &[
                ("owner_id", offset_of!(SrxPointerCapturePod, owner_id)),
                (
                    "modal_mount_ms",
                    offset_of!(SrxPointerCapturePod, modal_mount_ms),
                ),
                (
                    "modal_cooldown_until_ms",
                    offset_of!(SrxPointerCapturePod, modal_cooldown_until_ms),
                ),
                (
                    "cooldown_rejections",
                    offset_of!(SrxPointerCapturePod, cooldown_rejections),
                ),
                ("start_x", offset_of!(SrxPointerCapturePod, start_x)),
                ("start_y", offset_of!(SrxPointerCapturePod, start_y)),
                ("has_owner", offset_of!(SrxPointerCapturePod, has_owner)),
                ("button", offset_of!(SrxPointerCapturePod, button)),
                ("dragging", offset_of!(SrxPointerCapturePod, dragging)),
                (
                    "modal_active",
                    offset_of!(SrxPointerCapturePod, modal_active),
                ),
                (
                    "fresh_down_after_cooldown",
                    offset_of!(SrxPointerCapturePod, fresh_down_after_cooldown),
                ),
                ("pad0", offset_of!(SrxPointerCapturePod, pad0)),
                ("pad1", offset_of!(SrxPointerCapturePod, pad1)),
                ("pad2", offset_of!(SrxPointerCapturePod, pad2)),
            ],
        },
    );
    m.insert(
        "srx_input__PointerEndOut_t",
        StructLayout {
            size: size_of::<SrxPointerEndOut>(),
            offsets: &[
                ("owner_id", offset_of!(SrxPointerEndOut, owner_id)),
                ("had_owner", offset_of!(SrxPointerEndOut, had_owner)),
                ("was_dragging", offset_of!(SrxPointerEndOut, was_dragging)),
                ("pad0", offset_of!(SrxPointerEndOut, pad0)),
                ("pad1", offset_of!(SrxPointerEndOut, pad1)),
                ("pad2", offset_of!(SrxPointerEndOut, pad2)),
                ("pad3", offset_of!(SrxPointerEndOut, pad3)),
                ("pad4", offset_of!(SrxPointerEndOut, pad4)),
                ("pad5", offset_of!(SrxPointerEndOut, pad5)),
            ],
        },
    );
    m.insert(
        "srx_split_ratio__SplitRatioPod_t",
        StructLayout {
            size: size_of::<SrxSplitRatioPod>(),
            offsets: &[
                ("ratio_bp", offset_of!(SrxSplitRatioPod, ratio_bp)),
                (
                    "preview_ratio_bp",
                    offset_of!(SrxSplitRatioPod, preview_ratio_bp),
                ),
                ("gap_px", offset_of!(SrxSplitRatioPod, gap_px)),
                ("has_preview", offset_of!(SrxSplitRatioPod, has_preview)),
                ("direction", offset_of!(SrxSplitRatioPod, direction)),
                ("pad0", offset_of!(SrxSplitRatioPod, pad0)),
                ("pad1", offset_of!(SrxSplitRatioPod, pad1)),
            ],
        },
    );
    m.insert(
        "srx_palette__PaletteMatch_t",
        StructLayout {
            size: size_of::<SrxPaletteMatch>(),
            offsets: &[
                ("item_idx", offset_of!(SrxPaletteMatch, item_idx)),
                ("score", offset_of!(SrxPaletteMatch, score)),
                ("matched", offset_of!(SrxPaletteMatch, matched)),
            ],
        },
    );
    m.insert(
        "srx_palette__Palette32_t",
        StructLayout {
            size: size_of::<SrxPalette32>(),
            offsets: &[
                ("item_count", offset_of!(SrxPalette32, item_count)),
                ("labels", offset_of!(SrxPalette32, labels)),
                ("label_lens", offset_of!(SrxPalette32, label_lens)),
                ("match_count", offset_of!(SrxPalette32, match_count)),
                ("match_idx", offset_of!(SrxPalette32, match_idx)),
                ("match_score", offset_of!(SrxPalette32, match_score)),
                ("selected", offset_of!(SrxPalette32, selected)),
                ("max_visible", offset_of!(SrxPalette32, max_visible)),
            ],
        },
    );
    m.insert(
        "srx_viewport__VisibleRange_t",
        StructLayout {
            size: size_of::<SrxVisibleRange>(),
            offsets: &[
                ("start_line", offset_of!(SrxVisibleRange, start_line)),
                ("end_line", offset_of!(SrxVisibleRange, end_line)),
            ],
        },
    );
    m.insert(
        "srx_viewport__ThumbRect_t",
        StructLayout {
            size: size_of::<SrxThumbRect>(),
            offsets: &[
                ("visible", offset_of!(SrxThumbRect, visible)),
                ("bar_x", offset_of!(SrxThumbRect, bar_x)),
                ("thumb_y", offset_of!(SrxThumbRect, thumb_y)),
                ("thumb_h", offset_of!(SrxThumbRect, thumb_h)),
            ],
        },
    );
    m.insert(
        "srx_viewport__VirtualViewport128_t",
        StructLayout {
            size: size_of::<SrxVirtualViewport128>(),
            offsets: &[
                ("line_count", offset_of!(SrxVirtualViewport128, line_count)),
                ("prefix", offset_of!(SrxVirtualViewport128, prefix)),
                (
                    "scroll_y_px",
                    offset_of!(SrxVirtualViewport128, scroll_y_px),
                ),
                (
                    "viewport_h_px",
                    offset_of!(SrxVirtualViewport128, viewport_h_px),
                ),
            ],
        },
    );
    m.insert(
        "srx_arr_u32_128_t",
        StructLayout {
            size: size_of::<SrxArrU32_128>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_arr_u8_128_t",
        StructLayout {
            size: size_of::<SrxArrU8_128>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_safety__SafetyCapsuleState_t",
        StructLayout {
            size: size_of::<SrxSafetyCapsuleState>(),
            offsets: &[
                ("risk_tier", offset_of!(SrxSafetyCapsuleState, risk_tier)),
                ("cvd_safe", offset_of!(SrxSafetyCapsuleState, cvd_safe)),
                ("minimized", offset_of!(SrxSafetyCapsuleState, minimized)),
                (
                    "esc_hint_visible",
                    offset_of!(SrxSafetyCapsuleState, esc_hint_visible),
                ),
                ("sealed", offset_of!(SrxSafetyCapsuleState, sealed)),
                ("bg_lut_idx", offset_of!(SrxSafetyCapsuleState, bg_lut_idx)),
                ("fg_lut_idx", offset_of!(SrxSafetyCapsuleState, fg_lut_idx)),
                (
                    "border_lut_idx",
                    offset_of!(SrxSafetyCapsuleState, border_lut_idx),
                ),
            ],
        },
    );
    m.insert(
        "srx_safety__TvSafeRect_t",
        StructLayout {
            size: size_of::<SrxTvSafeRect>(),
            offsets: &[
                ("x", offset_of!(SrxTvSafeRect, x)),
                ("y", offset_of!(SrxTvSafeRect, y)),
                ("w", offset_of!(SrxTvSafeRect, w)),
                ("h", offset_of!(SrxTvSafeRect, h)),
            ],
        },
    );
    m.insert(
        "srx_editor__EditorPaintStats_t",
        StructLayout {
            size: size_of::<SrxEditorPaintStats>(),
            offsets: &[
                (
                    "visible_lines",
                    offset_of!(SrxEditorPaintStats, visible_lines),
                ),
                (
                    "glyph_slab_lines",
                    offset_of!(SrxEditorPaintStats, glyph_slab_lines),
                ),
                (
                    "shaped_run_lines",
                    offset_of!(SrxEditorPaintStats, shaped_run_lines),
                ),
                (
                    "ime_underline_emitted",
                    offset_of!(SrxEditorPaintStats, ime_underline_emitted),
                ),
            ],
        },
    );
    m.insert(
        "srx_editor__CodeEditor128_t",
        StructLayout {
            size: size_of::<SrxCodeEditor128>(),
            offsets: &[
                ("line_count", offset_of!(SrxCodeEditor128, line_count)),
                (
                    "line_height_px",
                    offset_of!(SrxCodeEditor128, line_height_px),
                ),
                ("viewport_h_px", offset_of!(SrxCodeEditor128, viewport_h_px)),
                ("scroll_y_px", offset_of!(SrxCodeEditor128, scroll_y_px)),
                ("caret_line", offset_of!(SrxCodeEditor128, caret_line)),
                ("caret_col", offset_of!(SrxCodeEditor128, caret_col)),
                ("has_selection", offset_of!(SrxCodeEditor128, has_selection)),
                ("sel_line", offset_of!(SrxCodeEditor128, sel_line)),
                ("sel_col", offset_of!(SrxCodeEditor128, sel_col)),
                (
                    "ime_preedit_active",
                    offset_of!(SrxCodeEditor128, ime_preedit_active),
                ),
                ("buffer_rev", offset_of!(SrxCodeEditor128, buffer_rev)),
                ("line_lens", offset_of!(SrxCodeEditor128, line_lens)),
                ("is_complex", offset_of!(SrxCodeEditor128, is_complex)),
            ],
        },
    );
    // wave3/pn_layout
    m.insert(
        "srx_arr_i32_8_t",
        StructLayout {
            size: size_of::<SrxArrI32_8>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_arr_u32_8_t",
        StructLayout {
            size: size_of::<SrxArrU32_8>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_arr_u8_256_t",
        StructLayout {
            size: size_of::<SrxArrU8_256>(),
            offsets: &[],
        },
    );
    m.insert(
        "srx_flex__SplitRect_t",
        StructLayout {
            size: size_of::<SrxSplitRect>(),
            offsets: &[
                ("x", offset_of!(SrxSplitRect, x)),
                ("y", offset_of!(SrxSplitRect, y)),
                ("width", offset_of!(SrxSplitRect, width)),
                ("height", offset_of!(SrxSplitRect, height)),
            ],
        },
    );
    m.insert(
        "srx_flex__SplitOut8_t",
        StructLayout {
            size: size_of::<SrxSplitOut8>(),
            offsets: &[
                ("count", offset_of!(SrxSplitOut8, count)),
                ("x", offset_of!(SrxSplitOut8, x)),
                ("y", offset_of!(SrxSplitOut8, y)),
                ("width", offset_of!(SrxSplitOut8, width)),
                ("height", offset_of!(SrxSplitOut8, height)),
            ],
        },
    );
    m.insert(
        "srx_heights__HeightIndex128_t",
        StructLayout {
            size: size_of::<SrxHeightIndex128>(),
            offsets: &[
                ("line_count", offset_of!(SrxHeightIndex128, line_count)),
                ("prefix", offset_of!(SrxHeightIndex128, prefix)),
            ],
        },
    );
    m.insert(
        "srx_heights__HeightOffset_t",
        StructLayout {
            size: size_of::<SrxHeightOffset>(),
            offsets: &[
                ("found", offset_of!(SrxHeightOffset, found)),
                ("offset", offset_of!(SrxHeightOffset, offset)),
            ],
        },
    );
    m.insert(
        "srx_heights__LineAtYResult_t",
        StructLayout {
            size: size_of::<SrxLineAtYResult>(),
            offsets: &[
                ("found", offset_of!(SrxLineAtYResult, found)),
                ("line_idx", offset_of!(SrxLineAtYResult, line_idx)),
                (
                    "offset_in_line",
                    offset_of!(SrxLineAtYResult, offset_in_line),
                ),
            ],
        },
    );
    m.insert(
        "srx_heights__LineRange_t",
        StructLayout {
            size: size_of::<SrxLineRange>(),
            offsets: &[
                ("start", offset_of!(SrxLineRange, start)),
                ("end", offset_of!(SrxLineRange, end)),
            ],
        },
    );
    m.insert(
        "srx_text__Utf8Line256_t",
        StructLayout {
            size: size_of::<SrxUtf8Line256>(),
            offsets: &[
                ("bytes", offset_of!(SrxUtf8Line256, bytes)),
                ("len", offset_of!(SrxUtf8Line256, len)),
            ],
        },
    );
    m.insert(
        "srx_text__Utf8Step_t",
        StructLayout {
            size: size_of::<SrxUtf8Step>(),
            offsets: &[
                ("codepoint", offset_of!(SrxUtf8Step, codepoint)),
                ("byte_len", offset_of!(SrxUtf8Step, byte_len)),
                ("valid", offset_of!(SrxUtf8Step, valid)),
            ],
        },
    );
    m.insert(
        "srx_text__OffsetResult_t",
        StructLayout {
            size: size_of::<SrxOffsetResult>(),
            offsets: &[
                ("found", offset_of!(SrxOffsetResult, found)),
                ("offset", offset_of!(SrxOffsetResult, offset)),
            ],
        },
    );
    m.insert(
        "srx_text__WrapSpans32_t",
        StructLayout {
            size: size_of::<SrxWrapSpans32>(),
            offsets: &[
                ("count", offset_of!(SrxWrapSpans32, count)),
                ("starts", offset_of!(SrxWrapSpans32, starts)),
                ("ends", offset_of!(SrxWrapSpans32, ends)),
            ],
        },
    );
    // wave3/pn_render
    m.insert(
        "srx_pacer__DeadlineResult_t",
        StructLayout {
            size: size_of::<SrxDeadlineResult>(),
            offsets: &[
                ("has_deadline", offset_of!(SrxDeadlineResult, has_deadline)),
                ("deadline_us", offset_of!(SrxDeadlineResult, deadline_us)),
            ],
        },
    );
    m.insert(
        "srx_pacer__FramePacerState_t",
        StructLayout {
            size: size_of::<SrxFramePacerState>(),
            offsets: &[
                ("mode", offset_of!(SrxFramePacerState, mode)),
                (
                    "has_last_present",
                    offset_of!(SrxFramePacerState, has_last_present),
                ),
                (
                    "last_present_us",
                    offset_of!(SrxFramePacerState, last_present_us),
                ),
            ],
        },
    );
    m.insert(
        "srx_failover__WebGpuFailoverState_t",
        StructLayout {
            size: size_of::<SrxWebGpuFailoverState>(),
            offsets: &[
                ("backend", offset_of!(SrxWebGpuFailoverState, backend)),
                ("losses", offset_of!(SrxWebGpuFailoverState, losses)),
                (
                    "atlas_rebuilds",
                    offset_of!(SrxWebGpuFailoverState, atlas_rebuilds),
                ),
                (
                    "fallback_reason",
                    offset_of!(SrxWebGpuFailoverState, fallback_reason),
                ),
                (
                    "has_failover_ms",
                    offset_of!(SrxWebGpuFailoverState, has_failover_ms),
                ),
                (
                    "last_failover_ms",
                    offset_of!(SrxWebGpuFailoverState, last_failover_ms),
                ),
                (
                    "session_intact",
                    offset_of!(SrxWebGpuFailoverState, session_intact),
                ),
                (
                    "over_budget",
                    offset_of!(SrxWebGpuFailoverState, over_budget),
                ),
            ],
        },
    );
    m.insert(
        "srx_cache__TileCache32_t",
        StructLayout {
            size: size_of::<SrxTileCache32>(),
            offsets: &[
                ("max_tiles", offset_of!(SrxTileCache32, max_tiles)),
                ("max_bytes", offset_of!(SrxTileCache32, max_bytes)),
                ("count", offset_of!(SrxTileCache32, count)),
                ("used_bytes", offset_of!(SrxTileCache32, used_bytes)),
                ("hits", offset_of!(SrxTileCache32, hits)),
                ("misses", offset_of!(SrxTileCache32, misses)),
                ("evictions", offset_of!(SrxTileCache32, evictions)),
                ("hashes", offset_of!(SrxTileCache32, hashes)),
                ("sizes", offset_of!(SrxTileCache32, sizes)),
            ],
        },
    );
    m.insert(
        "srx_sdf__SdfRectPod_t",
        StructLayout {
            size: size_of::<SrxSdfRectPod>(),
            offsets: &[
                ("x", offset_of!(SrxSdfRectPod, x)),
                ("y", offset_of!(SrxSdfRectPod, y)),
                ("width", offset_of!(SrxSdfRectPod, width)),
                ("height", offset_of!(SrxSdfRectPod, height)),
            ],
        },
    );
    m.insert(
        "srx_sdf__SdfInsetOut_t",
        StructLayout {
            size: size_of::<SrxSdfInsetOut>(),
            offsets: &[
                ("x", offset_of!(SrxSdfInsetOut, x)),
                ("y", offset_of!(SrxSdfInsetOut, y)),
                ("width", offset_of!(SrxSdfInsetOut, width)),
                ("height", offset_of!(SrxSdfInsetOut, height)),
                ("valid", offset_of!(SrxSdfInsetOut, valid)),
                ("pad0", offset_of!(SrxSdfInsetOut, pad0)),
                ("pad1", offset_of!(SrxSdfInsetOut, pad1)),
                ("pad2", offset_of!(SrxSdfInsetOut, pad2)),
            ],
        },
    );
    m.insert(
        "srx_sdf__SdfBlendOut_t",
        StructLayout {
            size: size_of::<SrxSdfBlendOut>(),
            offsets: &[
                ("painted", offset_of!(SrxSdfBlendOut, painted)),
                ("r", offset_of!(SrxSdfBlendOut, r)),
                ("g", offset_of!(SrxSdfBlendOut, g)),
                ("b", offset_of!(SrxSdfBlendOut, b)),
                ("a", offset_of!(SrxSdfBlendOut, a)),
                ("pad0", offset_of!(SrxSdfBlendOut, pad0)),
                ("pad1", offset_of!(SrxSdfBlendOut, pad1)),
                ("pad2", offset_of!(SrxSdfBlendOut, pad2)),
            ],
        },
    );
    m.insert(
        "srx_sdf__SdfU128Pair_t",
        StructLayout {
            size: size_of::<SrxSdfU128Pair>(),
            offsets: &[
                ("sn_f_hi", offset_of!(SrxSdfU128Pair, sn_f_hi)),
                ("sn_f_lo", offset_of!(SrxSdfU128Pair, sn_f_lo)),
            ],
        },
    );
    // wave3/pn_platform
    m.insert(
        "srx_arr_u64_16_t",
        StructLayout {
            size: size_of::<SrxArrU64_16>(),
            offsets: &[("data", offset_of!(SrxArrU64_16, data))],
        },
    );
    m.insert(
        "srx_clipboard__ClipBuf256_t",
        StructLayout {
            size: size_of::<SrxClipBuf256>(),
            offsets: &[
                ("len", offset_of!(SrxClipBuf256, len)),
                ("bytes", offset_of!(SrxClipBuf256, bytes)),
            ],
        },
    );
    m.insert(
        "srx_clipboard__ClipTextResult_t",
        StructLayout {
            size: size_of::<SrxClipTextResult>(),
            offsets: &[
                ("status", offset_of!(SrxClipTextResult, status)),
                ("out", offset_of!(SrxClipTextResult, out)),
            ],
        },
    );
    m.insert(
        "srx_keymap__KeyChordPod_t",
        StructLayout {
            size: size_of::<SrxKeyChordPod>(),
            offsets: &[
                ("key_code", offset_of!(SrxKeyChordPod, key_code)),
                ("ctrl", offset_of!(SrxKeyChordPod, ctrl)),
                ("alt", offset_of!(SrxKeyChordPod, alt)),
                ("shift", offset_of!(SrxKeyChordPod, shift)),
                ("meta", offset_of!(SrxKeyChordPod, meta)),
            ],
        },
    );
    m.insert(
        "srx_keymap__KeymapTable32_t",
        StructLayout {
            size: size_of::<SrxKeymapTable32>(),
            offsets: &[
                ("count", offset_of!(SrxKeymapTable32, count)),
                ("contexts", offset_of!(SrxKeymapTable32, contexts)),
                ("key_codes", offset_of!(SrxKeymapTable32, key_codes)),
                ("mods", offset_of!(SrxKeymapTable32, mods)),
                ("actions", offset_of!(SrxKeymapTable32, actions)),
            ],
        },
    );
    m.insert(
        "srx_recovery__HostCapsPod_t",
        StructLayout {
            size: size_of::<SrxHostCapsPod>(),
            offsets: &[
                ("has_display", offset_of!(SrxHostCapsPod, has_display)),
                ("has_tty", offset_of!(SrxHostCapsPod, has_tty)),
                (
                    "software_fallback_ok",
                    offset_of!(SrxHostCapsPod, software_fallback_ok),
                ),
                ("is_windows", offset_of!(SrxHostCapsPod, is_windows)),
            ],
        },
    );
    m.insert(
        "srx_recovery__RecoveryStepOut_t",
        StructLayout {
            size: size_of::<SrxRecoveryStepOut>(),
            offsets: &[
                ("outcome", offset_of!(SrxRecoveryStepOut, outcome)),
                (
                    "active_backend",
                    offset_of!(SrxRecoveryStepOut, active_backend),
                ),
                ("exit_code", offset_of!(SrxRecoveryStepOut, exit_code)),
                (
                    "recent_resets",
                    offset_of!(SrxRecoveryStepOut, recent_resets),
                ),
                ("wal_flushes", offset_of!(SrxRecoveryStepOut, wal_flushes)),
            ],
        },
    );
    m.insert(
        "srx_recovery__GpuRecovery16_t",
        StructLayout {
            size: size_of::<SrxGpuRecovery16>(),
            offsets: &[
                (
                    "active_backend",
                    offset_of!(SrxGpuRecovery16, active_backend),
                ),
                ("wal_flushes", offset_of!(SrxGpuRecovery16, wal_flushes)),
                ("reset_count", offset_of!(SrxGpuRecovery16, reset_count)),
                ("timestamps", offset_of!(SrxGpuRecovery16, timestamps)),
            ],
        },
    );
    m.insert(
        "srx_shm__ShmPayload64_t",
        StructLayout {
            size: size_of::<SrxShmPayload64>(),
            offsets: &[
                ("len", offset_of!(SrxShmPayload64, len)),
                ("bytes", offset_of!(SrxShmPayload64, bytes)),
            ],
        },
    );
    m.insert(
        "srx_shm__ShmFrameHeader_t",
        StructLayout {
            size: size_of::<SrxShmFrameHeader>(),
            offsets: &[
                ("magic", offset_of!(SrxShmFrameHeader, magic)),
                ("version", offset_of!(SrxShmFrameHeader, version)),
                ("generation", offset_of!(SrxShmFrameHeader, generation)),
                ("cols", offset_of!(SrxShmFrameHeader, cols)),
                ("rows", offset_of!(SrxShmFrameHeader, rows)),
                ("payload_len", offset_of!(SrxShmFrameHeader, payload_len)),
                ("fnv1a64", offset_of!(SrxShmFrameHeader, fnv1a64)),
            ],
        },
    );
    m.insert(
        "srx_shm__ShmReaderState_t",
        StructLayout {
            size: size_of::<SrxShmReaderState>(),
            offsets: &[
                ("has_good", offset_of!(SrxShmReaderState, has_good)),
                (
                    "last_generation",
                    offset_of!(SrxShmReaderState, last_generation),
                ),
                ("last_fnv1a64", offset_of!(SrxShmReaderState, last_fnv1a64)),
                (
                    "dropped_stale_frames",
                    offset_of!(SrxShmReaderState, dropped_stale_frames),
                ),
                ("attempt", offset_of!(SrxShmReaderState, attempt)),
            ],
        },
    );
}
