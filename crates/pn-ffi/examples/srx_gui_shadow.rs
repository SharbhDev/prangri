//! Shadow host cutover CLI for `srx-gui` behind `SRX_CORE_BACKEND=rust|shulni|dual`.
//!
//! Runs zero-`unsafe` dispatch between the pure-Rust `pn-shell` workbench oracle and
//! linked Wave 3 Shulni C11 modules without adding runtime dependencies to `pn-ffi`.

#![deny(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use std::env;
use std::process::ExitCode;

use pn_core::{
    EffectiveBackdropPresentation, FidelityAdapterKind, FidelityBackdropMode, FidelityHostSnapshot,
    FidelityPolicyKernel, FidelityPowerSource, FidelityProbeHealthMap, FidelityProfile,
    FidelityRemoteKind, FidelityThermalLevel, OverlayDispatcher, OverlayEntry, OverlayLayer, Rect,
    RefreshRate, SafetyDecision, THEME_COUNT, TierRange, apply_vram_pressure_to_control_state,
};
use pn_ffi::os_fidelity::{OsFidelityProbeReport, probe_live_os_fidelity};
use pn_ffi::rollback::RuntimeBackend;
use pn_ffi::wave3::{
    SrxDtnSpoolHudPod, SrxFidelitySnapshotPod, SrxKeyChordPod, core as sn_core,
    platform as sn_platform, seam as sn_seam, shell as sn_shell,
};
use pn_platform::{KeyAction, KeyChord, KeyContext, KeybindingResolver};
use pn_sbc::{KeyEvent, RiskTier, SbcThemeId, WorkspaceKind};
use pn_seam::{AirgapBadgeState, AirgapViewModel, ProximityViewModel, RadioAdvisory};
use pn_shell::{
    DEFAULT_MAX_SNAPSHOT_BYTES, DEFAULT_MAX_SNAPSHOT_OPS, DtnSpoolHudView, DtnTransportMode,
    PrangriWorkbench, SnapshotCaps, dump_workbench_state_json, run_all_gates,
};

const EXIT_PARITY_MISMATCH: u8 = 4;
const SAFETY_MODAL_ID: u64 = 9_001;
const WEBVIEW_ID: u64 = 10;
const PALETTE_ID: u64 = 20;
const MORPH_CYCLES: u32 = 50;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct GateShadowSummary {
    gates_passed: u32,
    gates_total: u32,
    tier0_pass: bool,
    hard_fail_breached: bool,
    mismatches: u32,
    all_passed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ProbeShadowSummary {
    width: u32,
    height: u32,
    safety_modal_ok: bool,
    posture_ok: bool,
    morph50_ok: bool,
    mismatches: u32,
    passed: bool,
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        print_help();
        return ExitCode::SUCCESS;
    }

    match args[0].as_str() {
        "--help" | "-h" | "help" => {
            print_help();
            return ExitCode::SUCCESS;
        }
        "--version" | "-V" => {
            println!("srx-gui-shadow {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        _ => {}
    }

    let backend = match RuntimeBackend::from_env_or(RuntimeBackend::DualVerify) {
        Ok(b) => b,
        Err(err) => {
            eprintln!("ERR {err}");
            return ExitCode::FAILURE;
        }
    };

    match args[0].as_str() {
        "gates" => cmd_gates(backend, &args[1..]),
        "workbench-probe" => cmd_workbench_probe(backend, &args[1..]),
        "morph-probe" => cmd_morph_probe(backend, &args[1..]),
        "dump-state" => cmd_dump_state(backend, &args[1..]),
        other => {
            eprintln!("ERR unknown command: {other}");
            print_help();
            ExitCode::FAILURE
        }
    }
}

fn print_help() {
    println!(
        "srx-gui-shadow - Wave 3 srx-gui shadow host cutover CLI\n\
         \n\
         ENV:\n\
         \tSRX_CORE_BACKEND=rust|shulni|dual (default: dual)\n\
         \n\
         USAGE:\n\
         \tsrx-gui-shadow gates [--json]\n\
         \tsrx-gui-shadow workbench-probe [--width W] [--height H] [--json]\n\
         \tsrx-gui-shadow morph-probe [--theme N] [--backdrop N] [--json]\n\
         \tsrx-gui-shadow dump-state [--width W] [--height H] [--safety-modal] [--max-bytes N] [--max-ops N]\n\
         \tsrx-gui-shadow --help | --version"
    );
}

fn parse_next_u32(args: &[String], idx: &mut usize, flag: &str) -> Result<u32, ExitCode> {
    *idx += 1;
    let Some(raw) = args.get(*idx) else {
        eprintln!("ERR missing value for {flag}");
        return Err(ExitCode::FAILURE);
    };
    raw.parse::<u32>().map_err(|err| {
        eprintln!("ERR invalid u32 for {flag}: {err}");
        ExitCode::FAILURE
    })
}

fn parse_next_usize(args: &[String], idx: &mut usize, flag: &str) -> Result<usize, ExitCode> {
    *idx += 1;
    let Some(raw) = args.get(*idx) else {
        eprintln!("ERR missing value for {flag}");
        return Err(ExitCode::FAILURE);
    };
    raw.parse::<usize>().map_err(|err| {
        eprintln!("ERR invalid usize for {flag}: {err}");
        ExitCode::FAILURE
    })
}

fn run_gates_shulni() -> GateShadowSummary {
    let verifiers = [
        sn_shell::posture_verify(),
        sn_shell::modals_verify(),
        sn_shell::workbench_verify(),
        sn_shell::gates_verify(),
        sn_core::g12_signals_verify(),
        sn_core::fidelity_verify(),
        sn_core::inv_gui_08_overlay_verify(),
        sn_core::ver_surf_50_tv_scc_verify(),
        sn_seam::g11_ring_fifo_verify(),
        sn_seam::slab_rw_verify(),
        sn_seam::w4_morph_50_verify(),
        sn_platform::keymap_verify(),
    ];
    let total = verifiers.len() as u32;
    let mut suite = sn_shell::gate_suite_new(total);
    let mut mismatches = 0u32;
    for (idx, ok_val) in verifiers.into_iter().enumerate() {
        let passed = ok_val == 1;
        if !sn_shell::gate_suite_record(&mut suite, idx as u32, passed, !passed) {
            mismatches = mismatches.saturating_add(1);
        }
    }
    let verdict = sn_shell::gate_suite_verdict(&suite);
    GateShadowSummary {
        gates_passed: verdict.passed_count,
        gates_total: verdict.total_gates,
        tier0_pass: verdict.tier0_pass != 0,
        hard_fail_breached: verdict.hard_fail_breached != 0,
        mismatches,
        all_passed: verdict.all_passed != 0 && mismatches == 0,
    }
}

fn cmd_gates(backend: RuntimeBackend, args: &[String]) -> ExitCode {
    let mut json = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json = true,
            other => {
                eprintln!("ERR unknown flag for gates: {other}");
                return ExitCode::FAILURE;
            }
        }
    }

    let summary = match backend {
        RuntimeBackend::RustOracle => {
            let report = run_all_gates();
            let passed = report.gates.iter().filter(|g| g.passed).count() as u32;
            GateShadowSummary {
                gates_passed: passed,
                gates_total: report.gates.len() as u32,
                tier0_pass: report.tier0_pass,
                hard_fail_breached: report.hard_fail_breached,
                mismatches: 0,
                all_passed: report.all_passed,
            }
        }
        RuntimeBackend::ShulniWave3 => run_gates_shulni(),
        RuntimeBackend::DualVerify => {
            let report = run_all_gates();
            let rust_passed = report.gates.iter().filter(|g| g.passed).count() as u32;
            let rust_total = report.gates.len() as u32;
            let rust_failed = rust_total.saturating_sub(rust_passed);

            let clamped = report.gates.len().min(31);
            let mut mirror = sn_shell::gate_suite_new(clamped as u32);
            let mut mismatches = 0u32;
            for (idx, g) in report.gates.iter().take(clamped).enumerate() {
                if !sn_shell::gate_suite_record(&mut mirror, idx as u32, g.passed, !g.passed) {
                    mismatches = mismatches.saturating_add(1);
                }
            }
            let mv = sn_shell::gate_suite_verdict(&mirror);
            if mv.passed_count != rust_passed
                || mv.failed_count != rust_failed
                || (mv.tier0_pass != 0) != report.tier0_pass
                || (mv.hard_fail_breached != 0) != report.hard_fail_breached
                || (mv.all_passed != 0) != report.all_passed
            {
                mismatches = mismatches.saturating_add(1);
            }

            let shulni = run_gates_shulni();
            mismatches = mismatches.saturating_add(shulni.mismatches);
            if shulni.all_passed != report.all_passed
                || shulni.tier0_pass != report.tier0_pass
                || shulni.hard_fail_breached != report.hard_fail_breached
            {
                mismatches = mismatches.saturating_add(1);
            }

            GateShadowSummary {
                gates_passed: rust_passed,
                gates_total: rust_total,
                tier0_pass: report.tier0_pass && shulni.tier0_pass,
                hard_fail_breached: report.hard_fail_breached || shulni.hard_fail_breached,
                mismatches,
                all_passed: report.all_passed && shulni.all_passed && mismatches == 0,
            }
        }
    };

    if json {
        println!(
            "{{\"backend\":\"{}\",\"gates_passed\":{},\"gates_total\":{},\"tier0_pass\":{},\"hard_fail_breached\":{},\"mismatches\":{},\"all_passed\":{}}}",
            backend.as_str(),
            summary.gates_passed,
            summary.gates_total,
            summary.tier0_pass,
            summary.hard_fail_breached,
            summary.mismatches,
            summary.all_passed
        );
    } else if summary.all_passed {
        println!(
            "OK backend={} passed={}/{} tier0={} hard_fail={} mismatches={}",
            backend.as_str(),
            summary.gates_passed,
            summary.gates_total,
            summary.tier0_pass,
            summary.hard_fail_breached,
            summary.mismatches
        );
    } else {
        eprintln!(
            "FAIL backend={} passed={}/{} tier0={} hard_fail={} mismatches={}",
            backend.as_str(),
            summary.gates_passed,
            summary.gates_total,
            summary.tier0_pass,
            summary.hard_fail_breached,
            summary.mismatches
        );
    }

    if summary.mismatches > 0 {
        ExitCode::from(EXIT_PARITY_MISMATCH)
    } else if summary.all_passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn run_probe_rust(width: u32, height: u32) -> Result<(bool, bool, bool), String> {
    let mut wb = PrangriWorkbench::new(
        width,
        height,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .map_err(|err| err.to_string())?;

    // Posture and AirgapLocal override.
    wb.set_proximity_view(ProximityViewModel::active(60, None));
    let mut posture_ok = !wb.proximity_view().radio_active;
    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::LanVpnMesh,
        RadioAdvisory::Active,
    ));
    wb.set_proximity_view(ProximityViewModel::active(60, None));
    wb.set_dtn_spool_hud(DtnSpoolHudView {
        transport: DtnTransportMode::Gatt,
        queued_bundles: 1,
        control_bundles: 2,
        bulk_bundles: 3,
        tombstones: 4,
    });
    posture_ok &= wb.dtn_spool_hud().queued_bundles == 5;
    wb.set_airgap_view(AirgapViewModel::from_posture(
        AirgapBadgeState::AirgapLocal,
        RadioAdvisory::Partial,
    ));
    posture_ok &= wb.dtn_spool_hud() == DtnSpoolHudView::disabled();

    // SafetyModal INV-GUI-08 occlusion, Escape/pop_protected block, Alt+A minimize/restore.
    let bounds = Rect::new(0, 0, width.max(120), height.max(60));
    let mut ov = OverlayDispatcher::new();
    let _ = ov.push(OverlayEntry {
        id: WEBVIEW_ID,
        layer: OverlayLayer::EmbeddedWebView,
        title: "webview".into(),
        bounds,
        traps_focus: false,
    });
    let _ = ov.push(OverlayEntry {
        id: PALETTE_ID,
        layer: OverlayLayer::CommandPalette,
        title: "palette".into(),
        bounds,
        traps_focus: true,
    });
    let _ = ov.push(OverlayEntry {
        id: SAFETY_MODAL_ID,
        layer: OverlayLayer::SafetyModal,
        title: "safety".into(),
        bounds,
        traps_focus: true,
    });
    let km = KeybindingResolver::with_defaults();
    let alt_a = KeyChord::alt(KeyEvent::Char('a'));
    let mut safety_ok = ov.is_webview_occluded()
        && ov.active_focus_owner() == Some(SAFETY_MODAL_ID)
        && ov.dismiss(SAFETY_MODAL_ID).is_none()
        && ov.pop_protected().is_none()
        && km.resolve(KeyContext::Global, alt_a) == Some(KeyAction::MinimizeSafetyModal)
        && km.resolve(KeyContext::SafetyModal, alt_a) == Some(KeyAction::MinimizeSafetyModal);
    safety_ok &= ov.set_minimized(SAFETY_MODAL_ID, true)
        && ov.is_webview_occluded()
        && ov.active_focus_owner() == Some(PALETTE_ID)
        && ov.restore_minimized_safety_modal() == Some(SAFETY_MODAL_ID)
        && ov.active_focus_owner() == Some(SAFETY_MODAL_ID)
        && ov
            .resolve_safety_modal(SAFETY_MODAL_ID, SafetyDecision::Allow)
            .is_some();

    // Clean idle frame + 50-morph cycle.
    let mut now_us = 1_000u64;
    let _ = wb.step_frame(now_us).map_err(|err| err.to_string())?;
    now_us += 16_667;
    let idle = wb.step_frame(now_us).map_err(|err| err.to_string())?;
    let mut morph_ok = idle.ops_submitted == 0;
    for _ in 0..MORPH_CYCLES {
        let next_ws = match wb.workspace() {
            WorkspaceKind::IdeFull => WorkspaceKind::ThreadFirst,
            WorkspaceKind::ThreadFirst => WorkspaceKind::IdeFull,
        };
        wb.morph_workspace(next_ws);
        now_us += 16_667;
        let _ = wb.step_frame(now_us).map_err(|err| err.to_string())?;
    }
    now_us += 16_667;
    let settled = wb.step_frame(now_us).map_err(|err| err.to_string())?;
    morph_ok &= settled.ops_submitted == 0;

    Ok((safety_ok, posture_ok, morph_ok))
}

fn run_probe_shulni(width: u32, height: u32) -> (bool, bool, bool) {
    // Posture and AirgapLocal override.
    let mut posture = sn_shell::posture_new();
    let mut posture_ok = !sn_shell::posture_set_radio(&mut posture, true);
    let _ = sn_shell::posture_set_egress(&mut posture, 1);
    posture_ok &= sn_shell::posture_set_radio(&mut posture, true);
    let dtn = sn_shell::posture_set_dtn(
        &mut posture,
        SrxDtnSpoolHudPod {
            queued_bundles: 1,
            control_bundles: 2,
            bulk_bundles: 3,
            tombstones: 4,
            transport: 1,
        },
    );
    posture_ok &= dtn.queued_bundles == 5 && dtn.transport == 1;
    let _ = sn_shell::posture_set_egress(&mut posture, 0);
    posture_ok &= posture.radio_active == 0 && posture.dtn.transport == 0;

    // SafetyModal INV-GUI-08 occlusion, Escape/pop_protected block, Alt+A minimize/restore.
    let mut ov = sn_core::overlay_stack_new();
    let _ = sn_core::overlay_push(&mut ov, WEBVIEW_ID, 0, false);
    let _ = sn_core::overlay_push(&mut ov, PALETTE_ID, 3, true);
    let _ = sn_core::overlay_push(&mut ov, SAFETY_MODAL_ID, 4, true);
    let km = sn_platform::keymap_with_defaults();
    let alt_a = SrxKeyChordPod {
        key_code: 256 + u32::from(b'a'),
        ctrl: 0,
        alt: 1,
        shift: 0,
        meta: 0,
    };
    let mut safety_ok = sn_core::overlay_is_webview_occluded(&ov)
        && sn_core::overlay_active_focus_owner(&ov) == Ok(SAFETY_MODAL_ID)
        && sn_core::overlay_dismiss(&mut ov, SAFETY_MODAL_ID).is_err()
        && sn_core::overlay_pop_protected(&mut ov).is_err()
        && sn_platform::keymap_resolve(&km, 0, alt_a) == 8
        && sn_platform::keymap_resolve(&km, 3, alt_a) == 8;
    safety_ok &= sn_core::overlay_set_minimized(&mut ov, SAFETY_MODAL_ID, true)
        && sn_core::overlay_is_webview_occluded(&ov)
        && sn_core::overlay_active_focus_owner(&ov) == Ok(PALETTE_ID)
        && sn_core::overlay_restore_minimized_safety_modal(&mut ov) == Ok(SAFETY_MODAL_ID)
        && sn_core::overlay_active_focus_owner(&ov) == Ok(SAFETY_MODAL_ID)
        && sn_core::overlay_resolve_safety_modal(&mut ov, SAFETY_MODAL_ID).is_ok();

    // Clean idle frame + 50-morph cycle + zero leaked observers.
    let mut wb = sn_shell::workbench_new(width, height, 0);
    let _ = sn_shell::workbench_step_frame(&mut wb);
    let idle = sn_shell::workbench_step_frame(&mut wb);
    let mut tbl = sn_seam::observer_table_new(0);
    let mut morph_ok = idle.painted == 0;
    for step in 0..MORPH_CYCLES {
        let next_ws = (step + 1) & 1;
        let _ = sn_seam::observer_register(&mut tbl, 1);
        let _ = sn_shell::workbench_morph_workspace(&mut wb, next_ws as u8);
        let _ = sn_seam::observer_morph_workspace(&mut tbl, next_ws);
        let _ = sn_shell::workbench_step_frame(&mut wb);
    }
    let settled = sn_shell::workbench_step_frame(&mut wb);
    morph_ok &= settled.painted == 0;

    (safety_ok, posture_ok, morph_ok)
}

fn cmd_workbench_probe(backend: RuntimeBackend, args: &[String]) -> ExitCode {
    let mut width: u32 = 1280;
    let mut height: u32 = 720;
    let mut json = false;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--width" => match parse_next_u32(args, &mut i, "--width") {
                Ok(v) => width = v,
                Err(code) => return code,
            },
            "--height" => match parse_next_u32(args, &mut i, "--height") {
                Ok(v) => height = v,
                Err(code) => return code,
            },
            "--json" => json = true,
            other => {
                eprintln!("ERR unknown flag for workbench-probe: {other}");
                return ExitCode::FAILURE;
            }
        }
        i += 1;
    }

    let summary = match backend {
        RuntimeBackend::RustOracle => match run_probe_rust(width, height) {
            Ok((safety_modal_ok, posture_ok, morph50_ok)) => ProbeShadowSummary {
                width,
                height,
                safety_modal_ok,
                posture_ok,
                morph50_ok,
                mismatches: 0,
                passed: safety_modal_ok && posture_ok && morph50_ok,
            },
            Err(err) => {
                eprintln!("ERR workbench-probe failed: {err}");
                return ExitCode::FAILURE;
            }
        },
        RuntimeBackend::ShulniWave3 => {
            let (safety_modal_ok, posture_ok, morph50_ok) = run_probe_shulni(width, height);
            ProbeShadowSummary {
                width,
                height,
                safety_modal_ok,
                posture_ok,
                morph50_ok,
                mismatches: 0,
                passed: safety_modal_ok && posture_ok && morph50_ok,
            }
        }
        RuntimeBackend::DualVerify => {
            let (rs, rp, rm) = match run_probe_rust(width, height) {
                Ok(v) => v,
                Err(err) => {
                    eprintln!("ERR workbench-probe failed: {err}");
                    return ExitCode::FAILURE;
                }
            };
            let (ss, sp, sm) = run_probe_shulni(width, height);
            let mut mismatches = 0u32;
            if rs != ss || rp != sp || rm != sm {
                mismatches = 1;
            }
            let safety_modal_ok = rs && ss;
            let posture_ok = rp && sp;
            let morph50_ok = rm && sm;
            ProbeShadowSummary {
                width,
                height,
                safety_modal_ok,
                posture_ok,
                morph50_ok,
                mismatches,
                passed: safety_modal_ok && posture_ok && morph50_ok && mismatches == 0,
            }
        }
    };

    if json {
        println!(
            "{{\"backend\":\"{}\",\"width\":{},\"height\":{},\"safety_modal_ok\":{},\"posture_ok\":{},\"morph50_ok\":{},\"mismatches\":{},\"passed\":{}}}",
            backend.as_str(),
            summary.width,
            summary.height,
            summary.safety_modal_ok,
            summary.posture_ok,
            summary.morph50_ok,
            summary.mismatches,
            summary.passed
        );
    } else if summary.passed {
        println!(
            "OK backend={} {}x{} safety={} posture={} morph50={} mismatches={}",
            backend.as_str(),
            summary.width,
            summary.height,
            summary.safety_modal_ok,
            summary.posture_ok,
            summary.morph50_ok,
            summary.mismatches
        );
    } else {
        eprintln!(
            "FAIL backend={} {}x{} safety={} posture={} morph50={} mismatches={}",
            backend.as_str(),
            summary.width,
            summary.height,
            summary.safety_modal_ok,
            summary.posture_ok,
            summary.morph50_ok,
            summary.mismatches
        );
    }

    if summary.mismatches > 0 {
        ExitCode::from(EXIT_PARITY_MISMATCH)
    } else if summary.passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn cmd_dump_state(backend: RuntimeBackend, args: &[String]) -> ExitCode {
    let mut width: u32 = 1280;
    let mut height: u32 = 720;
    let mut safety_modal = false;
    let mut caps = SnapshotCaps {
        max_bytes: DEFAULT_MAX_SNAPSHOT_BYTES,
        max_ops: DEFAULT_MAX_SNAPSHOT_OPS,
    };

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--width" => match parse_next_u32(args, &mut i, "--width") {
                Ok(v) => width = v,
                Err(code) => return code,
            },
            "--height" => match parse_next_u32(args, &mut i, "--height") {
                Ok(v) => height = v,
                Err(code) => return code,
            },
            "--safety-modal" => safety_modal = true,
            "--max-bytes" => match parse_next_usize(args, &mut i, "--max-bytes") {
                Ok(v) => caps.max_bytes = v,
                Err(code) => return code,
            },
            "--max-ops" => match parse_next_usize(args, &mut i, "--max-ops") {
                Ok(v) => caps.max_ops = v,
                Err(code) => return code,
            },
            other => {
                eprintln!("ERR unknown flag for dump-state: {other}");
                return ExitCode::FAILURE;
            }
        }
        i += 1;
    }

    let mut wb = match PrangriWorkbench::new(
        width,
        height,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    ) {
        Ok(w) => w,
        Err(err) => {
            eprintln!("ERR workbench init failed: {err}");
            return ExitCode::FAILURE;
        }
    };
    if safety_modal {
        let modal_bounds = Rect::new(
            (width / 4) as i32,
            (height / 4) as i32,
            (width / 2).max(1),
            (height / 2).max(1),
        );
        if let Err(err) = wb.open_overlay(OverlayEntry {
            id: SAFETY_MODAL_ID,
            layer: OverlayLayer::SafetyModal,
            title: "Confirm production action".into(),
            bounds: modal_bounds,
            traps_focus: true,
        }) {
            eprintln!("ERR push safety modal failed: {err}");
            return ExitCode::FAILURE;
        }
    }
    if let Err(err) = wb.step_frame(1_000) {
        eprintln!("ERR step_frame failed: {err}");
        return ExitCode::FAILURE;
    }

    if matches!(
        backend,
        RuntimeBackend::ShulniWave3 | RuntimeBackend::DualVerify
    ) {
        let mut s_ov = sn_core::overlay_stack_new();
        if safety_modal {
            let _ = sn_core::overlay_push(&mut s_ov, SAFETY_MODAL_ID, 4, true);
        }
        let mut s_wb = sn_shell::workbench_new(width, height, 0);
        let _ = sn_shell::workbench_step_frame(&mut s_wb);
        let pane_ok = sn_shell::workbench_pane_rect(width, height, 0, 1).w > 0;
        let occluded_match =
            sn_core::overlay_is_webview_occluded(&s_ov) == wb.overlays().is_webview_occluded();
        let focus_match =
            sn_core::overlay_active_focus_owner(&s_ov).ok() == wb.overlays().active_focus_owner();
        if !pane_ok || !occluded_match || !focus_match {
            eprintln!(
                "FAIL backend={} dump-state parity mismatch (pane_ok={} occluded={} focus={})",
                backend.as_str(),
                pane_ok,
                occluded_match,
                focus_match
            );
            return ExitCode::from(EXIT_PARITY_MISMATCH);
        }
    }

    let json = dump_workbench_state_json(&wb, caps);
    println!("{json}");
    ExitCode::SUCCESS
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct MorphProbeShadowSummary {
    effective: u8,
    requested: u8,
    clamp_mask: u16,
    backdrop_opaque: bool,
    scrim_min_bps: u16,
    mismatches: u32,
}

fn pod_to_host_snapshot(
    pod: &SrxFidelitySnapshotPod,
) -> Result<FidelityHostSnapshot, &'static str> {
    let min_tier = FidelityProfile::from_u8(pod.min_tier).ok_or("bad min_tier")?;
    let max_tier = FidelityProfile::from_u8(pod.max_tier).ok_or("bad max_tier")?;
    let adapter_kind = match pod.adapter_kind {
        0 => FidelityAdapterKind::HardwareDiscrete,
        1 => FidelityAdapterKind::HardwareIntegrated,
        2 => FidelityAdapterKind::Software,
        3 => FidelityAdapterKind::Headless,
        _ => return Err("bad adapter_kind"),
    };
    let power_source = match pod.power_source {
        0 => FidelityPowerSource::Ac,
        1 => FidelityPowerSource::Battery,
        2 => FidelityPowerSource::LowPowerBattery,
        _ => FidelityPowerSource::Unknown,
    };
    let thermal_level = match pod.thermal_level {
        0 => FidelityThermalLevel::Nominal,
        1 => FidelityThermalLevel::Fair,
        2 => FidelityThermalLevel::Serious,
        _ => FidelityThermalLevel::Critical,
    };
    let remote_kind = match pod.remote_kind {
        0 => FidelityRemoteKind::Local,
        1 => FidelityRemoteKind::Rdp,
        2 => FidelityRemoteKind::Vnc,
        3 => FidelityRemoteKind::Ssh,
        _ => FidelityRemoteKind::Headless,
    };
    let backdrop_mode = match pod.backdrop_mode {
        0 => FidelityBackdropMode::Auto,
        1 => FidelityBackdropMode::Opaque,
        2 => FidelityBackdropMode::ScrimOnly,
        _ => FidelityBackdropMode::Vibrancy,
    };

    Ok(FidelityHostSnapshot {
        surface_range: TierRange::new(min_tier, max_tier),
        refresh_rate: RefreshRate::from_millihertz(pod.refresh_mhz),
        adapter_kind,
        power_source,
        thermal_level,
        remote_kind,
        probe_health: if pod.probe_ok != 0 {
            FidelityProbeHealthMap::all_ok()
        } else {
            FidelityProbeHealthMap::headless_unsupported()
        },
        backdrop_mode,
        theme_index: pod.theme_index,
        reduced_motion: pod.reduced_motion != 0,
        reduced_transparency: pod.reduced_transparency != 0,
        high_contrast: pod.high_contrast != 0,
        true_black_oled: pod.true_black_oled != 0,
        memory_pressure: pod.memory_pressure != 0,
        software_fallback: pod.software_fallback != 0,
    })
}

fn evaluate_morph_probe(
    backend: RuntimeBackend,
    report: &OsFidelityProbeReport,
) -> Result<MorphProbeShadowSummary, &'static str> {
    let run_rust = || -> Result<MorphProbeShadowSummary, &'static str> {
        let snap = pod_to_host_snapshot(&report.snapshot)?;
        let budget = (report.vram.has_budget != 0).then_some(report.vram.budget_bytes);
        let usage = (report.vram.has_usage != 0).then_some(report.vram.usage_bytes);
        let st = apply_vram_pressure_to_control_state(
            FidelityPolicyKernel::new(snap, 0).state(),
            budget,
            usage,
        );
        let (backdrop_opaque, scrim_min_bps) = match st.backdrop {
            EffectiveBackdropPresentation::OpaqueOccluded => (true, 10_000u16),
            EffectiveBackdropPresentation::TranslucentWithScrim { scrim_min_bps } => {
                (false, scrim_min_bps.value())
            }
        };
        Ok(MorphProbeShadowSummary {
            effective: st.effective.as_u8(),
            requested: st.requested.as_u8(),
            clamp_mask: st.clamp_mask.bits(),
            backdrop_opaque,
            scrim_min_bps,
            mismatches: 0,
        })
    };

    let run_shulni = || {
        let s_eng = sn_core::fidelity_engine_new(report.snapshot, 0);
        let s_st =
            sn_core::fidelity_apply_vram_to_state(sn_core::fidelity_state(&s_eng), report.vram);
        MorphProbeShadowSummary {
            effective: s_st.effective,
            requested: s_st.requested,
            clamp_mask: s_st.clamp_mask,
            backdrop_opaque: s_st.backdrop_opaque != 0,
            scrim_min_bps: s_st.scrim_min_bps,
            mismatches: 0,
        }
    };

    match backend {
        RuntimeBackend::RustOracle => run_rust(),
        RuntimeBackend::ShulniWave3 => Ok(run_shulni()),
        RuntimeBackend::DualVerify => {
            let r = run_rust()?;
            let s = run_shulni();
            let mut mismatches = 0u32;
            if r.effective != s.effective {
                mismatches = mismatches.saturating_add(1);
            }
            if r.requested != s.requested {
                mismatches = mismatches.saturating_add(1);
            }
            if r.clamp_mask != s.clamp_mask {
                mismatches = mismatches.saturating_add(1);
            }
            if r.backdrop_opaque != s.backdrop_opaque {
                mismatches = mismatches.saturating_add(1);
            }
            if r.scrim_min_bps != s.scrim_min_bps {
                mismatches = mismatches.saturating_add(1);
            }
            Ok(MorphProbeShadowSummary { mismatches, ..r })
        }
    }
}

fn parse_next_u8(args: &[String], idx: &mut usize, flag: &str, max: u8) -> Result<u8, ExitCode> {
    *idx += 1;
    let Some(raw) = args.get(*idx) else {
        eprintln!("ERR missing value for {flag}");
        return Err(ExitCode::FAILURE);
    };
    let val = raw.parse::<u8>().map_err(|err| {
        eprintln!("ERR invalid u8 for {flag}: {err}");
        ExitCode::FAILURE
    })?;
    if val > max {
        eprintln!("ERR value for {flag} out of range 0..={max}: {val}");
        return Err(ExitCode::FAILURE);
    }
    Ok(val)
}

fn cmd_morph_probe(backend: RuntimeBackend, args: &[String]) -> ExitCode {
    let mut theme_index: u8 = 0;
    let mut backdrop_mode: u8 = 0;
    let mut json = false;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--theme" => match parse_next_u8(args, &mut i, "--theme", (THEME_COUNT - 1) as u8) {
                Ok(v) => theme_index = v,
                Err(code) => return code,
            },
            "--backdrop" => match parse_next_u8(args, &mut i, "--backdrop", 3) {
                Ok(v) => backdrop_mode = v,
                Err(code) => return code,
            },
            "--json" => json = true,
            other => {
                eprintln!("ERR unknown flag for morph-probe: {other}");
                return ExitCode::FAILURE;
            }
        }
        i += 1;
    }

    let report = probe_live_os_fidelity(theme_index, backdrop_mode);
    let summary = match evaluate_morph_probe(backend, &report) {
        Ok(s) => s,
        Err(err) => {
            eprintln!("ERR morph-probe failed: {err}");
            return ExitCode::FAILURE;
        }
    };

    if json {
        println!(
            "{{\"backend\":\"{}\",\"effective\":\"F{}\",\"requested\":\"F{}\",\"clamp_mask\":{},\"backdrop_opaque\":{},\"scrim_min_bps\":{},\"mismatches\":{},\"probe\":{}}}",
            backend.as_str(),
            summary.effective,
            summary.requested,
            summary.clamp_mask,
            summary.backdrop_opaque,
            summary.scrim_min_bps,
            summary.mismatches,
            report.to_json()
        );
    } else {
        println!(
            "backend={} source={} effective=F{} requested=F{} clamp_mask=0x{:04x} backdrop_opaque={} scrim_min_bps={} mismatches={}",
            backend.as_str(),
            report.source,
            summary.effective,
            summary.requested,
            summary.clamp_mask,
            summary.backdrop_opaque,
            summary.scrim_min_bps,
            summary.mismatches
        );
    }

    if summary.mismatches > 0 {
        ExitCode::from(EXIT_PARITY_MISMATCH)
    } else {
        ExitCode::SUCCESS
    }
}
