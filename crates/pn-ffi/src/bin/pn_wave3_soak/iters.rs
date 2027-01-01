//! Seam, fidelity, core, and layout soak iterations.

use super::*;

pub(super) fn run_seam_iter(iter: u32) -> (u64, u64) {
    let mut ops = 0u64;
    let mut mismatches = 0u64;
    if sn_seam::g11_ring_fifo_verify() != 1
        || sn_seam::slab_rw_verify() != 1
        || sn_seam::w4_morph_50_verify() != 1
    {
        mismatches += 1;
    }
    ops += 3;

    let mut q = sn_seam::intent_ring_new();
    let payload = iter.wrapping_add(10);
    if sn_seam::intent_ring_push(&mut q, 1, payload).is_err()
        || sn_seam::intent_ring_begin_drain(&mut q).is_err()
    {
        mismatches += 1;
    } else if let Ok(item) = sn_seam::intent_ring_pop(&mut q) {
        if item.payload != payload {
            mismatches += 1;
        }
    } else {
        mismatches += 1;
    }
    if sn_seam::intent_ring_finish_drain(&mut q) != 0 {
        mismatches += 1;
    }
    ops += 4;

    let mut slab = sn_seam::frame_slab_new(1);
    if let Ok(slice) = sn_seam::frame_slab_alloc_zeroed(&mut slab, 32) {
        let byte = (iter & 0xFF) as u8;
        if sn_seam::frame_slab_write_u8(&mut slab, slice, 5, byte).is_err()
            || sn_seam::frame_slab_read_u8(&slab, slice, 5) != Ok(byte)
        {
            mismatches += 1;
        }
    } else {
        mismatches += 1;
    }
    sn_seam::frame_slab_reset(&mut slab);
    ops += 4;

    let mut tbl = sn_seam::observer_table_new(0);
    if sn_seam::observer_register(&mut tbl, 1).is_err()
        || sn_seam::observer_morph_workspace(&mut tbl, 1) != 1
    {
        mismatches += 1;
    }
    ops += 2;
    let safe = sn_widgets::tv_safe_inset(0, 0, 1920, 1080);
    let tile = sn_widgets::tv_tile_rect(safe, 2, 2, 0, 0, 2, 1, 2, -2);
    if safe.x != 96
        || safe.y != 54
        || safe.w != 1728
        || safe.h != 972
        || tile.w != 1728
        || tile.h != 486
    {
        mismatches += 1;
    }
    ops += 2;
    (ops, mismatches)
}

pub(super) fn run_fidelity_probe_soak_iter(
    live_pod: SrxFidelitySnapshotPod,
    iter: u32,
) -> (u64, u64) {
    let mut ops = 0u64;
    let mut mismatches = 0u64;

    // 1. Canonical 24-theme Manikya/loha/Mandrh scrim LUT checks.
    for (idx, expected) in [
        (0u8, 8_340u16),
        (1, 8_600),
        (6, 10_000),
        (12, 8_350),
        (13, 8_250),
        (20, 8_350),
        (21, 8_960),
        (22, 10_000),
        (23, 10_000),
        (99, 10_000),
    ] {
        if sn_core::fidelity_theme_scrim_min_bps(idx) != expected {
            mismatches += 1;
        }
    }
    ops += 10;

    // 2. 240 Hz discrete AC desktop -> F5 Optical + host ceiling pressure -> F2 Flat.
    let full = build_os_fidelity_probe_report(
        &OsFidelityProbeInput {
            gpu_adapter_name: Some("AMD Radeon RX 7900 XTX"),
            gpu_is_discrete: Some(true),
            refresh_hz: Some(240),
            on_ac_power: Some(true),
            thermal_temp_milli_c: Some(55_000),
            psi_some_avg10_bps: Some(100),
            reduced_motion: Some(false),
            ..OsFidelityProbeInput::default()
        },
        "soak-full-240hz",
    );
    let mut full_eng = sn_core::fidelity_engine_new(full.snapshot, 0);
    let full_st = sn_core::fidelity_state(&full_eng);
    if full_st.effective != 5
        || full_st.requested != 5
        || full_st.backdrop_opaque != 1
        || full_st.scrim_min_bps != 10_000
    {
        mismatches += 1;
    }
    let _ = sn_core::fidelity_apply_pressure(
        &mut full_eng,
        SrxFidelityPressurePod {
            has_host_ceiling: 1,
            host_max_tier: 2,
            software_fallback: 0,
            memory_pressure: 0,
            has_thermal: 0,
            thermal_level: 0,
            has_power: 0,
            power_source: 0,
            pressure_active: 1,
        },
        10,
    );
    let _ = sn_core::fidelity_record_frame(&mut full_eng, 2_000, 20);
    if sn_core::fidelity_state(&full_eng).effective != 2 {
        mismatches += 1;
    }
    ops += 2;

    // 3. Unprobed snapshot fails closed to <= F3 Balanced with PROBE_UNSUPPORTED bit.
    let unprobed =
        build_os_fidelity_probe_report(&OsFidelityProbeInput::default(), "soak-unprobed");
    let unprobed_eng = sn_core::fidelity_engine_new(unprobed.snapshot, 0);
    let unprobed_st = sn_core::fidelity_state(&unprobed_eng);
    if unprobed.snapshot.probe_ok != 0
        || unprobed_st.effective > 3
        || (unprobed_st.clamp_mask & (1 << 3)) == 0
        || unprobed_st.scrim_min_bps != 8_340
    {
        mismatches += 1;
    }
    ops += 1;

    // 4. Software adapter clamps to <= F1 Embedded with SOFTWARE_BACKEND bit.
    let sw = build_os_fidelity_probe_report(
        &OsFidelityProbeInput {
            gpu_adapter_name: Some("llvmpipe"),
            refresh_hz: Some(60),
            on_ac_power: Some(true),
            thermal_temp_milli_c: Some(50_000),
            psi_some_avg10_bps: Some(0),
            reduced_motion: Some(false),
            ..OsFidelityProbeInput::default()
        },
        "soak-sw",
    );
    let sw_eng = sn_core::fidelity_engine_new(sw.snapshot, 0);
    let sw_st = sn_core::fidelity_state(&sw_eng);
    if sw_st.effective > 1 || (sw_st.clamp_mask & (1 << 1)) == 0 {
        mismatches += 1;
    }
    ops += 1;

    // 5. SSH -> F0 Terminal, RDP -> F2 Flat.
    let ssh = build_os_fidelity_probe_report(
        &OsFidelityProbeInput {
            ssh_connection: true,
            ..OsFidelityProbeInput::default()
        },
        "soak-ssh",
    );
    let rdp = build_os_fidelity_probe_report(
        &OsFidelityProbeInput {
            rdp_session: true,
            ..OsFidelityProbeInput::default()
        },
        "soak-rdp",
    );
    if sn_core::fidelity_state(&sn_core::fidelity_engine_new(ssh.snapshot, 0)).effective != 0
        || sn_core::fidelity_state(&sn_core::fidelity_engine_new(rdp.snapshot, 0)).effective != 2
    {
        mismatches += 1;
    }
    ops += 1;

    // 6. Pre-captured live host OS snapshot stepped deterministically.
    let base_ms = u64::from(iter).saturating_mul(16);
    let mut live_eng = sn_core::fidelity_engine_new(live_pod, base_ms);
    let _ = sn_core::fidelity_record_frame(&mut live_eng, 4_000, base_ms.saturating_add(8));
    let live_st = sn_core::fidelity_state(&live_eng);
    if live_st.effective > 5
        || live_st.scrim_min_bps > 10_000
        || (live_pod.probe_ok == 0 && live_st.effective > 3)
    {
        mismatches += 1;
    }
    ops += 1;

    // 7. Additive VRAM headroom overlay (elevated -> F3, critical -> F2 opaque).
    let gib = 1_024 * 1_024 * 1_024u64;
    let v_elev = SrxVramHeadroomPod {
        has_budget: 1,
        has_usage: 1,
        budget_bytes: 10 * gib,
        usage_bytes: 8 * gib,
    };
    let v_crit = SrxVramHeadroomPod {
        has_budget: 1,
        has_usage: 1,
        budget_bytes: 10 * gib,
        usage_bytes: 9 * gib,
    };
    let base_full = sn_core::fidelity_state(&sn_core::fidelity_engine_new(full.snapshot, 0));
    let st_elev = sn_core::fidelity_apply_vram_to_state(base_full, v_elev);
    let st_crit = sn_core::fidelity_apply_vram_to_state(base_full, v_crit);
    if sn_core::fidelity_classify_vram_pressure(v_elev) != 1
        || sn_core::fidelity_classify_vram_pressure(v_crit) != 2
        || st_elev.effective != 3
        || (st_elev.clamp_mask & (1 << 14)) == 0
        || st_crit.effective != 2
        || st_crit.backdrop_opaque != 1
        || st_crit.scrim_min_bps != 10_000
    {
        mismatches += 1;
    }
    ops += 2;

    (ops, mismatches)
}

pub(super) fn run_core_iter(
    live_pod: SrxFidelitySnapshotPod,
    pack_buf: &SrxArrU8_256,
    iter: u32,
) -> (u64, u64) {
    let mut ops = 0u64;
    let mut mismatches = 0u64;
    let (fo, fm) = run_fidelity_probe_soak_iter(live_pod, iter);
    ops = ops.saturating_add(fo);
    mismatches = mismatches.saturating_add(fm);
    if sn_core::g12_signals_verify() != 1
        || sn_core::inv_gui_08_overlay_verify() != 1
        || sn_core::ver_surf_50_tv_scc_verify() != 1
        || sn_core::fidelity_verify() != 1
        || sn_core::theme_lut_verify() != 1
        || sn_core::theme_pack_verify() != 1
    {
        mismatches += 1;
    }
    ops += 5;

    let (fg_p, bg_c, cvd_p, cvd_w) = if iter % 2 == 0 {
        (
            0xFFEB_F3F9u32,
            0xFF05_1925u32,
            0xFF38_E8FFu32,
            0xFFFE_F08Au32,
        )
    } else {
        (
            0xFF0D_171Eu32,
            0xFFE4_F4FFu32,
            0xFF14_5AD2u32,
            0xFF60_4000u32,
        )
    };
    let s_lc = sn_core::theme_apca_lc_abs_q16(fg_p, bg_c);
    let s_la = sn_core::theme_simulate_machado_oklab_q16(cvd_p, 0);
    let s_lb = sn_core::theme_simulate_machado_oklab_q16(cvd_w, 0);
    if s_lc < 4_915_200
        || sn_core::theme_oklab_delta_e_q16(s_la, s_lb) < 7_864
        || sn_core::theme_pack_composite_srgb_bps(0xFFFF_FFFF, 0xFF00_0000, 5_000) != 0xFF80_8080
    {
        mismatches += 1;
    }
    ops += 5;

    let pack_len = 217u32;
    let hdr = sn_core::theme_pack_parse_header_v1(pack_buf, pack_len);
    let adm = sn_core::theme_pack_admit_untrusted_v1(pack_buf, pack_len);
    let mut bad_pack = *pack_buf;
    bad_pack.data[40] ^= 1;
    let bad = sn_core::theme_pack_parse_header_v1(&bad_pack, pack_len);
    if hdr.err_code != 0 || adm.err_code != 0 || adm.polarity != 0 || bad.err_code != 7 {
        mismatches += 1;
    }
    ops += 3;

    let mut sig = sn_core::signal_graph_new();
    match (
        sn_core::signal_create(&mut sig, 1, 10),
        sn_core::signal_create(&mut sig, 2, 20),
    ) {
        (Ok(s0), Ok(s1)) => {
            if sn_core::signal_add_dep(&mut sig, s1, s0).is_err()
                || sn_core::signal_set(&mut sig, s0, 11).is_err()
                || sn_core::signal_dispose_owner(&mut sig, 2) != 1
            {
                mismatches += 1;
            }
        }
        _ => mismatches += 1,
    }
    ops += 5;

    let mut ov = sn_core::overlay_stack_new();
    if sn_core::overlay_push(&mut ov, 10, 0, false).is_err()
        || sn_core::overlay_push(&mut ov, 20, 4, true).is_err()
        || !sn_core::overlay_is_webview_occluded(&ov)
        || sn_core::overlay_active_focus_owner(&ov) != Ok(20)
        || sn_core::overlay_dismiss(&mut ov, 20).is_ok()
        || sn_core::overlay_pop_protected(&mut ov).is_ok()
        || !sn_core::overlay_set_minimized(&mut ov, 20, true)
        || !sn_core::overlay_is_minimized(&ov, 20)
        || sn_core::overlay_restore_minimized_safety_modal(&mut ov) != Ok(20)
        || sn_core::overlay_resolve_safety_modal(&mut ov, 20).is_err()
    {
        mismatches += 1;
    }
    ops += 10;

    if let Ok(mut grid) = sn_core::tv_grid_new(2, 2) {
        if sn_core::tv_grid_add_tile(&mut grid, 1, 0, 0, 2, 1).is_err()
            || sn_core::tv_grid_add_tile(&mut grid, 2, 0, 1, 1, 1).is_err()
            || sn_core::tv_grid_add_tile(&mut grid, 3, 1, 1, 1, 1).is_err()
            || sn_core::tv_grid_scc_count(&grid) != 1
            || sn_core::tv_grid_update_offline(&mut grid, 120) != 3
        {
            mismatches += 1;
        }
    } else {
        mismatches += 1;
    }
    ops += 5;
    let safe = sn_widgets::tv_safe_inset(0, 0, 1920, 1080);
    let tile = sn_widgets::tv_tile_rect(safe, 2, 2, 0, 0, 2, 1, 2, -2);
    if safe.x != 96
        || safe.y != 54
        || safe.w != 1728
        || safe.h != 972
        || tile.w != 1728
        || tile.h != 486
    {
        mismatches += 1;
    }
    ops += 2;
    (ops, mismatches)
}

pub(super) fn run_layout_iter() -> (u64, u64) {
    let mut ops = 0u64;
    let mut mismatches = 0u64;
    if sn_layout::ver_surf_36_text_verify() != 1
        || sn_layout::ver_surf_36_heights_verify() != 1
        || sn_layout::g12_flex_split_verify() != 1
    {
        mismatches += 1;
    }
    ops += 3;

    let mut line = sn_layout::line_new();
    for &b in "a\u{1F600}b".as_bytes() {
        if !sn_layout::line_push_byte(&mut line, b) {
            mismatches += 1;
        }
    }
    let u16_off = sn_layout::byte_to_utf16_offset(&line, 5);
    let back = sn_layout::utf16_to_byte_offset(&line, 3);
    let wrapped = sn_layout::wrap_line_cells(&line, 4);
    if sn_layout::classify_line(&line) != 1
        || u16_off.found == 0
        || u16_off.offset != 3
        || back.found == 0
        || back.offset != 5
        || wrapped.count != 1
    {
        mismatches += 1;
    }
    ops += 5;

    let mut idx = sn_layout::height_index_new();
    for h in [20u32, 10, 20, 10] {
        if !sn_layout::height_index_push(&mut idx, h) {
            mismatches += 1;
        }
    }
    let vis = sn_layout::height_index_visible_range(&idx, 20, 25);
    if sn_layout::height_index_total(&idx) != 60 || vis.start != 1 || vis.end != 3 {
        mismatches += 1;
    }
    ops += 7;

    let container = SrxSplitRect {
        x: 0,
        y: 0,
        width: 1000,
        height: 600,
    };
    let mut w_data = [0u32; 8];
    w_data[0] = 1;
    w_data[1] = 2;
    w_data[2] = 1;
    let out = sn_layout::split_pane_rects_8(container, false, SrxArrU32_8 { data: w_data }, 3, 4);
    let width_sum = out
        .width
        .data
        .iter()
        .take(3)
        .copied()
        .sum::<u32>()
        .saturating_add(8);
    if out.count != 3 || width_sum != 1000 {
        mismatches += 1;
    }
    ops += 1;
    (ops, mismatches)
}

pub(super) fn run_glyph_atlas_soak_step() -> (u64, u64) {
    let mut ops = 0u64;
    let mut mismatches = 0u64;
    if sn_render::glyph_atlas_verify() != 1 {
        mismatches += 1;
    }
    ops += 1;

    let mut ga = sn_render::glyph_atlas_new(4);
    let p0 =
        sn_render::glyph_atlas_plan_insert(&mut ga, 0x41, 8, 16, 128, false, false, 255, false);
    let p1 = sn_render::glyph_atlas_plan_insert(
        &mut ga, 0x4E01, 512, 512, 262_144, false, false, 255, false,
    );
    let _ = sn_render::glyph_atlas_advance_epoch(&mut ga);
    let p2 = sn_render::glyph_atlas_plan_insert(
        &mut ga, 0x4E02, 512, 512, 262_144, false, false, 255, false,
    );
    let _ = sn_render::glyph_atlas_advance_epoch(&mut ga);
    let p3 = sn_render::glyph_atlas_plan_insert(
        &mut ga, 0x4E03, 512, 512, 262_144, false, false, 255, false,
    );
    let _ = sn_render::glyph_atlas_advance_epoch(&mut ga);
    let touched = sn_render::glyph_atlas_touch_page(&mut ga, 1);
    let _ = sn_render::glyph_atlas_advance_epoch(&mut ga);
    let ev = sn_render::glyph_atlas_plan_insert(
        &mut ga, 0x4E04, 512, 512, 262_144, false, false, 255, false,
    );
    let rd_ok = sn_render::glyph_atlas_validate_read_r8(&ga, 0, 0, 0, 8, 16, 128);
    let rd_bad = sn_render::glyph_atlas_validate_read_r8(&ga, 0, 0, 0, 8, 16, 127);
    if p0.status != 0
        || p0.page != 0
        || p0.pinned != 1
        || p1.page != 1
        || p2.page != 2
        || p3.page != 3
        || !touched
        || ev.status != 0
        || ev.action != 3
        || ev.page != 2
        || ev.evicted_page != 2
        || ga.evictions != 1
        || !rd_ok
        || rd_bad
    {
        mismatches += 1;
    }
    ops += 8;
    (ops, mismatches)
}

pub(super) fn run_optical_soak_step() -> (u64, u64) {
    let mut ops = 0u64;
    let mut mismatches = 0u64;
    if sn_render::optical_verify() != 1 {
        mismatches += 1;
    }
    ops += 1;

    let fp = sn_render::optical_quarter_res_footprint(1_920, 1_080);
    let big = sn_render::optical_quarter_res_footprint(4_096, 4_096);
    let down = sn_render::optical_kawase_down_channel(128, 128, 128, 128, 128);
    let rgba = sn_render::optical_scrim_composite_rgba(100, 150, 200, 0x8020_4060);
    let mut st = sn_render::optical_pipeline_new();
    let _ = sn_render::optical_pipeline_set_phase_b_enabled(&mut st, true);
    let ex = sn_render::optical_pipeline_plan_pass(
        &mut st, 320, 200, 10, 10, 100, 80, 5, 10_000, 80, false, true, 10,
    );
    let purged = sn_render::optical_pipeline_on_pacing_mode_change(&mut st, 3);
    if fp.ok != 1
        || big.ok != 0
        || down != 128
        || (rgba >> 24) != 255
        || ex.outcome != 0
        || ex.pass_id != 1
        || purged == 0
        || st.allocated_bytes != 0
    {
        mismatches += 1;
    }
    ops += 6;
    (ops, mismatches)
}
