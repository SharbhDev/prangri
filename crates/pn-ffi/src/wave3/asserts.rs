//! Compile-time `size_of` and `offset_of` assertions for all Wave 3 mirrors.

use ::core::mem::{offset_of, size_of};

use super::*;

const _: () = {
    // Array wrappers
    assert!(size_of::<SrxArrU8_4096>() == 4096);
    assert!(size_of::<SrxArrU32_64>() == 256);
    assert!(size_of::<SrxArrU8_64>() == 64);
    assert!(size_of::<SrxArrU32_256>() == 1024);
    assert!(size_of::<SrxArrU64_32>() == 256);
    assert!(size_of::<SrxArrU8_32>() == 32);
    assert!(size_of::<SrxArrU64_64>() == 512);
    assert!(size_of::<SrxArrU32_16>() == 64);
    assert!(size_of::<SrxArrU8_16>() == 16);
    assert!(size_of::<SrxArrU8_512>() == 512);
    assert!(size_of::<SrxArrU32_32>() == 128);
    assert!(size_of::<SrxArrI32_32>() == 128);
    assert!(size_of::<SrxArrU32_129>() == 516);
    assert!(size_of::<SrxArrI32_8>() == 32);
    assert!(size_of::<SrxArrU32_8>() == 32);
    assert!(size_of::<SrxArrU8_256>() == 256);

    // wave3/pn_seam
    assert!(size_of::<SrxFrameSlab4096>() == 4116);
    assert!(offset_of!(SrxFrameSlab4096, buf) == 20);
    assert!(size_of::<SrxFrameSlice>() == 16);
    assert!(size_of::<SrxObserverTable64>() == 592);
    assert!(offset_of!(SrxObserverTable64, panes) == 16);
    assert!(offset_of!(SrxObserverTable64, gens) == 272);
    assert!(offset_of!(SrxObserverTable64, live) == 528);
    assert!(size_of::<SrxIntentItem>() == 8);
    assert!(size_of::<SrxIntentRing256>() == 2096);
    assert!(offset_of!(SrxIntentRing256, total_pushed) == 2064);
    assert!(size_of::<SrxResFrameSliceArenaErr>() == 24);
    assert!(size_of::<SrxResU32ArenaErr>() == 16);
    assert!(size_of::<SrxResU8ArenaErr>() == 16);
    assert!(size_of::<SrxResHandleU64EpochErr>() == 16);
    assert!(size_of::<SrxResU32IntentErr>() == 16);
    assert!(size_of::<SrxResIntentItemIntentErr>() == 16);

    // wave3/pn_core
    assert!(size_of::<SrxOverlayStack32>() == 1104);
    assert!(offset_of!(SrxOverlayStack32, next_order) == 584);
    assert!(offset_of!(SrxOverlayStack32, xs) == 592);
    assert!(offset_of!(SrxOverlayStack32, ys) == 720);
    assert!(offset_of!(SrxOverlayStack32, ws) == 848);
    assert!(offset_of!(SrxOverlayStack32, hs) == 976);
    assert!(size_of::<SrxSignalGraph64>() == 1864);
    assert!(offset_of!(SrxSignalGraph64, live_count) == 1856);
    assert!(size_of::<SrxTvGrid16>() == 224);
    assert!(offset_of!(SrxTvGrid16, occ) == 160);
    assert!(size_of::<SrxResU32OverlayErr>() == 16);
    assert!(size_of::<SrxResU64OverlayErr>() == 16);
    assert!(size_of::<SrxResU32SignalErr>() == 16);
    assert!(size_of::<SrxResU64SignalErr>() == 16);
    assert!(size_of::<SrxResTvGrid16TvErr>() == 232);
    assert!(size_of::<SrxResU32TvErr>() == 16);
    assert!(size_of::<SrxThemePackHeaderOut>() == 24);
    assert!(offset_of!(SrxThemePackHeaderOut, payload_len) == 8);
    assert!(offset_of!(SrxThemePackHeaderOut, version) == 12);
    assert!(offset_of!(SrxThemePackHeaderOut, err_code) == 16);
    assert!(offset_of!(SrxThemePackHeaderOut, polarity) == 17);

    // wave3/pn_widgets
    assert!(size_of::<SrxDiffSummary>() == 16);
    assert!(size_of::<SrxUnifiedDiff64>() == 148);
    assert!(offset_of!(SrxUnifiedDiff64, summary) == 132);
    assert!(size_of::<SrxPaletteMatch>() == 12);
    assert!(size_of::<SrxPalette32>() == 816);
    assert!(offset_of!(SrxPalette32, match_idx) == 552);
    assert!(offset_of!(SrxPalette32, max_visible) == 812);
    assert!(size_of::<SrxVisibleRange>() == 8);
    assert!(size_of::<SrxThumbRect>() == 16);
    assert!(size_of::<SrxVirtualViewport128>() == 528);
    assert!(offset_of!(SrxVirtualViewport128, scroll_y_px) == 520);
    assert!(size_of::<SrxArrU32_128>() == 512);
    assert!(size_of::<SrxArrU8_128>() == 128);
    assert!(size_of::<SrxSafetyCapsuleState>() == 12);
    assert!(offset_of!(SrxSafetyCapsuleState, border_lut_idx) == 10);
    assert!(size_of::<SrxTvSafeRect>() == 16);
    assert!(size_of::<SrxEditorPaintStats>() == 16);
    assert!(offset_of!(SrxEditorPaintStats, ime_underline_emitted) == 12);
    assert!(size_of::<SrxCodeEditor128>() == 688);
    assert!(offset_of!(SrxCodeEditor128, buffer_rev) == 40);
    assert!(offset_of!(SrxCodeEditor128, line_lens) == 48);
    assert!(offset_of!(SrxCodeEditor128, is_complex) == 560);
    assert!(size_of::<SrxPointerCapturePod>() == 48);
    assert!(offset_of!(SrxPointerCapturePod, start_x) == 32);
    assert!(offset_of!(SrxPointerCapturePod, has_owner) == 40);
    assert!(offset_of!(SrxPointerCapturePod, pad2) == 47);
    assert!(size_of::<SrxPointerEndOut>() == 16);
    assert!(offset_of!(SrxPointerEndOut, had_owner) == 8);
    assert!(offset_of!(SrxPointerEndOut, pad5) == 15);
    assert!(size_of::<SrxSplitRatioPod>() == 16);
    assert!(offset_of!(SrxSplitRatioPod, has_preview) == 12);
    assert!(offset_of!(SrxSplitRatioPod, pad1) == 15);

    // wave3/pn_layout
    assert!(size_of::<SrxSplitRect>() == 16);
    assert!(size_of::<SrxSplitOut8>() == 132);
    assert!(offset_of!(SrxSplitOut8, width) == 68);
    assert!(size_of::<SrxHeightIndex128>() == 520);
    assert!(size_of::<SrxHeightOffset>() == 8);
    assert!(size_of::<SrxLineAtYResult>() == 12);
    assert!(size_of::<SrxLineRange>() == 8);
    assert!(size_of::<SrxUtf8Line256>() == 260);
    assert!(offset_of!(SrxUtf8Line256, len) == 256);
    assert!(size_of::<SrxUtf8Step>() == 12);
    assert!(size_of::<SrxOffsetResult>() == 8);
    assert!(size_of::<SrxWrapSpans32>() == 260);
    assert!(offset_of!(SrxWrapSpans32, ends) == 132);

    // wave3/pn_render
    assert!(size_of::<SrxDeadlineResult>() == 16);
    assert!(offset_of!(SrxDeadlineResult, deadline_us) == 8);
    assert!(size_of::<SrxFramePacerState>() == 16);
    assert!(offset_of!(SrxFramePacerState, last_present_us) == 8);
    assert!(size_of::<SrxWebGpuFailoverState>() == 32);
    assert!(offset_of!(SrxWebGpuFailoverState, last_failover_ms) == 16);
    assert!(offset_of!(SrxWebGpuFailoverState, session_intact) == 24);
    assert!(offset_of!(SrxWebGpuFailoverState, over_budget) == 25);
    assert!(size_of::<SrxTileCache32>() == 424);
    assert!(offset_of!(SrxTileCache32, hashes) == 40);
    assert!(offset_of!(SrxTileCache32, sizes) == 296);
    assert!(size_of::<SrxSdfRectPod>() == 16);
    assert!(offset_of!(SrxSdfRectPod, height) == 12);
    assert!(size_of::<SrxSdfInsetOut>() == 20);
    assert!(offset_of!(SrxSdfInsetOut, valid) == 16);
    assert!(size_of::<SrxSdfBlendOut>() == 8);
    assert!(offset_of!(SrxSdfBlendOut, a) == 4);
    assert!(size_of::<SrxSdfU128Pair>() == 16);
    assert!(offset_of!(SrxSdfU128Pair, sn_f_lo) == 8);
    assert!(size_of::<SrxGlyphPageShelf>() == 24);
    assert!(offset_of!(SrxGlyphPageShelf, pad0) == 20);
    assert!(size_of::<SrxGlyphShelfAllocOut>() == 8);
    assert!(offset_of!(SrxGlyphShelfAllocOut, ok) == 4);
    assert!(size_of::<SrxGlyphAtlasPlanOut>() == 16);
    assert!(offset_of!(SrxGlyphAtlasPlanOut, expected_bytes) == 12);
    assert!(size_of::<SrxGlyphAtlasState>() == 120);
    assert!(offset_of!(SrxGlyphAtlasState, page1) == 24);
    assert!(offset_of!(SrxGlyphAtlasState, epoch) == 96);
    assert!(offset_of!(SrxGlyphAtlasState, max_pages) == 112);
    assert!(offset_of!(SrxGlyphAtlasState, pad3) == 116);
    assert!(size_of::<SrxOpticalScissorOut>() == 20);
    assert!(offset_of!(SrxOpticalScissorOut, valid) == 16);
    assert!(size_of::<SrxOpticalFootprintOut>() == 32);
    assert!(offset_of!(SrxOpticalFootprintOut, ok) == 24);
    assert!(size_of::<SrxOpticalPipelineState>() == 120);
    assert!(offset_of!(SrxOpticalPipelineState, reclaim_count) == 72);
    assert!(offset_of!(SrxOpticalPipelineState, phase_b_enabled) == 108);
    assert!(offset_of!(SrxOpticalPipelineState, pad2) == 116);
    assert!(size_of::<SrxOpticalPassPlanOut>() == 56);
    assert!(offset_of!(SrxOpticalPassPlanOut, outcome) == 48);
    assert!(offset_of!(SrxOpticalPassPlanOut, apca_lc) == 53);

    // wave3/pn_platform
    assert!(size_of::<SrxArrU64_16>() == 128);
    assert!(size_of::<SrxClipBuf256>() == 260);
    assert!(size_of::<SrxClipTextResult>() == 264);
    assert!(offset_of!(SrxClipTextResult, out) == 4);
    assert!(size_of::<SrxKeyChordPod>() == 8);
    assert!(size_of::<SrxKeymapTable32>() == 228);
    assert!(offset_of!(SrxKeymapTable32, key_codes) == 36);
    assert!(offset_of!(SrxKeymapTable32, mods) == 164);
    assert!(offset_of!(SrxKeymapTable32, actions) == 196);
    assert!(size_of::<SrxHostCapsPod>() == 4);
    assert!(size_of::<SrxRecoveryStepOut>() == 24);
    assert!(offset_of!(SrxRecoveryStepOut, wal_flushes) == 16);
    assert!(size_of::<SrxGpuRecovery16>() == 152);
    assert!(offset_of!(SrxGpuRecovery16, wal_flushes) == 8);
    assert!(offset_of!(SrxGpuRecovery16, timestamps) == 24);
    assert!(size_of::<SrxShmPayload64>() == 68);
    assert!(size_of::<SrxShmFrameHeader>() == 32);
    assert!(offset_of!(SrxShmFrameHeader, generation) == 8);
    assert!(offset_of!(SrxShmFrameHeader, fnv1a64) == 24);
    assert!(size_of::<SrxShmReaderState>() == 40);
    assert!(offset_of!(SrxShmReaderState, dropped_stale_frames) == 24);
    assert!(offset_of!(SrxShmReaderState, attempt) == 32);

    // wave3/pn_diff
    assert!(size_of::<SrxPixelDiffAcc>() == 72);
    assert!(offset_of!(SrxPixelDiffAcc, width) == 32);
    assert!(offset_of!(SrxPixelDiffAcc, max_channel_delta) == 64);
    assert!(offset_of!(SrxPixelDiffAcc, max_delta_obs) == 65);
    assert!(size_of::<SrxPixelDiffReportPod>() == 72);
    assert!(offset_of!(SrxPixelDiffReportPod, bbox_x) == 48);
    assert!(offset_of!(SrxPixelDiffReportPod, max_channel_delta_observed) == 64);
    assert!(offset_of!(SrxPixelDiffReportPod, has_bbox) == 65);
    assert!(offset_of!(SrxPixelDiffReportPod, passed) == 66);
    assert!(size_of::<SrxPpmBuf256>() == 260);
    assert!(offset_of!(SrxPpmBuf256, bytes) == 4);
    assert!(size_of::<SrxPpmHeaderOut>() == 40);
    assert!(offset_of!(SrxPpmHeaderOut, status) == 32);
    assert!(size_of::<SrxTokenParseOut>() == 12);
    assert!(offset_of!(SrxTokenParseOut, ok) == 8);
    assert!(size_of::<SrxSwatchColorsPod>() == 24);
    assert!(offset_of!(SrxSwatchColorsPod, accent) == 20);
    assert!(size_of::<SrxSafetyCardColorsPod>() == 12);
    assert!(offset_of!(SrxSafetyCardColorsPod, border) == 8);
    assert!(size_of::<SrxSwatchRectOp>() == 24);
    assert!(offset_of!(SrxSwatchRectOp, radius_px) == 20);
    assert!(offset_of!(SrxSwatchRectOp, band) == 22);
    assert!(offset_of!(SrxSwatchRectOp, valid) == 23);

    // wave3/pn_web
    assert!(size_of::<SrxCameraGuard32>() == 280);
    assert!(offset_of!(SrxCameraGuard32, stopped_tracks) == 8);
    assert!(offset_of!(SrxCameraGuard32, explicit_user_click) == 16);
    assert!(offset_of!(SrxCameraGuard32, tracks) == 24);
    assert!(size_of::<SrxDomBridge256>() == 296);
    assert!(offset_of!(SrxDomBridge256, caret_x_px) == 4);
    assert!(offset_of!(SrxDomBridge256, aria_seq) == 24);
    assert!(offset_of!(SrxDomBridge256, buf) == 40);
    assert!(size_of::<SrxFindStats>() == 16);
    assert!(offset_of!(SrxFindStats, found) == 12);

    // wave3/pn_sbc
    assert!(size_of::<SrxC8Palette256>() == 1028);
    assert!(offset_of!(SrxC8Palette256, entries) == 4);
    assert!(size_of::<SrxRgb8Pod>() == 4);
    assert!(size_of::<SrxPaletteSlotOut>() == 2);
    assert!(size_of::<SrxG14SamplePod>() == 32);
    assert!(offset_of!(SrxG14SamplePod, busy_write_rejects) == 24);
    assert!(size_of::<SrxG14VerdictPod>() == 5);
    assert!(size_of::<SrxSbcSwapState>() == 12);
    assert!(offset_of!(SrxSbcSwapState, slot1_busy) == 10);
    assert!(size_of::<SrxDirtyGrid64>() == 1168);
    assert!(offset_of!(SrxDirtyGrid64, cur_dirty) == 1040);
    assert!(offset_of!(SrxDirtyGrid64, prev_dirty) == 1104);
    assert!(size_of::<SrxGridDamageRect>() == 20);
    assert!(offset_of!(SrxGridDamageRect, valid) == 16);
    assert!(size_of::<SrxFocusRing8>() == 40);
    assert!(offset_of!(SrxFocusRing8, panes) == 8);
    assert!(size_of::<SrxAnsiBuf64>() == 68);
    assert!(size_of::<SrxAnsiKeyList32>() == 164);
    assert!(offset_of!(SrxAnsiKeyList32, kinds) == 132);

    // wave3/pn_shell
    assert!(size_of::<SrxGateSuiteState>() == 16);
    assert!(size_of::<SrxGateSuiteVerdict>() == 16);
    assert!(offset_of!(SrxGateSuiteVerdict, all_passed) == 14);
    assert!(size_of::<SrxModalBoundsPod>() == 16);
    assert!(size_of::<SrxShellModalState>() == 20);
    assert!(offset_of!(SrxShellModalState, pairing_pending) == 17);
    assert!(size_of::<SrxDtnSpoolHudPod>() == 20);
    assert!(offset_of!(SrxDtnSpoolHudPod, transport) == 16);
    assert!(size_of::<SrxPostureState>() == 24);
    assert!(offset_of!(SrxPostureState, radio_active) == 21);
    assert!(size_of::<SrxPostureBadgeFlags>() == 4);
    assert!(size_of::<SrxPaneRectPod>() == 20);
    assert!(offset_of!(SrxPaneRectPod, visible) == 16);
    assert!(size_of::<SrxWorkbenchState>() == 40);
    assert!(offset_of!(SrxWorkbenchState, ime_preedit) == 32);
    assert!(size_of::<SrxFrameStepOut>() == 24);
    assert!(offset_of!(SrxFrameStepOut, painted) == 20);
    assert!(size_of::<SrxSettleOut>() == 24);
    assert!(offset_of!(SrxSettleOut, frames_painted) == 0);
    assert!(offset_of!(SrxSettleOut, buffer_rev) == 8);
    assert!(offset_of!(SrxSettleOut, ticks_executed) == 16);
    assert!(offset_of!(SrxSettleOut, settled) == 20);
    assert!(size_of::<SrxVramHeadroomPod>() == 24);
    assert!(offset_of!(SrxVramHeadroomPod, has_budget) == 0);
    assert!(offset_of!(SrxVramHeadroomPod, has_usage) == 1);
    assert!(offset_of!(SrxVramHeadroomPod, budget_bytes) == 8);
    assert!(offset_of!(SrxVramHeadroomPod, usage_bytes) == 16);
};
