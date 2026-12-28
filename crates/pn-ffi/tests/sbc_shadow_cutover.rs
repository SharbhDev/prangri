//! Integration tests verifying `srx-sbc` shadow host cutover behind `SRX_CORE_BACKEND`.

#![cfg(feature = "link-wave3")]
#![deny(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use pn_ffi::rollback::RuntimeBackend;
use pn_ffi::wave3::{SrxG14SamplePod, sbc as sn_sbc};
use pn_sbc::{
    ALL_THEMES, G14BudgetSample, audit_all_quantized_themes, build_theme_palette,
    evaluate_g14_budget, pack_rgb565, run_sbc_workloads, unpack_rgb565,
};

#[test]
fn g14_budget_shadow_cutover_parity_across_pass_and_stop_loss_cases() {
    let cases = [
        // Passing 720p SBC sample within probe RSS and dormant CPU targets.
        G14BudgetSample {
            width: 1280,
            height: 720,
            idle_rss_bytes: 20_000_000,
            dormant_cpu_millipct: 200,
            idle_timers: 0,
            busy_write_rejects: 0,
        },
        // Stop-loss RSS (> 32 MiB).
        G14BudgetSample {
            width: 1280,
            height: 720,
            idle_rss_bytes: 40 * 1024 * 1024,
            dormant_cpu_millipct: 200,
            idle_timers: 0,
            busy_write_rejects: 0,
        },
        // Exceeds probe RSS target (24 MiB) and dormant CPU target (0.5%) without stop-loss.
        G14BudgetSample {
            width: 1280,
            height: 720,
            idle_rss_bytes: 28 * 1024 * 1024,
            dormant_cpu_millipct: 2_500,
            idle_timers: 0,
            busy_write_rejects: 0,
        },
        // Stop-loss CPU (> 5.0%).
        G14BudgetSample {
            width: 1280,
            height: 720,
            idle_rss_bytes: 20_000_000,
            dormant_cpu_millipct: 6_000,
            idle_timers: 0,
            busy_write_rejects: 0,
        },
        // Oversized 4K resolution (> 1080p cap).
        G14BudgetSample {
            width: 3840,
            height: 2160,
            idle_rss_bytes: 20_000_000,
            dormant_cpu_millipct: 200,
            idle_timers: 0,
            busy_write_rejects: 0,
        },
        // Non-zero idle timers.
        G14BudgetSample {
            width: 1280,
            height: 720,
            idle_rss_bytes: 20_000_000,
            dormant_cpu_millipct: 200,
            idle_timers: 1,
            busy_write_rejects: 0,
        },
        // Non-zero busy-slot write rejections.
        G14BudgetSample {
            width: 1280,
            height: 720,
            idle_rss_bytes: 20_000_000,
            dormant_cpu_millipct: 200,
            idle_timers: 0,
            busy_write_rejects: 2,
        },
    ];

    for backend in [
        RuntimeBackend::RustOracle,
        RuntimeBackend::ShulniWave3,
        RuntimeBackend::DualVerify,
    ] {
        for sample in cases {
            let rv = evaluate_g14_budget(&sample);
            let sv = sn_sbc::g14_evaluate_budget(SrxG14SamplePod {
                idle_rss_bytes: sample.idle_rss_bytes,
                width: sample.width,
                height: sample.height,
                dormant_cpu_millipct: sample.dormant_cpu_millipct,
                idle_timers: sample.idle_timers,
                busy_write_rejects: sample.busy_write_rejects,
            });
            match backend {
                RuntimeBackend::RustOracle => {
                    let _ = rv.passed;
                }
                RuntimeBackend::ShulniWave3 => {
                    let _ = sv.passed;
                }
                RuntimeBackend::DualVerify => {
                    assert_eq!(sv.within_probe_rss_target != 0, rv.within_probe_rss_target);
                    assert_eq!(
                        sv.within_dormant_cpu_target != 0,
                        rv.within_dormant_cpu_target
                    );
                    assert_eq!(sv.within_1080p_cap != 0, rv.within_1080p_cap);
                    assert_eq!(sv.stop_loss_triggered != 0, rv.stop_loss_triggered);
                    assert_eq!(sv.passed != 0, rv.passed);
                }
            }
        }
    }
}

#[test]
fn theme_palette_and_rgb565_shadow_cutover_parity_all_48_states() {
    assert_eq!(sn_sbc::color_verify(), 1);
    let report = audit_all_quantized_themes();
    assert!(report.passed);
    assert!(report.all_under_256_slots);
    assert_eq!(report.states_checked, ALL_THEMES.len() * 2);
    assert_eq!(report.states_checked, 48);

    for theme_id in ALL_THEMES {
        let r_pal = build_theme_palette(theme_id);
        let bg = r_pal.get(0).unwrap_or(0);
        let mut s_pal = sn_sbc::c8_palette_new(bg);
        assert_eq!(sn_sbc::c8_palette_get(&s_pal, 0), bg);
        for idx in 1..r_pal.len() {
            let slot_u8 = u8::try_from(idx).unwrap_or(0);
            let color = r_pal.get(slot_u8).unwrap_or(0);
            let pushed = sn_sbc::c8_palette_push(&mut s_pal, color);
            assert_eq!(pushed.status, 0);
            assert_eq!(pushed.slot, slot_u8);
            assert_eq!(sn_sbc::c8_palette_get(&s_pal, slot_u8), color);

            let r = ((color >> 16) & 0xFF) as u8;
            let g = ((color >> 8) & 0xFF) as u8;
            let b = (color & 0xFF) as u8;
            let r_packed = pack_rgb565(r, g, b);
            let s_packed = sn_sbc::pack_rgb565(r, g, b);
            assert_eq!(s_packed, r_packed);
            let (rr, rg, rb) = unpack_rgb565(r_packed);
            let s_rgb = sn_sbc::unpack_rgb565(s_packed);
            assert_eq!((s_rgb.r, s_rgb.g, s_rgb.b), (rr, rg, rb));
        }
    }
}

#[test]
fn sbc_workloads_w1_to_w4_shadow_cutover_parity() -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(sn_sbc::color_verify(), 1);
    assert_eq!(sn_sbc::grid_verify(), 1);
    assert_eq!(sn_sbc::input_verify(), 1);
    assert_eq!(sn_sbc::display_verify(), 1);

    let r = run_sbc_workloads()?;
    assert!(r.all_passed);
    assert_eq!(r.w1_idle_timers, 0);
    assert_eq!(r.w2_keystrokes, 500);
    assert_eq!(r.w2_untouched_pane_repaints, 0);
    assert_eq!(r.w4_busy_write_rejects, 0);

    // Wave 3 W2: 500 keystrokes mutate only editor grid.
    let mut editor = sn_sbc::dirty_grid_new(0, 0, 80, 24);
    let _ = sn_sbc::dirty_grid_commit_flush(&mut editor);
    let mut untouched = sn_sbc::dirty_grid_new(640, 0, 40, 24);
    let _ = sn_sbc::dirty_grid_commit_flush(&mut untouched);
    for k in 0..500u32 {
        assert!(sn_sbc::dirty_grid_mark_span(&mut editor, k % 24, k % 79, 1));
        let _ = sn_sbc::dirty_grid_commit_flush(&mut editor);
        assert_eq!(sn_sbc::dirty_grid_dirty_row_count(&untouched), 0);
    }

    let mut ring = sn_sbc::focus_ring_new();
    for pane in 0..4u32 {
        assert!(sn_sbc::focus_ring_push(&mut ring, pane));
    }
    assert!(sn_sbc::focus_ring_verify_scc(&ring));

    // Wave 3 W4: 1,000-frame swapchain loop with zero busy-slot writes.
    let mut swap = sn_sbc::swap_state_new();
    for _ in 0..1_000u32 {
        let back = sn_sbc::swap_acquire_back(&swap);
        assert!(sn_sbc::swap_can_write(&swap, back));
        assert!(sn_sbc::swap_present(&mut swap, back));
        assert!(sn_sbc::swap_release(&mut swap, back ^ 1));
    }
    assert_eq!(swap.frames_presented, 1_000);
    assert_eq!(swap.busy_write_rejects, 0);

    for backend in [
        RuntimeBackend::RustOracle,
        RuntimeBackend::ShulniWave3,
        RuntimeBackend::DualVerify,
    ] {
        assert!(matches!(backend.as_str(), "rust" | "shulni" | "dual"));
    }
    Ok(())
}
