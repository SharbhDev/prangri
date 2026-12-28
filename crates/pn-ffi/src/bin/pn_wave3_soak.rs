//! Wave 3 rollback soak binary verifying `pn_seam`, `pn_core`, `pn_layout`, `pn_widgets`, `pn_render`,
//! `pn_platform`, `pn_diff`, `pn_web`, `pn_sbc`, and `pn_shell` under the `120 Hz` (`8,333 us`) frame budget with zero external dependencies.

#![deny(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use std::time::Instant;

use pn_ffi::os_fidelity::{
    OsFidelityProbeInput, build_os_fidelity_probe_report, probe_live_os_fidelity,
};
use pn_ffi::rollback::{MAX_SOAK_ITERATIONS, RollbackSoakSummary, RuntimeBackend};
use pn_ffi::wave3::{
    SrxArrU8_16, SrxArrU8_32, SrxArrU8_64, SrxArrU32_8, SrxDtnSpoolHudPod, SrxFidelityPressurePod,
    SrxFidelitySnapshotPod, SrxG14SamplePod, SrxHostCapsPod, SrxKeyChordPod,
    SrxSafetyCardColorsPod, SrxShmFrameHeader, SrxSplitRect, SrxSwatchColorsPod,
    SrxVramHeadroomPod, core as sn_core, diff as sn_diff, layout as sn_layout,
    platform as sn_platform, render as sn_render, sbc as sn_sbc, seam as sn_seam,
    shell as sn_shell, web as sn_web, widgets as sn_widgets,
};

const DEFAULT_ITERS: u32 = 500;
const BUDGET_120HZ_US: u64 = 8_333;

const fn is_invisible_or_bidi(c: char) -> bool {
    matches!(
        c,
        '\u{00AD}'
            | '\u{034F}'
            | '\u{061C}'
            | '\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{3164}'
            | '\u{FEFF}'
            | '\u{E0000}'..='\u{E007F}'
    )
}

fn sanitize_err_token(raw: &str) -> String {
    const MAX_CHARS: usize = 64;
    let mut out = String::new();
    for (idx, ch) in raw.chars().enumerate() {
        if idx >= MAX_CHARS {
            out.push_str("...");
            break;
        }
        if ch.is_control() || is_invisible_or_bidi(ch) {
            out.push_str(&format!("\\u{{{:04X}}}", ch as u32));
        } else {
            out.push(ch);
        }
    }
    out
}

fn parse_iters_value(val: &str) -> Result<u32, String> {
    if val.is_empty() || !val.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!(
            "invalid --iters value '{}'",
            sanitize_err_token(val)
        ));
    }
    let parsed = val
        .parse::<u32>()
        .map_err(|e| format!("invalid --iters value '{}': {e}", sanitize_err_token(val)))?;
    if parsed == 0 || parsed > MAX_SOAK_ITERATIONS {
        return Err(format!(
            "--iters must be in 1..={MAX_SOAK_ITERATIONS}, got {parsed}"
        ));
    }
    Ok(parsed)
}

fn parse_iters_from(raw_args: &[String]) -> Result<Option<u32>, String> {
    let mut iters: Option<u32> = None;
    let mut idx = 0usize;
    while idx < raw_args.len() {
        let arg = raw_args[idx].as_str();
        if matches!(arg, "-h" | "--help") {
            if raw_args.len() > 1 {
                return Err(format!(
                    "unexpected argument with '{arg}' (expected only --help)"
                ));
            }
            return Ok(None);
        }
        if arg == "--iters" {
            if iters.is_some() {
                return Err("duplicate --iters flag".to_owned());
            }
            let Some(val) = raw_args.get(idx + 1) else {
                return Err("missing integer argument for --iters".to_owned());
            };
            iters = Some(parse_iters_value(val)?);
            idx += 2;
        } else if let Some(val) = arg.strip_prefix("--iters=") {
            if iters.is_some() {
                return Err("duplicate --iters flag".to_owned());
            }
            iters = Some(parse_iters_value(val)?);
            idx += 1;
        } else {
            return Err(format!(
                "unknown argument '{}' (expected --iters <N>)",
                sanitize_err_token(arg)
            ));
        }
    }
    Ok(Some(iters.unwrap_or(DEFAULT_ITERS)))
}

fn parse_iters() -> Result<Option<u32>, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    parse_iters_from(&args)
}

fn run_seam_iter(iter: u32) -> (u64, u64) {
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

fn run_fidelity_probe_soak_iter(live_pod: SrxFidelitySnapshotPod, iter: u32) -> (u64, u64) {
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

fn run_core_iter(live_pod: SrxFidelitySnapshotPod, iter: u32) -> (u64, u64) {
    let mut ops = 0u64;
    let mut mismatches = 0u64;
    let (fo, fm) = run_fidelity_probe_soak_iter(live_pod, iter);
    ops = ops.saturating_add(fo);
    mismatches = mismatches.saturating_add(fm);
    if sn_core::g12_signals_verify() != 1
        || sn_core::inv_gui_08_overlay_verify() != 1
        || sn_core::ver_surf_50_tv_scc_verify() != 1
        || sn_core::fidelity_verify() != 1
    {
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

fn run_layout_iter() -> (u64, u64) {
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

fn run_widget_iter() -> (u64, u64) {
    let mut ops = 0u64;
    let mut mismatches = 0u64;
    if sn_widgets::viewport_verify() != 1
        || sn_widgets::diff_verify() != 1
        || sn_widgets::palette_verify() != 1
        || sn_widgets::safety_wallboard_verify() != 1
        || sn_widgets::editor_verify() != 1
    {
        mismatches += 1;
    }
    ops += 5;

    let mut vp = sn_widgets::viewport_new(50);
    for i in 0..10u32 {
        let h = if i % 2 == 0 { 20 } else { 10 };
        if !sn_widgets::viewport_push_line(&mut vp, h) {
            mismatches += 1;
        }
    }
    let _ = sn_widgets::viewport_scroll_by(&mut vp, 40);
    let vr = sn_widgets::viewport_visible_range(&vp);
    if vr.start_line != 2 || vr.end_line != 6 {
        mismatches += 1;
    }
    ops += 12;

    let mut diff = sn_widgets::diff_new();
    let _ = sn_widgets::diff_push_line(&mut diff, 3);
    let _ = sn_widgets::diff_push_line(&mut diff, 2);
    let _ = sn_widgets::diff_push_line(&mut diff, 1);
    let sum = sn_widgets::diff_summary(&diff);
    if sum.hunks != 1 || sum.deletions != 1 || sum.additions != 1 {
        mismatches += 1;
    }
    ops += 4;

    let mut pal = sn_widgets::palette_new(5);
    let a = sn_widgets::palette_push_empty_item(&mut pal);
    for &b in b"git_open" {
        let _ = sn_widgets::palette_append_label_byte(&mut pal, a, b);
    }
    let b = sn_widgets::palette_push_empty_item(&mut pal);
    for &ch in b"go_top" {
        let _ = sn_widgets::palette_append_label_byte(&mut pal, b, ch);
    }
    let mut q_data = [0u8; 16];
    q_data[..2].copy_from_slice(b"go");
    let q = SrxArrU8_16 { data: q_data };
    if sn_widgets::palette_filter(&mut pal, q, 2) != 2
        || sn_widgets::palette_selected_item(&pal) != a
    {
        mismatches += 1;
    }
    ops += 4;

    let mut card = sn_widgets::safety_card_new(2, true);
    if sn_widgets::safety_risk_tag_len(2) != 6
        || card.sealed != 1
        || !sn_widgets::safety_handle_escape_blocked(&mut card)
        || !sn_widgets::safety_toggle_minimize(&mut card)
        || sn_widgets::safety_handle_escape_blocked(&mut card)
    {
        mismatches += 1;
    }
    ops += 5;

    let mut ed = sn_widgets::editor_new(48, 16);
    let _ = sn_widgets::editor_push_line(&mut ed, 12, false);
    let _ = sn_widgets::editor_push_line(&mut ed, 18, true);
    let _ = sn_widgets::editor_push_line(&mut ed, 10, false);
    let _ = sn_widgets::editor_set_caret(&mut ed, 1, 0);
    let _ = sn_widgets::editor_set_ime_preedit(&mut ed, true);
    let st = sn_widgets::editor_paint_stats(&ed);
    if st.visible_lines != 3
        || st.glyph_slab_lines != 2
        || st.shaped_run_lines != 1
        || st.ime_underline_emitted != 1
        || sn_widgets::editor_record_edit(&mut ed) != 0
    {
        mismatches += 1;
    }
    ops += 7;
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

fn run_render_iter() -> (u64, u64) {
    let mut ops = 0u64;
    let mut mismatches = 0u64;
    if sn_render::pacer_verify() != 1
        || sn_render::native_pacer_verify() != 1
        || sn_render::failover_verify() != 1
        || sn_render::tile_cache_verify() != 1
    {
        mismatches += 1;
    }
    ops += 3;

    let mut p = sn_render::pacer_new(0);
    let _ = sn_render::pacer_record_present(&mut p, 1_000);
    let dl = sn_render::pacer_next_deadline_us(&p, 2_000, true);
    if sn_render::pacer_idle_timers(&p) != 0 || dl.has_deadline == 0 || dl.deadline_us != 9_333 {
        mismatches += 1;
    }
    ops += 3;

    let mut f = sn_render::failover_new();
    if sn_render::failover_on_device_lost(&mut f, 200) != 0
        || sn_render::failover_on_device_lost(&mut f, 900) != 1
        || f.session_intact == 0
    {
        mismatches += 1;
    }
    ops += 2;

    let mut c = sn_render::tile_cache_new(2, 100);
    if !sn_render::tile_cache_insert(&mut c, 1, 40)
        || !sn_render::tile_cache_insert(&mut c, 2, 40)
        || !sn_render::tile_cache_get(&mut c, 1)
        || !sn_render::tile_cache_insert(&mut c, 3, 40)
        || c.evictions != 1
        || sn_render::tile_cache_get(&mut c, 2)
    {
        mismatches += 1;
    }
    ops += 5;
    (ops, mismatches)
}

fn run_platform_iter() -> (u64, u64) {
    let mut ops = 0u64;
    let mut mismatches = 0u64;
    if sn_platform::recovery_verify() != 1
        || sn_platform::shm_verify() != 1
        || sn_platform::clipboard_verify() != 1
        || sn_platform::keymap_verify() != 1
    {
        mismatches += 1;
    }
    ops += 4;

    let mut rec = sn_platform::recovery_new(1);
    let caps = SrxHostCapsPod {
        has_display: 1,
        has_tty: 1,
        software_fallback_ok: 1,
        is_windows: 0,
    };
    let s1 = sn_platform::recovery_on_device_lost(&mut rec, 1_000, caps);
    let s2 = sn_platform::recovery_on_device_lost(&mut rec, 2_000, caps);
    let s3 = sn_platform::recovery_on_device_lost(&mut rec, 3_000, caps);
    if s1.outcome != 0 || s2.outcome != 0 || s3.outcome != 1 || s3.active_backend != 3 {
        mismatches += 1;
    }
    ops += 3;

    let mut payload = sn_platform::shm_payload_new();
    let _ = sn_platform::shm_payload_push(&mut payload, b'o');
    let _ = sn_platform::shm_payload_push(&mut payload, b'k');
    let hash = sn_platform::shm_viewport_fnv1a64(80, 24, &payload);
    let hdr = SrxShmFrameHeader {
        magic: 0x5352_5856,
        version: 1,
        generation: 2,
        cols: 80,
        rows: 24,
        payload_len: 2,
        fnv1a64: hash,
    };
    let mut reader = sn_platform::shm_reader_new();
    let _ = sn_platform::shm_reader_begin(&mut reader);
    if sn_platform::shm_reader_step(&mut reader, 64, 2, 2, hdr, &payload) != 0 {
        mismatches += 1;
    }
    ops += 2;

    let mut clip = sn_platform::clip_buf_new();
    let _ = sn_platform::clip_buf_push(&mut clip, b'a');
    let _ = sn_platform::clip_buf_push(&mut clip, b'\r');
    let _ = sn_platform::clip_buf_push(&mut clip, b'\n');
    let _ = sn_platform::clip_buf_push(&mut clip, b'b');
    let res = sn_platform::clip_quarantine_text(&clip);
    if res.status != 0 || res.out.len != 3 {
        mismatches += 1;
    }
    ops += 1;

    let km = sn_platform::keymap_with_defaults();
    let ctrl_p = SrxKeyChordPod {
        key_code: 256 + u32::from(b'p'),
        ctrl: 1,
        alt: 0,
        shift: 0,
        meta: 0,
    };
    if sn_platform::keymap_resolve(&km, 3, ctrl_p) != 0
        || sn_platform::keymap_resolve(&km, 1, ctrl_p) != 5
    {
        mismatches += 1;
    }
    ops += 2;
    (ops, mismatches)
}

fn run_diff_iter() -> (u64, u64) {
    let mut ops = 0u64;
    let mut mismatches = 0u64;
    if sn_diff::pixeldiff_verify() != 1
        || sn_diff::ppm_verify() != 1
        || sn_diff::swatch_verify() != 1
    {
        mismatches += 1;
    }
    ops += 3;

    let mut acc = sn_diff::pixeldiff_init(2, 2, 0, 0);
    let _ = sn_diff::pixeldiff_step(&mut acc, 10, 20, 30, 255, 10, 20, 30, 255);
    let _ = sn_diff::pixeldiff_step(&mut acc, 10, 20, 30, 255, 50, 20, 30, 255);
    let _ = sn_diff::pixeldiff_step(&mut acc, 10, 20, 30, 255, 10, 20, 30, 255);
    let _ = sn_diff::pixeldiff_step(&mut acc, 10, 20, 30, 255, 10, 20, 30, 255);
    let rep = sn_diff::pixeldiff_finish(&acc);
    if rep.diff_pixels != 1 || rep.bbox_x != 1 || rep.bbox_w != 1 || rep.passed != 0 {
        mismatches += 1;
    }
    let heat = sn_diff::pixeldiff_heatmap_argb(10, 20, 30, 255, 50, 20, 30, 255, 0);
    if heat != 0xFFFF_D166 {
        mismatches += 1;
    }
    ops += 7;

    let mut ppm = sn_diff::ppm_buf_new();
    for &b in b"P6\n1 1\n255\n\x0a\x14\x1e" {
        let _ = sn_diff::ppm_buf_push(&mut ppm, b);
    }
    let hdr = sn_diff::ppm_parse_header_and_hash(&ppm, 14);
    if hdr.status != 0
        || sn_diff::ppm_pixel_argb(&ppm, hdr.data_offset, hdr.width, 0, 0) != 0xFF0A_141E
    {
        mismatches += 1;
    }
    ops += 2;

    let colors = SrxSwatchColorsPod {
        bg_canvas: 0xFF0E_1116,
        bg_recessed: 0xFF15_1921,
        fg_primary: 0xFFF0_F3F8,
        fg_muted: 0xFF98_A2B3,
        border: 0xFF2B_3340,
        accent: 0xFF3E_B489,
    };
    let card = SrxSafetyCardColorsPod {
        bg: 0xFF3A_1010,
        fg: 0xFFFF_FFFF,
        border: 0xFFFF_D166,
    };
    for i in 0..24u32 {
        let op = sn_diff::swatch_sheet_op(i, colors, card, card, card, card);
        if op.valid != 1 {
            mismatches += 1;
        }
        ops += 1;
    }
    (ops, mismatches)
}

fn run_web_iter() -> (u64, u64) {
    let mut ops = 0u64;
    let mut mismatches = 0u64;
    if sn_web::web_camera_verify() != 1
        || sn_web::web_dom_verify() != 1
        || sn_web::web_security_verify() != 1
    {
        mismatches += 1;
    }
    ops += 3;

    let mut g = sn_web::camera_new();
    if sn_web::camera_request_track(&mut g, 7, true, true) != 0
        || sn_web::camera_active_count(&g) != 1
        || sn_web::camera_stop_all(&mut g) != 1
    {
        mismatches += 1;
    }
    ops += 3;

    let mut d = sn_web::dom_new();
    let _ = sn_web::dom_sync_selection(&mut d, 4, 8, 16, 9, 3);
    let _ = sn_web::dom_announce_live(&mut d, 4);
    sn_web::dom_buf_clear(&mut d);
    let _ = sn_web::dom_buf_push(&mut d, b'a');
    let _ = sn_web::dom_buf_push(&mut d, b'b');
    let mut needle = [0u8; 32];
    needle[..2].copy_from_slice(b"ab");
    let st = sn_web::dom_find_needle(&d, SrxArrU8_32 { data: needle }, 2, 4);
    if st.count != 1 || st.first_start != 0 || d.aria_seq != 1 {
        mismatches += 1;
    }
    ops += 3;

    let mut slug = [0u8; 64];
    slug[..3].copy_from_slice(b"a-1");
    if sn_web::security_validate_origin(true, true) != 0
        || sn_web::security_validate_pairing(10, false, false, SrxArrU8_64 { data: slug }, 3) != 0
        || !sn_web::security_check_bundle_budget(24_778, false, false, false)
        || !sn_web::security_check_tv_slope(1000, 2000, 72)
    {
        mismatches += 1;
    }
    ops += 4;
    (ops, mismatches)
}

fn run_sbc_iter() -> (u64, u64) {
    let mut ops = 0u64;
    let mut mismatches = 0u64;
    if sn_sbc::color_verify() != 1
        || sn_sbc::grid_verify() != 1
        || sn_sbc::input_verify() != 1
        || sn_sbc::display_verify() != 1
    {
        mismatches += 1;
    }
    ops += 4;

    let packed = sn_sbc::pack_rgb565(255, 128, 0);
    let rgb = sn_sbc::unpack_rgb565(packed);
    if rgb.r != 255 || rgb.g != 130 || rgb.b != 0 {
        mismatches += 1;
    }
    let mut pal = sn_sbc::c8_palette_new(0xFF00_0000);
    let slot = sn_sbc::c8_palette_find_or_insert(&mut pal, 0xFFFF_0000);
    if slot.status != 0 || sn_sbc::c8_palette_find_nearest(&pal, 0xFFF0_0000) != 1 {
        mismatches += 1;
    }
    ops += 4;

    let mut grid = sn_sbc::dirty_grid_new(0, 0, 10, 4);
    let _ = sn_sbc::dirty_grid_commit_flush(&mut grid);
    let _ = sn_sbc::dirty_grid_commit_flush(&mut grid);
    if !sn_sbc::dirty_grid_mark_span(&mut grid, 1, 2, 3) {
        mismatches += 1;
    }
    let dmg = sn_sbc::dirty_grid_row_damage(&grid, 1);
    if dmg.valid != 1 || dmg.x != 16 || dmg.width != 24 {
        mismatches += 1;
    }
    ops += 4;

    let mut ring = sn_sbc::focus_ring_new();
    for p in 0..4u32 {
        let _ = sn_sbc::focus_ring_push(&mut ring, p);
    }
    if !sn_sbc::focus_ring_verify_scc(&ring) || sn_sbc::focus_ring_next(&mut ring) != 1 {
        mismatches += 1;
    }
    let mut ansi = sn_sbc::ansi_buf_new();
    for &b in b"\x1b[A\r\n" {
        let _ = sn_sbc::ansi_buf_push(&mut ansi, b);
    }
    let keys = sn_sbc::ansi_decode_keys(&ansi);
    if keys.len != 2 || keys.kinds.data[0] != 7 || keys.kinds.data[1] != 2 {
        mismatches += 1;
    }
    ops += 3;

    let verdict = sn_sbc::g14_evaluate_budget(SrxG14SamplePod {
        idle_rss_bytes: 20_000_000,
        width: 1280,
        height: 720,
        dormant_cpu_millipct: 200,
        idle_timers: 0,
        busy_write_rejects: 0,
    });
    let mut swap = sn_sbc::swap_state_new();
    if verdict.passed != 1 || !sn_sbc::swap_present(&mut swap, 1) {
        mismatches += 1;
    }
    ops += 2;
    (ops, mismatches)
}

fn run_shell_iter() -> (u64, u64) {
    let mut ops = 0u64;
    let mut mismatches = 0u64;
    if sn_shell::posture_verify() != 1
        || sn_shell::modals_verify() != 1
        || sn_shell::workbench_verify() != 1
        || sn_shell::gates_verify() != 1
    {
        mismatches += 1;
    }
    ops += 4;

    let mut posture = sn_shell::posture_new();
    let _ = sn_shell::posture_set_egress(&mut posture, 1);
    let _ = sn_shell::posture_set_radio(&mut posture, true);
    let dtn = sn_shell::posture_set_dtn(
        &mut posture,
        SrxDtnSpoolHudPod {
            queued_bundles: 1,
            control_bundles: 2,
            bulk_bundles: 3,
            tombstones: 1,
            transport: 1,
        },
    );
    if dtn.queued_bundles != 5 || dtn.transport != 1 {
        mismatches += 1;
    }
    let _ = sn_shell::posture_set_egress(&mut posture, 0);
    if posture.radio_active != 0 || posture.dtn.transport != 0 {
        mismatches += 1;
    }
    ops += 4;

    let mut modals = sn_shell::modals_new(1280, 720);
    if !sn_shell::modals_open_optical(&mut modals, true, true, 4, true, true)
        || !sn_shell::modals_dismiss_optical(&mut modals)
    {
        mismatches += 1;
    }
    ops += 2;

    let mut wb = sn_shell::workbench_new(1280, 720, 1);
    let first = sn_shell::workbench_step_frame(&mut wb);
    let _ = sn_shell::workbench_record_edit(&mut wb, 1);
    let second = sn_shell::workbench_step_frame(&mut wb);
    if first.painted != 1 || second.dirty_panes != 1 || second.untouched_panes != 3 {
        mismatches += 1;
    }
    ops += 3;

    let mut gs = sn_shell::gate_suite_new(22);
    for g in 0..22u32 {
        let _ = sn_shell::gate_suite_record(&mut gs, g, true, false);
    }
    if sn_shell::gate_suite_verdict(&gs).all_passed != 1 {
        mismatches += 1;
    }
    ops += 1;
    (ops, mismatches)
}

fn main() {
    let backend = match RuntimeBackend::from_env_or(RuntimeBackend::DualVerify) {
        Ok(b) => b,
        Err(err) => {
            eprintln!("pn-wave3-soak error: {err}");
            std::process::exit(1);
        }
    };
    let iters = match parse_iters() {
        Ok(Some(n)) => n,
        Ok(None) => {
            println!("Usage: pn-wave3-soak [--iters <1..={MAX_SOAK_ITERATIONS}>]");
            return;
        }
        Err(err) => {
            eprintln!("pn-wave3-soak error: {err}");
            std::process::exit(1);
        }
    };

    let mut samples_us = Vec::with_capacity(iters as usize);
    let mut seam_ops = 0u64;
    let mut core_ops = 0u64;
    let mut layout_ops = 0u64;
    let mut widget_ops = 0u64;
    let mut render_ops = 0u64;
    let mut platform_ops = 0u64;
    let mut diff_ops = 0u64;
    let mut web_ops = 0u64;
    let mut sbc_ops = 0u64;
    let mut shell_ops = 0u64;
    let mut mismatches = 0u64;

    // Capture live host OS snapshot once outside the timed loop so subprocess probes
    // never skew the 120 Hz per-iteration p99 frame budget.
    let live_report = probe_live_os_fidelity(0, 0);
    let live_json = live_report.to_json();
    if !live_json.contains("\"health\":{") || live_json.chars().any(char::is_control) {
        mismatches = mismatches.saturating_add(1);
    }

    for i in 0..iters {
        let start = Instant::now();
        let (so, sm) = run_seam_iter(i);
        let (co, cm) = run_core_iter(live_report.snapshot, i);
        let (lo, lm) = run_layout_iter();
        let (wo, wm) = run_widget_iter();
        let (ro, rm) = run_render_iter();
        let (po, pm) = run_platform_iter();
        let (dfo, dfm) = run_diff_iter();
        let (bo, bm) = run_web_iter();
        let (sbo, sbm) = run_sbc_iter();
        let (sho, shm) = run_shell_iter();
        seam_ops = seam_ops.saturating_add(so);
        core_ops = core_ops.saturating_add(co);
        layout_ops = layout_ops.saturating_add(lo);
        widget_ops = widget_ops.saturating_add(wo);
        render_ops = render_ops.saturating_add(ro);
        platform_ops = platform_ops.saturating_add(po);
        diff_ops = diff_ops.saturating_add(dfo);
        web_ops = web_ops.saturating_add(bo);
        sbc_ops = sbc_ops.saturating_add(sbo);
        shell_ops = shell_ops.saturating_add(sho);
        mismatches = mismatches
            .saturating_add(sm)
            .saturating_add(cm)
            .saturating_add(lm)
            .saturating_add(wm)
            .saturating_add(rm)
            .saturating_add(pm)
            .saturating_add(dfm)
            .saturating_add(bm)
            .saturating_add(sbm)
            .saturating_add(shm);
        let elapsed_us = start.elapsed().as_micros().min(u128::from(u64::MAX)) as u64;
        samples_us.push(elapsed_us);
    }

    samples_us.sort_unstable();
    let p99_idx = samples_us.len().saturating_mul(99) / 100;
    let p99_us = samples_us
        .get(p99_idx)
        .copied()
        .or_else(|| samples_us.last().copied())
        .unwrap_or(0);
    let passed = mismatches == 0 && p99_us < BUDGET_120HZ_US;

    let summary = RollbackSoakSummary {
        backend,
        iterations: iters,
        seam_ops,
        core_ops,
        layout_ops,
        widget_ops,
        render_ops,
        platform_ops,
        diff_ops,
        web_ops,
        sbc_ops,
        shell_ops,
        mismatches,
        p99_us,
        budget_us: BUDGET_120HZ_US,
        passed,
    };
    println!("{}", summary.to_json());
    if !passed {
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::{DEFAULT_ITERS, MAX_SOAK_ITERATIONS, parse_iters_from};

    fn s(items: &[&str]) -> Vec<String> {
        items.iter().map(|v| (*v).to_owned()).collect()
    }

    #[test]
    fn parses_valid_default_flag_and_help() {
        assert_eq!(parse_iters_from(&s(&[])), Ok(Some(DEFAULT_ITERS)));
        assert_eq!(parse_iters_from(&s(&["--iters", "42"])), Ok(Some(42)));
        assert_eq!(parse_iters_from(&s(&["--iters=99"])), Ok(Some(99)));
        assert_eq!(parse_iters_from(&s(&["--help"])), Ok(None));
        assert_eq!(parse_iters_from(&s(&["-h"])), Ok(None));
    }

    #[test]
    fn rejects_duplicate_out_of_range_signed_and_trailing_help_args() {
        assert!(parse_iters_from(&s(&["--iters", "10", "--iters", "20"])).is_err());
        assert!(parse_iters_from(&s(&["--iters=10", "--iters=20"])).is_err());
        assert!(parse_iters_from(&s(&["--iters", "0"])).is_err());
        assert!(parse_iters_from(&s(&["--iters", "+10"])).is_err());
        assert!(parse_iters_from(&s(&["--iters="])).is_err());
        let over = (MAX_SOAK_ITERATIONS + 1).to_string();
        assert!(parse_iters_from(&s(&["--iters", &over])).is_err());
        assert!(parse_iters_from(&s(&["--help", "extra"])).is_err());
    }

    #[test]
    fn sanitizes_control_and_bidi_characters_in_error_messages() {
        let err = match parse_iters_from(&s(&["\x1b[31m\u{202E}bad"])) {
            Err(e) => e,
            Ok(other) => panic!("expected error, got {other:?}"),
        };
        assert!(!err.contains('\x1b'));
        assert!(!err.contains('\u{202E}'));
        assert!(err.contains("\\u{001B}"));
        assert!(err.contains("\\u{202E}"));
    }

    #[test]
    fn fidelity_probe_soak_iter_passes_zero_mismatches() {
        let live = super::probe_live_os_fidelity(0, 0);
        let (ops, mismatches) = super::run_fidelity_probe_soak_iter(live.snapshot, 0);
        assert!(ops >= 10, "expected >= 10 fidelity soak ops, got {ops}");
        assert_eq!(mismatches, 0, "expected zero fidelity soak mismatches");
    }
}
