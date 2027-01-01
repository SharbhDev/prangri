use super::*;

#[allow(unsafe_code)]
unsafe extern "C" {
    // wave3/pn_core
    fn sn_overlay__overlay_stack_new() -> SrxOverlayStack32;
    fn sn_overlay__overlay_push(
        s: *mut SrxOverlayStack32,
        id: u64,
        layer: u8,
        traps_focus: u8,
    ) -> SrxResU32OverlayErr;
    #[allow(clippy::too_many_arguments)]
    fn sn_overlay__overlay_push_rect(
        s: *mut SrxOverlayStack32,
        id: u64,
        layer: u8,
        traps_focus: u8,
        x: i32,
        y: i32,
        w: u32,
        h: u32,
    ) -> SrxResU32OverlayErr;
    fn sn_overlay__overlay_mount_generation(s: *const SrxOverlayStack32, id: u64) -> u64;
    fn sn_overlay__overlay_dismiss(s: *mut SrxOverlayStack32, id: u64) -> SrxResU32OverlayErr;
    fn sn_overlay__overlay_resolve_safety_modal(
        s: *mut SrxOverlayStack32,
        id: u64,
    ) -> SrxResU32OverlayErr;
    fn sn_overlay__overlay_pop_protected(s: *mut SrxOverlayStack32) -> SrxResU64OverlayErr;
    fn sn_overlay__overlay_set_minimized(s: *mut SrxOverlayStack32, id: u64, minimized: u8) -> u8;
    fn sn_overlay__overlay_is_minimized(s: *const SrxOverlayStack32, id: u64) -> u8;
    fn sn_overlay__overlay_restore_minimized_safety_modal(
        s: *mut SrxOverlayStack32,
    ) -> SrxResU64OverlayErr;
    fn sn_overlay__overlay_is_webview_occluded(s: *const SrxOverlayStack32) -> u8;
    fn sn_overlay__overlay_active_focus_owner(s: *const SrxOverlayStack32) -> SrxResU64OverlayErr;

    fn sn_signals__signal_graph_new() -> SrxSignalGraph64;
    fn sn_signals__signal_live_for_owner(g: *const SrxSignalGraph64, owner: u32) -> u32;
    fn sn_signals__signal_create(
        g: *mut SrxSignalGraph64,
        owner: u32,
        initial: u64,
    ) -> SrxResU32SignalErr;
    fn sn_signals__signal_get(g: *const SrxSignalGraph64, id: u32) -> SrxResU64SignalErr;
    fn sn_signals__signal_add_dep(
        g: *mut SrxSignalGraph64,
        derived: u32,
        dep: u32,
    ) -> SrxResU32SignalErr;
    fn sn_signals__signal_set(g: *mut SrxSignalGraph64, id: u32, value: u64) -> SrxResU64SignalErr;
    fn sn_signals__signal_dispose_owner(g: *mut SrxSignalGraph64, owner: u32) -> u32;

    fn sn_tv__tv_grid_new(cols: u8, rows: u8) -> SrxResTvGrid16TvErr;
    fn sn_tv__tv_grid_add_tile(
        g: *mut SrxTvGrid16,
        id: u32,
        col: u8,
        row: u8,
        col_span: u8,
        row_span: u8,
    ) -> SrxResU32TvErr;
    fn sn_tv__tv_grid_neighbor_idx(g: *const SrxTvGrid16, from_idx: u32, dir: u32) -> u32;
    fn sn_tv__tv_grid_scc_count(g: *const SrxTvGrid16) -> u32;
    fn sn_tv__tv_grid_is_strongly_connected(g: *const SrxTvGrid16) -> u8;
    fn sn_tv__tv_grid_update_offline(g: *mut SrxTvGrid16, offline_secs: u64) -> u32;

    fn sn_core_g12_signals_verify() -> u32;
    fn sn_core_inv_gui_08_overlay_verify() -> u32;
    fn sn_core_ver_surf_50_tv_scc_verify() -> u32;
    fn sn_core_fidelity_verify() -> u32;
    fn sn_core_text_fold_verify() -> u32;
    fn sn_core_a11y_guard_verify() -> u32;
    fn sn_core_theme_lut_verify() -> u32;
    fn sn_core_theme_pack_verify() -> u32;
    fn sn_theme__theme_apca_lc_abs_q16(text_argb: u32, bg_argb: u32) -> u32;
    fn sn_theme__theme_simulate_machado_oklab_q16(argb: u32, cvd_kind: u8) -> SrxOklabQ16Pod;
    fn sn_theme__theme_oklab_delta_e_q16(a: SrxOklabQ16Pod, b: SrxOklabQ16Pod) -> u32;
    fn sn_theme_pack__theme_pack_fnv1a64(buf: SrxArrU8_256, start: u32, len: u32) -> u64;
    fn sn_theme_pack__theme_pack_composite_srgb_bps(
        fg_argb: u32,
        bg_argb: u32,
        alpha_bps: u16,
    ) -> u32;
    fn sn_theme_pack__theme_pack_parse_header_v1(
        buf: SrxArrU8_256,
        total_len: u32,
    ) -> SrxThemePackHeaderOut;
    fn sn_theme_pack__theme_pack_admit_untrusted_v1(
        buf: SrxArrU8_256,
        total_len: u32,
    ) -> SrxThemePackHeaderOut;
    fn sn_a11y_guard__validate_local_edit(g: *const SrxLocalEditGuardPod) -> u8;
    fn sn_text_fold__text_fold_is_combining(code: u32) -> u8;
    fn sn_text_fold__text_fold_scalar(code: u32) -> SrxTextFoldOut;

    fn sn_fidelity__fidelity_clamp_refresh_mhz(raw_mhz: u32) -> u32;
    fn sn_fidelity__fidelity_theme_scrim_min_bps(theme_index: u8) -> u16;
    fn sn_fidelity__fidelity_engine_new(
        snap: SrxFidelitySnapshotPod,
        now_ms: u64,
    ) -> SrxFidelityPolicyState;
    fn sn_fidelity__fidelity_set_mode(
        st: *mut SrxFidelityPolicyState,
        mode: u8,
        pinned_tier: u8,
        now_ms: u64,
    ) -> SrxFidelityStateOut;
    fn sn_fidelity__fidelity_apply_pressure(
        st: *mut SrxFidelityPolicyState,
        ev: SrxFidelityPressurePod,
        now_ms: u64,
    ) -> SrxFidelityStateOut;
    fn sn_fidelity__fidelity_record_frame(
        st: *mut SrxFidelityPolicyState,
        frame_us: u64,
        now_ms: u64,
    ) -> SrxFidelityStateOut;
    fn sn_fidelity__fidelity_state(st: *const SrxFidelityPolicyState) -> SrxFidelityStateOut;
    fn sn_fidelity__fidelity_classify_vram_pressure(vram: SrxVramHeadroomPod) -> u8;
    fn sn_fidelity__fidelity_apply_vram_to_state(
        state: SrxFidelityStateOut,
        vram: SrxVramHeadroomPod,
    ) -> SrxFidelityStateOut;
}

pub fn overlay_stack_new() -> SrxOverlayStack32 {
    // SAFETY: Pure value constructor matching `pn_core.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_overlay__overlay_stack_new()
    }
}

pub fn overlay_push(
    stack: &mut SrxOverlayStack32,
    id: u64,
    layer: u8,
    traps_focus: bool,
) -> Result<u32, u64> {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe { sn_overlay__overlay_push(stack, id, layer, u8::from(traps_focus)) }.into_result()
}

/// Pushes an overlay with bounds; zero width or height returns `Err(4)` (`InvalidBounds`).
pub fn overlay_push_rect(
    stack: &mut SrxOverlayStack32,
    id: u64,
    layer: u8,
    traps_focus: bool,
    bounds: (i32, i32, u32, u32),
) -> Result<u32, u64> {
    let (x, y, w, h) = bounds;
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe { sn_overlay__overlay_push_rect(stack, id, layer, u8::from(traps_focus), x, y, w, h) }
        .into_result()
}

pub fn overlay_mount_generation(stack: &SrxOverlayStack32, id: u64) -> u64 {
    // SAFETY: Shared reference is non-null, aligned, and valid for reads.
    #[allow(unsafe_code)]
    unsafe {
        sn_overlay__overlay_mount_generation(stack, id)
    }
}

pub fn overlay_dismiss(stack: &mut SrxOverlayStack32, id: u64) -> Result<u32, u64> {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe { sn_overlay__overlay_dismiss(stack, id) }.into_result()
}

pub fn overlay_resolve_safety_modal(stack: &mut SrxOverlayStack32, id: u64) -> Result<u32, u64> {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe { sn_overlay__overlay_resolve_safety_modal(stack, id) }.into_result()
}

pub fn overlay_pop_protected(stack: &mut SrxOverlayStack32) -> Result<u64, u64> {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe { sn_overlay__overlay_pop_protected(stack) }.into_result()
}

pub fn overlay_set_minimized(stack: &mut SrxOverlayStack32, id: u64, minimized: bool) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_overlay__overlay_set_minimized(stack, id, u8::from(minimized)) != 0
    }
}

pub fn overlay_is_minimized(stack: &SrxOverlayStack32, id: u64) -> bool {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_overlay__overlay_is_minimized(stack, id) != 0
    }
}

pub fn overlay_restore_minimized_safety_modal(stack: &mut SrxOverlayStack32) -> Result<u64, u64> {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe { sn_overlay__overlay_restore_minimized_safety_modal(stack) }.into_result()
}

pub fn overlay_is_webview_occluded(stack: &SrxOverlayStack32) -> bool {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_overlay__overlay_is_webview_occluded(stack) != 0
    }
}

pub fn overlay_active_focus_owner(stack: &SrxOverlayStack32) -> Result<u64, u64> {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe { sn_overlay__overlay_active_focus_owner(stack) }.into_result()
}

pub fn signal_graph_new() -> SrxSignalGraph64 {
    // SAFETY: Pure value constructor matching `pn_core.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_signals__signal_graph_new()
    }
}

pub fn signal_live_for_owner(graph: &SrxSignalGraph64, owner: u32) -> u32 {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_signals__signal_live_for_owner(graph, owner)
    }
}

pub fn signal_create(graph: &mut SrxSignalGraph64, owner: u32, initial: u64) -> Result<u32, u64> {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe { sn_signals__signal_create(graph, owner, initial) }.into_result()
}

pub fn signal_get(graph: &SrxSignalGraph64, id: u32) -> Result<u64, u64> {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe { sn_signals__signal_get(graph, id) }.into_result()
}

pub fn signal_add_dep(graph: &mut SrxSignalGraph64, derived: u32, dep: u32) -> Result<u32, u64> {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe { sn_signals__signal_add_dep(graph, derived, dep) }.into_result()
}

pub fn signal_set(graph: &mut SrxSignalGraph64, id: u32, value: u64) -> Result<u64, u64> {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe { sn_signals__signal_set(graph, id, value) }.into_result()
}

pub fn signal_dispose_owner(graph: &mut SrxSignalGraph64, owner: u32) -> u32 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_signals__signal_dispose_owner(graph, owner)
    }
}

pub fn tv_grid_new(cols: u8, rows: u8) -> Result<SrxTvGrid16, u64> {
    // SAFETY: Pure value constructor matching `pn_core.h`.
    #[allow(unsafe_code)]
    unsafe { sn_tv__tv_grid_new(cols, rows) }.into_result()
}

pub fn tv_grid_add_tile(
    grid: &mut SrxTvGrid16,
    id: u32,
    col: u8,
    row: u8,
    col_span: u8,
    row_span: u8,
) -> Result<u32, u64> {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe { sn_tv__tv_grid_add_tile(grid, id, col, row, col_span, row_span) }.into_result()
}

pub fn tv_grid_neighbor_idx(grid: &SrxTvGrid16, from_idx: u32, dir: u32) -> u32 {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_tv__tv_grid_neighbor_idx(grid, from_idx, dir)
    }
}

pub fn tv_grid_scc_count(grid: &SrxTvGrid16) -> u32 {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_tv__tv_grid_scc_count(grid)
    }
}

pub fn tv_grid_is_strongly_connected(grid: &SrxTvGrid16) -> bool {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_tv__tv_grid_is_strongly_connected(grid) != 0
    }
}

pub fn tv_grid_update_offline(grid: &mut SrxTvGrid16, offline_secs: u64) -> u32 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_tv__tv_grid_update_offline(grid, offline_secs)
    }
}

pub fn g12_signals_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_core_g12_signals_verify()
    }
}

pub fn inv_gui_08_overlay_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_core_inv_gui_08_overlay_verify()
    }
}

pub fn ver_surf_50_tv_scc_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_core_ver_surf_50_tv_scc_verify()
    }
}

pub fn fidelity_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_core_fidelity_verify()
    }
}

pub fn text_fold_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_core_text_fold_verify()
    }
}

pub fn a11y_guard_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_core_a11y_guard_verify()
    }
}

pub fn theme_lut_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_core_theme_lut_verify()
    }
}

pub fn theme_apca_lc_abs_q16(text_argb: u32, bg_argb: u32) -> u32 {
    // SAFETY: Pure value function matching `pn_core.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_theme__theme_apca_lc_abs_q16(text_argb, bg_argb)
    }
}

pub fn theme_simulate_machado_oklab_q16(argb: u32, cvd_kind: u8) -> SrxOklabQ16Pod {
    // SAFETY: Pure value function matching `pn_core.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_theme__theme_simulate_machado_oklab_q16(argb, cvd_kind)
    }
}

pub fn theme_oklab_delta_e_q16(a: SrxOklabQ16Pod, b: SrxOklabQ16Pod) -> u32 {
    // SAFETY: Pure value function matching `pn_core.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_theme__theme_oklab_delta_e_q16(a, b)
    }
}

pub fn theme_pack_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_core_theme_pack_verify()
    }
}

pub fn theme_pack_fnv1a64(buf: &SrxArrU8_256, start: u32, len: u32) -> u64 {
    // SAFETY: Pure value function matching `pn_core.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_theme_pack__theme_pack_fnv1a64(*buf, start, len)
    }
}

pub fn theme_pack_composite_srgb_bps(fg_argb: u32, bg_argb: u32, alpha_bps: u16) -> u32 {
    // SAFETY: Pure value function matching `pn_core.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_theme_pack__theme_pack_composite_srgb_bps(fg_argb, bg_argb, alpha_bps)
    }
}

pub fn theme_pack_parse_header_v1(buf: &SrxArrU8_256, total_len: u32) -> SrxThemePackHeaderOut {
    // SAFETY: Pure value function matching `pn_core.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_theme_pack__theme_pack_parse_header_v1(*buf, total_len)
    }
}

pub fn theme_pack_admit_untrusted_v1(buf: &SrxArrU8_256, total_len: u32) -> SrxThemePackHeaderOut {
    // SAFETY: Pure value function matching `pn_core.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_theme_pack__theme_pack_admit_untrusted_v1(*buf, total_len)
    }
}

pub fn validate_local_edit(guard: &SrxLocalEditGuardPod) -> bool {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_a11y_guard__validate_local_edit(guard) != 0
    }
}

pub fn text_fold_is_combining(code: u32) -> bool {
    // SAFETY: Pure value function matching `pn_core.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_text_fold__text_fold_is_combining(code) != 0
    }
}

pub fn text_fold_scalar(code: u32) -> SrxTextFoldOut {
    // SAFETY: Pure value function matching `pn_core.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_text_fold__text_fold_scalar(code)
    }
}

pub fn fidelity_clamp_refresh_mhz(raw_mhz: u32) -> u32 {
    // SAFETY: Pure value function matching `pn_core.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_fidelity__fidelity_clamp_refresh_mhz(raw_mhz)
    }
}

pub fn fidelity_theme_scrim_min_bps(theme_index: u8) -> u16 {
    // SAFETY: Pure value function matching `pn_core.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_fidelity__fidelity_theme_scrim_min_bps(theme_index)
    }
}

pub fn fidelity_engine_new(snap: SrxFidelitySnapshotPod, now_ms: u64) -> SrxFidelityPolicyState {
    // SAFETY: Pure value constructor matching `pn_core.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_fidelity__fidelity_engine_new(snap, now_ms)
    }
}

pub fn fidelity_set_mode(
    st: &mut SrxFidelityPolicyState,
    mode: u8,
    pinned_tier: u8,
    now_ms: u64,
) -> SrxFidelityStateOut {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_fidelity__fidelity_set_mode(st, mode, pinned_tier, now_ms)
    }
}

pub fn fidelity_apply_pressure(
    st: &mut SrxFidelityPolicyState,
    ev: SrxFidelityPressurePod,
    now_ms: u64,
) -> SrxFidelityStateOut {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_fidelity__fidelity_apply_pressure(st, ev, now_ms)
    }
}

pub fn fidelity_record_frame(
    st: &mut SrxFidelityPolicyState,
    frame_us: u64,
    now_ms: u64,
) -> SrxFidelityStateOut {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_fidelity__fidelity_record_frame(st, frame_us, now_ms)
    }
}

pub fn fidelity_classify_vram_pressure(vram: SrxVramHeadroomPod) -> u8 {
    // SAFETY: Pure value function matching `pn_core.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_fidelity__fidelity_classify_vram_pressure(vram)
    }
}

pub fn fidelity_apply_vram_to_state(
    state: SrxFidelityStateOut,
    vram: SrxVramHeadroomPod,
) -> SrxFidelityStateOut {
    // SAFETY: Pure value function matching `pn_core.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_fidelity__fidelity_apply_vram_to_state(state, vram)
    }
}

pub fn fidelity_state(st: &SrxFidelityPolicyState) -> SrxFidelityStateOut {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_fidelity__fidelity_state(st)
    }
}
