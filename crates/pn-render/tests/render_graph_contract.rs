//! Contract tests for `pn_render::optical` `Gfx-M2` render graph and offscreen pool.

use pn_render::optical::{
    DEFAULT_IDLE_RETENTION_FRAMES, DIRECT_SCANOUT_BLUR_MAX_HZ, MAX_OFFSCREEN_HANDLES,
    MAX_OFFSCREEN_POOL_BYTES, OffscreenPool, OffscreenPoolError, RenderGraphPlan, RenderPassId,
    VramAccounting,
};

#[test]
fn sealed_safety_pauses_background_shader_blur_and_forces_overlay_opaque() {
    let plan = RenderGraphPlan::build(true, 60, true, true);
    assert!(plan.sealed_safety_active());
    assert_eq!(plan.refresh_hz(), 60);

    let bg = plan.pass(RenderPassId::BackgroundPass);
    assert!(!bg.allows_user_shader);
    assert!(bg.clear_to_bg_canvas);

    assert!(!plan.pass(RenderPassId::ChromePass).dual_kawase_enabled);
    assert!(plan.pass(RenderPassId::OverlayPass).opaque_forced);

    let safety = plan.pass(RenderPassId::SealedSafetyPass);
    assert!(safety.opaque_forced);
    assert!(!safety.allows_user_shader);
    assert!(safety.sdr_clamped);

    for pass in plan.passes() {
        assert!(pass.clear_on_acquire);
    }
}

#[test]
fn zero_and_high_refresh_disable_dual_kawase_and_core_passes_stay_sdr_clamped() {
    let plan_zero = RenderGraphPlan::build(false, 0, true, true);
    assert!(!plan_zero.pass(RenderPassId::ChromePass).dual_kawase_enabled);

    let plan_144 = RenderGraphPlan::build(false, DIRECT_SCANOUT_BLUR_MAX_HZ, true, true);
    assert!(plan_144.pass(RenderPassId::ChromePass).dual_kawase_enabled);
    assert!(
        plan_144
            .pass(RenderPassId::BackgroundPass)
            .allows_user_shader
    );

    let plan_240 = RenderGraphPlan::build(false, 240, true, true);
    assert!(!plan_240.pass(RenderPassId::ChromePass).dual_kawase_enabled);
    assert!(plan_240.pass(RenderPassId::GlyphGridPass).sdr_clamped);
    assert!(plan_240.pass(RenderPassId::SealedSafetyPass).sdr_clamped);
}

#[test]
fn offscreen_pool_enforces_zero_size_handle_limit_and_48_mib_cap() {
    let mut pool = OffscreenPool::new();
    assert_eq!(
        pool.allocate(0),
        Err(OffscreenPoolError::ZeroSizeAllocation)
    );

    let Ok(h1) = pool.allocate(32 * 1024 * 1024) else {
        panic!("32 MiB allocation must fit");
    };
    let Ok(h2) = pool.allocate(16 * 1024 * 1024) else {
        panic!("remaining 16 MiB allocation must fit");
    };
    assert_ne!(h1.id, h2.id);
    assert_eq!(pool.allocated_bytes(), MAX_OFFSCREEN_POOL_BYTES);

    let err = pool.allocate(1);
    assert_eq!(
        err,
        Err(OffscreenPoolError::BudgetExceeded {
            requested: 1,
            current: MAX_OFFSCREEN_POOL_BYTES,
            max: MAX_OFFSCREEN_POOL_BYTES,
        })
    );

    let acct = pool.accounting(12 * 1024 * 1024);
    assert_eq!(
        acct,
        VramAccounting {
            reclaimable_offscreen_bytes: MAX_OFFSCREEN_POOL_BYTES,
            fixed_swapchain_bytes: 12 * 1024 * 1024,
        }
    );
    assert_eq!(acct.total_bytes(), 60 * 1024 * 1024);

    let mut many = OffscreenPool::new();
    for _ in 0..MAX_OFFSCREEN_HANDLES {
        assert!(many.allocate(16).is_ok());
    }
    assert_eq!(
        many.allocate(16),
        Err(OffscreenPoolError::HandleLimitExceeded {
            max: MAX_OFFSCREEN_HANDLES,
        })
    );
}

#[test]
fn offscreen_pool_retains_across_short_idle_and_tracks_multi_handle_clear() {
    let mut pool = OffscreenPool::new();
    let Ok(h1) = pool.allocate(2048) else {
        panic!("allocate h1");
    };
    let Ok(h2) = pool.allocate(2048) else {
        panic!("allocate h2");
    };

    for _ in 0..(DEFAULT_IDLE_RETENTION_FRAMES - 1) {
        assert_eq!(pool.tick_idle_frame(), 0);
    }
    assert!(pool.reclaim_eligible_ids().is_empty());
    assert_eq!(pool.handle_count(), 2);

    assert_eq!(pool.tick_idle_frame(), 2);
    assert_eq!(pool.reclaim_eligible_ids(), &[h1.id, h2.id]);

    pool.on_workspace_switch();
    assert!(pool.clear_on_next_acquire());

    // Clearing only the first handle keeps clear_on_next_acquire true until all are cleared.
    assert_eq!(pool.mark_acquired(h1.id), Ok(()));
    assert!(pool.clear_on_next_acquire());
    assert!(
        pool.handle(h1.id)
            .is_some_and(|handle| handle.cleared_on_acquire)
    );
    assert!(
        !pool
            .handle(h2.id)
            .is_none_or(|handle| handle.cleared_on_acquire)
    );

    assert_eq!(pool.mark_acquired(h2.id), Ok(()));
    assert!(!pool.clear_on_next_acquire());

    assert_eq!(pool.reclaim_idle(), 4096);
    assert_eq!(pool.allocated_bytes(), 0);
}

#[test]
fn offscreen_pool_defers_reclaim_on_fence_timeout_and_frees_only_completed() {
    let mut pool = OffscreenPool::new();
    let Ok(h1) = pool.allocate(1024) else {
        panic!("allocate h1");
    };
    let Ok(h2) = pool.allocate(2048) else {
        panic!("allocate h2");
    };

    for _ in 0..DEFAULT_IDLE_RETENTION_FRAMES {
        let _ = pool.tick_idle_frame();
    }
    assert_eq!(pool.reclaim_eligible_ids(), &[h1.id, h2.id]);

    assert_eq!(pool.set_fence_pending(h1.id, true), Ok(()));
    assert_eq!(pool.set_fence_pending(h2.id, true), Ok(()));

    assert_eq!(pool.on_fence_timeout(), 2);
    assert!(pool.reclaim_eligible_ids().is_empty());
    assert_eq!(pool.allocated_bytes(), 3072);
    assert_eq!(pool.handle_count(), 2);
    assert_eq!(pool.deferred_reclaim_ids(), &[h1.id, h2.id]);

    // Calling reclaim with no completed fences frees zero bytes (zero UAF).
    assert_eq!(pool.reclaim_completed(&[]), 0);
    assert_eq!(pool.allocated_bytes(), 3072);

    // Completing only h1 frees exactly h1's bytes and keeps h2 alive.
    assert_eq!(pool.reclaim_completed(&[h1.id, h1.id]), 1024);
    assert_eq!(pool.allocated_bytes(), 2048);
    assert!(pool.handle(h1.id).is_none());
    assert!(pool.handle(h2.id).is_some());
    assert_eq!(pool.deferred_reclaim_ids(), &[h2.id]);

    // Completing h2 frees the exact remaining bytes.
    assert_eq!(pool.reclaim_completed(&[h2.id]), 2048);
    assert_eq!(pool.allocated_bytes(), 0);
    assert_eq!(pool.handle_count(), 0);
    assert!(pool.deferred_reclaim_ids().is_empty());
}
