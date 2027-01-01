use super::*;

#[allow(unsafe_code)]
unsafe extern "C" {
    fn sn_render_optical_verify() -> u32;

    fn sn_optical__optical_clip_rect_to_surface(
        x: i32,
        y: i32,
        width: u32,
        height: u32,
        surf_w: u32,
        surf_h: u32,
    ) -> SrxOpticalScissorOut;
    fn sn_optical__optical_quarter_res_footprint(width: u32, height: u32)
    -> SrxOpticalFootprintOut;
    fn sn_optical__optical_kawase_down_channel(c: u8, tl: u8, tr: u8, bl: u8, br: u8) -> u8;
    fn sn_optical__optical_kawase_up_channel(
        s1: u8,
        s2: u8,
        s3: u8,
        s4: u8,
        s5: u8,
        s6: u8,
        s7: u8,
        s8: u8,
    ) -> u8;
    fn sn_optical__optical_scrim_composite_channel(scrim_c: u8, scrim_a: u8, blur_c: u8) -> u8;
    fn sn_optical__optical_scrim_composite_rgba(
        blur_r: u8,
        blur_g: u8,
        blur_b: u8,
        theme_scrim_argb: u32,
    ) -> u32;
    fn sn_optical__optical_pipeline_new() -> SrxOpticalPipelineState;
    fn sn_optical__optical_pipeline_set_phase_b_enabled(
        st: *mut SrxOpticalPipelineState,
        enabled: u8,
    ) -> u64;
    fn sn_optical__optical_pipeline_effective_clamp_mask(st: *const SrxOpticalPipelineState)
    -> u16;
    fn sn_optical__optical_pipeline_record_shader_fault(
        st: *mut SrxOpticalPipelineState,
        error_code: u8,
        now_ms: u64,
    ) -> SrxOpticalPassPlanOut;
    fn sn_optical__optical_pipeline_reset_breaker(st: *mut SrxOpticalPipelineState);
    fn sn_optical__optical_pipeline_on_pacing_mode_change(
        st: *mut SrxOpticalPipelineState,
        mode: u8,
    ) -> u64;
    fn sn_optical__optical_pipeline_on_vram_pressure_yield(st: *mut SrxOpticalPipelineState)
    -> u64;
    fn sn_optical__optical_pipeline_clear_vram_pressure_yield(st: *mut SrxOpticalPipelineState);
    fn sn_optical__optical_pipeline_plan_pass(
        st: *mut SrxOpticalPipelineState,
        surf_w: u32,
        surf_h: u32,
        rect_x: i32,
        rect_y: i32,
        rect_w: u32,
        rect_h: u32,
        profile: u8,
        effect_mix_bps: u16,
        backdrop_apca_lc: u8,
        sealed_safety_active: u8,
        wgsl_ok: u8,
        now_ms: u64,
    ) -> SrxOpticalPassPlanOut;
}

pub fn optical_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_render_optical_verify()
    }
}

pub fn optical_clip_rect_to_surface(
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    surf_w: u32,
    surf_h: u32,
) -> SrxOpticalScissorOut {
    // SAFETY: Pure value function matching `pn_render.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_optical__optical_clip_rect_to_surface(x, y, width, height, surf_w, surf_h)
    }
}

pub fn optical_quarter_res_footprint(width: u32, height: u32) -> SrxOpticalFootprintOut {
    // SAFETY: Pure value function matching `pn_render.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_optical__optical_quarter_res_footprint(width, height)
    }
}

pub fn optical_kawase_down_channel(c: u8, tl: u8, tr: u8, bl: u8, br: u8) -> u8 {
    // SAFETY: Pure value function matching `pn_render.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_optical__optical_kawase_down_channel(c, tl, tr, bl, br)
    }
}

#[allow(clippy::too_many_arguments)]
pub fn optical_kawase_up_channel(
    s1: u8,
    s2: u8,
    s3: u8,
    s4: u8,
    s5: u8,
    s6: u8,
    s7: u8,
    s8: u8,
) -> u8 {
    // SAFETY: Pure value function matching `pn_render.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_optical__optical_kawase_up_channel(s1, s2, s3, s4, s5, s6, s7, s8)
    }
}

pub fn optical_scrim_composite_channel(scrim_c: u8, scrim_a: u8, blur_c: u8) -> u8 {
    // SAFETY: Pure value function matching `pn_render.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_optical__optical_scrim_composite_channel(scrim_c, scrim_a, blur_c)
    }
}

pub fn optical_scrim_composite_rgba(
    blur_r: u8,
    blur_g: u8,
    blur_b: u8,
    theme_scrim_argb: u32,
) -> u32 {
    // SAFETY: Pure value function matching `pn_render.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_optical__optical_scrim_composite_rgba(blur_r, blur_g, blur_b, theme_scrim_argb)
    }
}

pub fn optical_pipeline_new() -> SrxOpticalPipelineState {
    // SAFETY: Pure value function matching `pn_render.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_optical__optical_pipeline_new()
    }
}

pub fn optical_pipeline_set_phase_b_enabled(
    st: &mut SrxOpticalPipelineState,
    enabled: bool,
) -> u64 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_optical__optical_pipeline_set_phase_b_enabled(st, u8::from(enabled))
    }
}

pub fn optical_pipeline_effective_clamp_mask(st: &SrxOpticalPipelineState) -> u16 {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_optical__optical_pipeline_effective_clamp_mask(st)
    }
}

pub fn optical_pipeline_record_shader_fault(
    st: &mut SrxOpticalPipelineState,
    error_code: u8,
    now_ms: u64,
) -> SrxOpticalPassPlanOut {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_optical__optical_pipeline_record_shader_fault(st, error_code, now_ms)
    }
}

pub fn optical_pipeline_reset_breaker(st: &mut SrxOpticalPipelineState) {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_optical__optical_pipeline_reset_breaker(st);
    }
}

pub fn optical_pipeline_on_pacing_mode_change(st: &mut SrxOpticalPipelineState, mode: u8) -> u64 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_optical__optical_pipeline_on_pacing_mode_change(st, mode)
    }
}

pub fn optical_pipeline_on_vram_pressure_yield(st: &mut SrxOpticalPipelineState) -> u64 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_optical__optical_pipeline_on_vram_pressure_yield(st)
    }
}

pub fn optical_pipeline_clear_vram_pressure_yield(st: &mut SrxOpticalPipelineState) {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_optical__optical_pipeline_clear_vram_pressure_yield(st);
    }
}

#[allow(clippy::too_many_arguments)]
pub fn optical_pipeline_plan_pass(
    st: &mut SrxOpticalPipelineState,
    surf_w: u32,
    surf_h: u32,
    rect_x: i32,
    rect_y: i32,
    rect_w: u32,
    rect_h: u32,
    profile: u8,
    effect_mix_bps: u16,
    backdrop_apca_lc: u8,
    sealed_safety_active: bool,
    wgsl_ok: bool,
    now_ms: u64,
) -> SrxOpticalPassPlanOut {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_optical__optical_pipeline_plan_pass(
            st,
            surf_w,
            surf_h,
            rect_x,
            rect_y,
            rect_w,
            rect_h,
            profile,
            effect_mix_bps,
            backdrop_apca_lc,
            u8::from(sealed_safety_active),
            u8::from(wgsl_ok),
            now_ms,
        )
    }
}
