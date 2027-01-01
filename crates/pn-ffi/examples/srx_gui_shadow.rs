//! Shadow host cutover CLI for `srx-gui` behind `SRX_CORE_BACKEND=rust|shulni|dual`.
//!
//! Runs zero-`unsafe` dispatch between the pure-Rust `pn-shell` workbench oracle and
//! linked Wave 3 Shulni C11 modules without adding runtime dependencies to `pn-ffi`.

#![deny(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use std::env;
use std::ffi::OsString;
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

#[path = "../src/bin/cli_guard/mod.rs"]
mod cli_guard;

#[path = "srx_gui_shadow/morph.rs"]
mod morph;

use morph::cmd_morph_probe;

const MAX_CLI_ARGS: usize = 64;
const MAX_CLI_TOKEN_CHARS: usize = 128;

pub(crate) fn emit_err(msg: &str) {
    eprintln!("ERR {}", cli_guard::sanitize_terminal_text(msg));
}

pub(crate) fn clean_token(raw: &str) -> String {
    cli_guard::sanitize_cli_token(raw, MAX_CLI_TOKEN_CHARS)
}

fn collect_args<I>(raw: I) -> Result<Vec<String>, String>
where
    I: IntoIterator<Item = OsString>,
{
    cli_guard::collect_cli_args_os(raw, MAX_CLI_ARGS, cli_guard::MAX_CLI_ARG_BYTES)
}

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
    let args = match collect_args(env::args_os().skip(1)) {
        Ok(v) => v,
        Err(err) => {
            emit_err(&err);
            return ExitCode::FAILURE;
        }
    };
    if args.is_empty() {
        print_help();
        return ExitCode::SUCCESS;
    }

    match args[0].as_str() {
        "--help" | "-h" | "help" => {
            if args.len() > 1 {
                emit_err(&format!(
                    "unexpected argument for {}: {}",
                    clean_token(&args[0]),
                    clean_token(&args[1])
                ));
                return ExitCode::FAILURE;
            }
            print_help();
            return ExitCode::SUCCESS;
        }
        "--version" | "-V" => {
            if args.len() > 1 {
                emit_err(&format!(
                    "unexpected argument for {}: {}",
                    clean_token(&args[0]),
                    clean_token(&args[1])
                ));
                return ExitCode::FAILURE;
            }
            println!("srx-gui-shadow {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        _ => {}
    }

    let backend = match RuntimeBackend::from_env_or(RuntimeBackend::DualVerify) {
        Ok(b) => b,
        Err(err) => {
            emit_err(&err.to_string());
            return ExitCode::FAILURE;
        }
    };

    match args[0].as_str() {
        "gates" => cmd_gates(backend, &args[1..]),
        "workbench-probe" => cmd_workbench_probe(backend, &args[1..]),
        "morph-probe" => cmd_morph_probe(backend, &args[1..]),
        "dump-state" => cmd_dump_state(backend, &args[1..]),
        other => {
            emit_err(&format!("unknown command: {}", clean_token(other)));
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
        emit_err(&format!("missing value for {flag}"));
        return Err(ExitCode::FAILURE);
    };
    raw.parse::<u32>().map_err(|err| {
        emit_err(&format!("invalid u32 for {flag}: {err}"));
        ExitCode::FAILURE
    })
}

fn parse_next_usize(args: &[String], idx: &mut usize, flag: &str) -> Result<usize, ExitCode> {
    *idx += 1;
    let Some(raw) = args.get(*idx) else {
        emit_err(&format!("missing value for {flag}"));
        return Err(ExitCode::FAILURE);
    };
    raw.parse::<usize>().map_err(|err| {
        emit_err(&format!("invalid usize for {flag}: {err}"));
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
                emit_err(&format!("unknown flag for gates: {}", clean_token(other)));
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
                emit_err(&format!(
                    "unknown flag for workbench-probe: {}",
                    clean_token(other)
                ));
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
                emit_err(&format!("workbench-probe failed: {err}"));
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
                emit_err(&format!(
                    "unknown flag for dump-state: {}",
                    clean_token(other)
                ));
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
            emit_err(&format!("workbench init failed: {err}"));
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
            emit_err(&format!("push safety modal failed: {err}"));
            return ExitCode::FAILURE;
        }
    }
    if let Err(err) = wb.step_frame(1_000) {
        emit_err(&format!("step_frame failed: {err}"));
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

#[cfg(test)]
#[path = "srx_gui_shadow/tests.rs"]
mod tests;
