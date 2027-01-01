use super::*;

#[allow(unsafe_code)]
unsafe extern "C" {
    // wave3/pn_render
    fn sn_pacer__pacer_new(mode: u8) -> SrxFramePacerState;
    fn sn_pacer__pacer_set_mode(p: *mut SrxFramePacerState, mode: u8) -> u8;
    fn sn_pacer__pacer_interval_us(mode: u8) -> u64;
    fn sn_pacer__pacer_next_deadline_us(
        p: *const SrxFramePacerState,
        now_us: u64,
        dirty: u8,
    ) -> SrxDeadlineResult;
    fn sn_pacer__pacer_record_present(p: *mut SrxFramePacerState, now_us: u64) -> u64;
    fn sn_pacer__pacer_idle_timers(p: *const SrxFramePacerState) -> u32;
    fn sn_pacer__pacer_clamp_refresh_mhz(raw_mhz: u32) -> u32;
    fn sn_pacer__pacer_native_new(mode: u8, refresh_mhz: u32) -> SrxNativeFramePacerState;
    fn sn_pacer__pacer_native_set_mode(
        p: *mut SrxNativeFramePacerState,
        mode: u8,
        refresh_mhz: u32,
    ) -> u8;
    fn sn_pacer__pacer_native_interval_ns(mode: u8, refresh_mhz: u32) -> u64;
    fn sn_pacer__pacer_native_next_deadline_ns(
        p: *const SrxNativeFramePacerState,
        now_ns: u64,
        dirty: u8,
    ) -> SrxNativeDeadlineResult;
    fn sn_pacer__pacer_native_record_present_ns(
        p: *mut SrxNativeFramePacerState,
        now_ns: u64,
    ) -> u64;
    fn sn_pacer__pacer_native_idle_timers(p: *const SrxNativeFramePacerState) -> u32;

    fn sn_failover__failover_new() -> SrxWebGpuFailoverState;
    fn sn_failover__failover_on_no_navigator_gpu(st: *mut SrxWebGpuFailoverState) -> u8;
    fn sn_failover__failover_force_canvas2d(st: *mut SrxWebGpuFailoverState) -> u8;
    fn sn_failover__failover_on_device_lost(
        st: *mut SrxWebGpuFailoverState,
        reinit_or_failover_ms: u64,
    ) -> u8;

    fn sn_cache__tile_cache_new(max_tiles: u32, max_bytes: u32) -> SrxTileCache32;
    fn sn_cache__tile_cache_insert(c: *mut SrxTileCache32, tile_hash: u64, byte_size: u32) -> u8;
    fn sn_cache__tile_cache_get(c: *mut SrxTileCache32, tile_hash: u64) -> u8;

    fn sn_render_pacer_verify() -> u32;
    fn sn_render_native_pacer_verify() -> u32;
    fn sn_render_failover_verify() -> u32;
    fn sn_render_tile_cache_verify() -> u32;
    fn sn_render_sdf_verify() -> u32;
    fn sn_render_glyph_atlas_verify() -> u32;

    fn sn_glyph_atlas__glyph_atlas_is_safety_pinned(codepoint: u32) -> u8;
    fn sn_glyph_atlas__glyph_page_new(pinned: u8, epoch: u64) -> SrxGlyphPageShelf;
    fn sn_glyph_atlas__glyph_page_alloc_rect(
        p: *mut SrxGlyphPageShelf,
        width: u16,
        height: u16,
    ) -> SrxGlyphShelfAllocOut;
    fn sn_glyph_atlas__glyph_atlas_new(max_pages: u8) -> SrxGlyphAtlasState;
    fn sn_glyph_atlas__glyph_atlas_advance_epoch(st: *mut SrxGlyphAtlasState) -> u64;
    fn sn_glyph_atlas__glyph_atlas_allocated_pages(st: *const SrxGlyphAtlasState) -> u8;
    fn sn_glyph_atlas__glyph_atlas_allocated_bytes(st: *const SrxGlyphAtlasState) -> u32;
    fn sn_glyph_atlas__glyph_atlas_entry_count(st: *const SrxGlyphAtlasState) -> u32;
    fn sn_glyph_atlas__glyph_atlas_touch_page(st: *mut SrxGlyphAtlasState, page: u8) -> u8;
    fn sn_glyph_atlas__glyph_atlas_validate_read_r8(
        st: *const SrxGlyphAtlasState,
        page: u8,
        x: u16,
        y: u16,
        width: u16,
        height: u16,
        dst_len: u32,
    ) -> u8;
    fn sn_glyph_atlas__glyph_atlas_plan_insert(
        st: *mut SrxGlyphAtlasState,
        codepoint: u32,
        width: u16,
        height: u16,
        bitmap_len: u32,
        pin: u8,
        exists: u8,
        existing_page: u8,
        existing_pinned: u8,
    ) -> SrxGlyphAtlasPlanOut;

    fn sn_sdf__sdf_mul_cov(a: u8, b: u8) -> u8;
    fn sn_sdf__sdf_clamp_radius(rect: SrxSdfRectPod, radius_px: u16) -> u16;
    fn sn_sdf__sdf_inset_rect(rect: SrxSdfRectPod, inset: u16) -> SrxSdfInsetOut;
    fn sn_sdf__sdf_rounded_rect_q8(x: i32, y: i32, rect: SrxSdfRectPod, radius_px: u16) -> i64;
    fn sn_sdf__sdf_q8_to_coverage(d_q8: i64) -> u8;
    fn sn_sdf__sdf_rounded_rect_coverage(
        x: i32,
        y: i32,
        rect: SrxSdfRectPod,
        radius_px: u16,
        sdf_aa: u8,
    ) -> u8;
    fn sn_sdf__sdf_evaluate_shadow_coverage(
        x: i32,
        y: i32,
        rect: SrxSdfRectPod,
        radius_px: u16,
        spread_px: u16,
        blur_px: u16,
        sdf_aa: u8,
    ) -> u8;
    fn sn_sdf__sdf_blend_fill_and_border_pixel(
        dst_r: u8,
        dst_g: u8,
        dst_b: u8,
        dst_a: u8,
        x: i32,
        y: i32,
        rect: SrxSdfRectPod,
        radius_px: u16,
        fill_argb: u32,
        border_width_px: u16,
        border_argb: u32,
        clip_cov: u8,
        sdf_aa: u8,
    ) -> SrxSdfBlendOut;
}

pub fn pacer_new(mode: u8) -> SrxFramePacerState {
    // SAFETY: Pure value constructor matching `pn_render.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_pacer__pacer_new(mode)
    }
}

pub fn pacer_set_mode(p: &mut SrxFramePacerState, mode: u8) -> u8 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_pacer__pacer_set_mode(p, mode)
    }
}

pub fn pacer_interval_us(mode: u8) -> u64 {
    // SAFETY: Pure value function matching `pn_render.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_pacer__pacer_interval_us(mode)
    }
}

pub fn pacer_next_deadline_us(
    p: &SrxFramePacerState,
    now_us: u64,
    dirty: bool,
) -> SrxDeadlineResult {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_pacer__pacer_next_deadline_us(p, now_us, u8::from(dirty))
    }
}

pub fn pacer_record_present(p: &mut SrxFramePacerState, now_us: u64) -> u64 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_pacer__pacer_record_present(p, now_us)
    }
}

pub fn pacer_idle_timers(p: &SrxFramePacerState) -> u32 {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_pacer__pacer_idle_timers(p)
    }
}

pub fn failover_new() -> SrxWebGpuFailoverState {
    // SAFETY: Pure value constructor matching `pn_render.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_failover__failover_new()
    }
}

pub fn failover_on_no_navigator_gpu(st: &mut SrxWebGpuFailoverState) -> u8 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_failover__failover_on_no_navigator_gpu(st)
    }
}

pub fn failover_force_canvas2d(st: &mut SrxWebGpuFailoverState) -> u8 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_failover__failover_force_canvas2d(st)
    }
}

pub fn failover_on_device_lost(st: &mut SrxWebGpuFailoverState, reinit_or_failover_ms: u64) -> u8 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_failover__failover_on_device_lost(st, reinit_or_failover_ms)
    }
}

pub fn tile_cache_new(max_tiles: u32, max_bytes: u32) -> SrxTileCache32 {
    // SAFETY: Pure value constructor matching `pn_render.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_cache__tile_cache_new(max_tiles, max_bytes)
    }
}

pub fn tile_cache_insert(c: &mut SrxTileCache32, tile_hash: u64, byte_size: u32) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_cache__tile_cache_insert(c, tile_hash, byte_size) != 0
    }
}

pub fn tile_cache_get(c: &mut SrxTileCache32, tile_hash: u64) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_cache__tile_cache_get(c, tile_hash) != 0
    }
}

pub fn pacer_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_render_pacer_verify()
    }
}

pub fn native_pacer_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_render_native_pacer_verify()
    }
}

pub fn pacer_clamp_refresh_mhz(raw_mhz: u32) -> u32 {
    // SAFETY: Pure value function matching `pn_render.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_pacer__pacer_clamp_refresh_mhz(raw_mhz)
    }
}

pub fn pacer_native_new(mode: u8, refresh_mhz: u32) -> SrxNativeFramePacerState {
    // SAFETY: Pure value constructor matching `pn_render.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_pacer__pacer_native_new(mode, refresh_mhz)
    }
}

pub fn pacer_native_set_mode(p: &mut SrxNativeFramePacerState, mode: u8, refresh_mhz: u32) -> u8 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_pacer__pacer_native_set_mode(p, mode, refresh_mhz)
    }
}

pub fn pacer_native_interval_ns(mode: u8, refresh_mhz: u32) -> u64 {
    // SAFETY: Pure value function matching `pn_render.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_pacer__pacer_native_interval_ns(mode, refresh_mhz)
    }
}

pub fn pacer_native_next_deadline_ns(
    p: &SrxNativeFramePacerState,
    now_ns: u64,
    dirty: bool,
) -> SrxNativeDeadlineResult {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_pacer__pacer_native_next_deadline_ns(p, now_ns, u8::from(dirty))
    }
}

pub fn pacer_native_record_present_ns(p: &mut SrxNativeFramePacerState, now_ns: u64) -> u64 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_pacer__pacer_native_record_present_ns(p, now_ns)
    }
}

pub fn pacer_native_idle_timers(p: &SrxNativeFramePacerState) -> u32 {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_pacer__pacer_native_idle_timers(p)
    }
}

pub fn failover_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_render_failover_verify()
    }
}

pub fn tile_cache_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_render_tile_cache_verify()
    }
}

pub fn sdf_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_render_sdf_verify()
    }
}

pub fn sdf_mul_cov(a: u8, b: u8) -> u8 {
    // SAFETY: Pure value function matching `pn_render.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_sdf__sdf_mul_cov(a, b)
    }
}

pub fn sdf_clamp_radius(rect: SrxSdfRectPod, radius_px: u16) -> u16 {
    // SAFETY: Pure value function matching `pn_render.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_sdf__sdf_clamp_radius(rect, radius_px)
    }
}

pub fn sdf_inset_rect(rect: SrxSdfRectPod, inset: u16) -> SrxSdfInsetOut {
    // SAFETY: Pure value function matching `pn_render.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_sdf__sdf_inset_rect(rect, inset)
    }
}

pub fn sdf_rounded_rect_q8(x: i32, y: i32, rect: SrxSdfRectPod, radius_px: u16) -> i64 {
    // SAFETY: Pure value function matching `pn_render.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_sdf__sdf_rounded_rect_q8(x, y, rect, radius_px)
    }
}

pub fn sdf_q8_to_coverage(d_q8: i64) -> u8 {
    // SAFETY: Pure value function matching `pn_render.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_sdf__sdf_q8_to_coverage(d_q8)
    }
}

pub fn sdf_rounded_rect_coverage(
    x: i32,
    y: i32,
    rect: SrxSdfRectPod,
    radius_px: u16,
    sdf_aa: bool,
) -> u8 {
    // SAFETY: Pure value function matching `pn_render.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_sdf__sdf_rounded_rect_coverage(x, y, rect, radius_px, u8::from(sdf_aa))
    }
}

pub fn sdf_evaluate_shadow_coverage(
    x: i32,
    y: i32,
    rect: SrxSdfRectPod,
    radius_px: u16,
    spread_px: u16,
    blur_px: u16,
    sdf_aa: bool,
) -> u8 {
    // SAFETY: Pure value function matching `pn_render.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_sdf__sdf_evaluate_shadow_coverage(
            x,
            y,
            rect,
            radius_px,
            spread_px,
            blur_px,
            u8::from(sdf_aa),
        )
    }
}

#[allow(clippy::too_many_arguments)]
pub fn sdf_blend_fill_and_border_pixel(
    dst_r: u8,
    dst_g: u8,
    dst_b: u8,
    dst_a: u8,
    x: i32,
    y: i32,
    rect: SrxSdfRectPod,
    radius_px: u16,
    fill_argb: u32,
    border_width_px: u16,
    border_argb: u32,
    clip_cov: u8,
    sdf_aa: bool,
) -> SrxSdfBlendOut {
    // SAFETY: Pure value function matching `pn_render.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_sdf__sdf_blend_fill_and_border_pixel(
            dst_r,
            dst_g,
            dst_b,
            dst_a,
            x,
            y,
            rect,
            radius_px,
            fill_argb,
            border_width_px,
            border_argb,
            clip_cov,
            u8::from(sdf_aa),
        )
    }
}

pub fn glyph_atlas_verify() -> u32 {
    // SAFETY: Self-contained verification function with no pointer arguments.
    #[allow(unsafe_code)]
    unsafe {
        sn_render_glyph_atlas_verify()
    }
}

pub fn glyph_atlas_is_safety_pinned(codepoint: u32) -> bool {
    // SAFETY: Pure value function matching `pn_render.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_glyph_atlas__glyph_atlas_is_safety_pinned(codepoint) != 0
    }
}

pub fn glyph_page_new(pinned: bool, epoch: u64) -> SrxGlyphPageShelf {
    // SAFETY: Pure value function matching `pn_render.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_glyph_atlas__glyph_page_new(u8::from(pinned), epoch)
    }
}

pub fn glyph_page_alloc_rect(
    p: &mut SrxGlyphPageShelf,
    width: u16,
    height: u16,
) -> SrxGlyphShelfAllocOut {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_glyph_atlas__glyph_page_alloc_rect(p, width, height)
    }
}

pub fn glyph_atlas_new(max_pages: u8) -> SrxGlyphAtlasState {
    // SAFETY: Pure value function matching `pn_render.h`.
    #[allow(unsafe_code)]
    unsafe {
        sn_glyph_atlas__glyph_atlas_new(max_pages)
    }
}

pub fn glyph_atlas_advance_epoch(st: &mut SrxGlyphAtlasState) -> u64 {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_glyph_atlas__glyph_atlas_advance_epoch(st)
    }
}

pub fn glyph_atlas_allocated_pages(st: &SrxGlyphAtlasState) -> u8 {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_glyph_atlas__glyph_atlas_allocated_pages(st)
    }
}

pub fn glyph_atlas_allocated_bytes(st: &SrxGlyphAtlasState) -> u32 {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_glyph_atlas__glyph_atlas_allocated_bytes(st)
    }
}

pub fn glyph_atlas_entry_count(st: &SrxGlyphAtlasState) -> u32 {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_glyph_atlas__glyph_atlas_entry_count(st)
    }
}

pub fn glyph_atlas_touch_page(st: &mut SrxGlyphAtlasState, page: u8) -> bool {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_glyph_atlas__glyph_atlas_touch_page(st, page) != 0
    }
}

pub fn glyph_atlas_validate_read_r8(
    st: &SrxGlyphAtlasState,
    page: u8,
    x: u16,
    y: u16,
    width: u16,
    height: u16,
    dst_len: u32,
) -> bool {
    // SAFETY: Shared reference is non-null, aligned, and valid for read.
    #[allow(unsafe_code)]
    unsafe {
        sn_glyph_atlas__glyph_atlas_validate_read_r8(st, page, x, y, width, height, dst_len) != 0
    }
}

#[allow(clippy::too_many_arguments)]
pub fn glyph_atlas_plan_insert(
    st: &mut SrxGlyphAtlasState,
    codepoint: u32,
    width: u16,
    height: u16,
    bitmap_len: u32,
    pin: bool,
    exists: bool,
    existing_page: u8,
    existing_pinned: bool,
) -> SrxGlyphAtlasPlanOut {
    // SAFETY: Exclusive reference is non-null, aligned, and valid for read/write.
    #[allow(unsafe_code)]
    unsafe {
        sn_glyph_atlas__glyph_atlas_plan_insert(
            st,
            codepoint,
            width,
            height,
            bitmap_len,
            u8::from(pin),
            u8::from(exists),
            existing_page,
            u8::from(existing_pinned),
        )
    }
}

#[path = "render_optical.rs"]
mod optical;
pub use optical::*;
