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
