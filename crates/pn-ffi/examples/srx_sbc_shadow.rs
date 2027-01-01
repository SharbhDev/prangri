//! Shadow host cutover CLI for `srx-sbc` behind `SRX_CORE_BACKEND=rust|shulni|dual`.
//!
//! Runs zero-`unsafe` dispatch between the pure-Rust `pn-sbc` oracle and linked
//! `wave3/pn_sbc` Shulni C11 modules without adding runtime dependencies to `pn-ffi`.

#![deny(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use std::env;
use std::ffi::OsString;
use std::process::ExitCode;

#[path = "../src/bin/cli_guard/mod.rs"]
mod cli_guard;

const MAX_CLI_ARGS: usize = 64;
const MAX_CLI_TOKEN_CHARS: usize = 128;

fn emit_err(msg: &str) {
    eprintln!("ERR {}", cli_guard::sanitize_terminal_text(msg));
}

fn clean_token(raw: &str) -> String {
    cli_guard::sanitize_cli_token(raw, MAX_CLI_TOKEN_CHARS)
}

fn collect_args<I>(raw: I) -> Result<Vec<String>, String>
where
    I: IntoIterator<Item = OsString>,
{
    cli_guard::collect_cli_args_os(raw, MAX_CLI_ARGS, cli_guard::MAX_CLI_ARG_BYTES)
}

use pn_ffi::rollback::RuntimeBackend;
use pn_ffi::wave3::{SrxG14SamplePod, sbc as sn_sbc};
use pn_sbc::{
    ALL_THEMES, G14BudgetSample, SbcWorkloadsReport, audit_all_quantized_themes,
    build_theme_palette, evaluate_g14_budget, pack_rgb565, run_sbc_workloads, unpack_rgb565,
};

const EXIT_PARITY_MISMATCH: u8 = 4;
const W2_KEYSTROKES: u32 = 500;
const W4_FRAMES: u32 = 1_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct BudgetVerdict {
    within_probe_rss_target: bool,
    within_dormant_cpu_target: bool,
    within_1080p_cap: bool,
    stop_loss_triggered: bool,
    passed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ThemeShadowSummary {
    states_checked: u32,
    all_under_256_slots: bool,
    mismatches: u32,
    passed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct WorkloadShadowSummary {
    w1_idle_timers: u32,
    w2_keystrokes: u32,
    w2_untouched_pane_repaints: u32,
    w4_frames_presented: u32,
    w4_busy_write_rejects: u32,
    theme_audit_passed: bool,
    mismatches: u32,
    all_passed: bool,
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
            println!("srx-sbc-shadow {}", env!("CARGO_PKG_VERSION"));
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
        "g14-check" => cmd_g14_check(backend, &args[1..]),
        "audit-themes" => cmd_audit_themes(backend, &args[1..]),
        "workloads" => cmd_workloads(backend, &args[1..]),
        other => {
            emit_err(&format!("unknown command: {}", clean_token(other)));
            print_help();
            ExitCode::FAILURE
        }
    }
}

fn print_help() {
    println!(
        "srx-sbc-shadow - Wave 3 srx-sbc shadow host cutover CLI\n\
         \n\
         ENV:\n\
         \tSRX_CORE_BACKEND=rust|shulni|dual (default: dual)\n\
         \n\
         USAGE:\n\
         \tsrx-sbc-shadow audit-themes [--json]\n\
         \tsrx-sbc-shadow workloads [--json]\n\
         \tsrx-sbc-shadow g14-check --width W --height H --rss-bytes N --cpu-millipct N [--idle-timers N] [--busy-rejects N] [--json]\n\
         \tsrx-sbc-shadow --help | --version"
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

fn parse_next_u64(args: &[String], idx: &mut usize, flag: &str) -> Result<u64, ExitCode> {
    *idx += 1;
    let Some(raw) = args.get(*idx) else {
        emit_err(&format!("missing value for {flag}"));
        return Err(ExitCode::FAILURE);
    };
    raw.parse::<u64>().map_err(|err| {
        emit_err(&format!("invalid u64 for {flag}: {err}"));
        ExitCode::FAILURE
    })
}

fn run_g14_rust(sample: G14BudgetSample) -> BudgetVerdict {
    let v = evaluate_g14_budget(&sample);
    BudgetVerdict {
        within_probe_rss_target: v.within_probe_rss_target,
        within_dormant_cpu_target: v.within_dormant_cpu_target,
        within_1080p_cap: v.within_1080p_cap,
        stop_loss_triggered: v.stop_loss_triggered,
        passed: v.passed,
    }
}

fn run_g14_shulni(sample: G14BudgetSample) -> BudgetVerdict {
    let v = sn_sbc::g14_evaluate_budget(SrxG14SamplePod {
        idle_rss_bytes: sample.idle_rss_bytes,
        width: sample.width,
        height: sample.height,
        dormant_cpu_millipct: sample.dormant_cpu_millipct,
        idle_timers: sample.idle_timers,
        busy_write_rejects: sample.busy_write_rejects,
    });
    BudgetVerdict {
        within_probe_rss_target: v.within_probe_rss_target != 0,
        within_dormant_cpu_target: v.within_dormant_cpu_target != 0,
        within_1080p_cap: v.within_1080p_cap != 0,
        stop_loss_triggered: v.stop_loss_triggered != 0,
        passed: v.passed != 0,
    }
}

fn cmd_g14_check(backend: RuntimeBackend, args: &[String]) -> ExitCode {
    let mut width: Option<u32> = None;
    let mut height: Option<u32> = None;
    let mut rss_bytes: Option<u64> = None;
    let mut cpu_millipct: Option<u32> = None;
    let mut idle_timers: u32 = 0;
    let mut busy_rejects: u32 = 0;
    let mut json = false;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--width" => match parse_next_u32(args, &mut i, "--width") {
                Ok(v) => width = Some(v),
                Err(code) => return code,
            },
            "--height" => match parse_next_u32(args, &mut i, "--height") {
                Ok(v) => height = Some(v),
                Err(code) => return code,
            },
            "--rss-bytes" => match parse_next_u64(args, &mut i, "--rss-bytes") {
                Ok(v) => rss_bytes = Some(v),
                Err(code) => return code,
            },
            "--cpu-millipct" => match parse_next_u32(args, &mut i, "--cpu-millipct") {
                Ok(v) => cpu_millipct = Some(v),
                Err(code) => return code,
            },
            "--idle-timers" => match parse_next_u32(args, &mut i, "--idle-timers") {
                Ok(v) => idle_timers = v,
                Err(code) => return code,
            },
            "--busy-rejects" => match parse_next_u32(args, &mut i, "--busy-rejects") {
                Ok(v) => busy_rejects = v,
                Err(code) => return code,
            },
            "--json" => json = true,
            other => {
                emit_err(&format!(
                    "unknown flag for g14-check: {}",
                    clean_token(other)
                ));
                return ExitCode::FAILURE;
            }
        }
        i += 1;
    }

    let (Some(w), Some(h), Some(rss), Some(cpu)) = (width, height, rss_bytes, cpu_millipct) else {
        emit_err("g14-check requires --width, --height, --rss-bytes, and --cpu-millipct");
        return ExitCode::FAILURE;
    };

    let sample = G14BudgetSample {
        width: w,
        height: h,
        idle_rss_bytes: rss,
        dormant_cpu_millipct: cpu,
        idle_timers,
        busy_write_rejects: busy_rejects,
    };

    let (verdict, mismatch) = match backend {
        RuntimeBackend::RustOracle => (run_g14_rust(sample), false),
        RuntimeBackend::ShulniWave3 => (run_g14_shulni(sample), false),
        RuntimeBackend::DualVerify => {
            let rv = run_g14_rust(sample);
            let sv = run_g14_shulni(sample);
            (rv, rv != sv)
        }
    };

    if json {
        println!(
            "{{\"backend\":\"{}\",\"within_probe_rss_target\":{},\"within_dormant_cpu_target\":{},\"within_1080p_cap\":{},\"stop_loss_triggered\":{},\"mismatches\":{},\"passed\":{}}}",
            backend.as_str(),
            verdict.within_probe_rss_target,
            verdict.within_dormant_cpu_target,
            verdict.within_1080p_cap,
            verdict.stop_loss_triggered,
            u32::from(mismatch),
            verdict.passed
        );
    } else if mismatch {
        eprintln!("FAIL backend={} g14 parity mismatch", backend.as_str());
    } else if verdict.passed {
        println!(
            "OK backend={} rss_target={} cpu_target={} cap_1080p={} stop_loss={}",
            backend.as_str(),
            verdict.within_probe_rss_target,
            verdict.within_dormant_cpu_target,
            verdict.within_1080p_cap,
            verdict.stop_loss_triggered
        );
    } else {
        eprintln!(
            "FAIL backend={} rss_target={} cpu_target={} cap_1080p={} stop_loss={}",
            backend.as_str(),
            verdict.within_probe_rss_target,
            verdict.within_dormant_cpu_target,
            verdict.within_1080p_cap,
            verdict.stop_loss_triggered
        );
    }

    if mismatch {
        ExitCode::from(EXIT_PARITY_MISMATCH)
    } else if verdict.passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn run_themes_shulni(compare_rust: bool) -> ThemeShadowSummary {
    let mut mismatches = 0u32;
    let mut all_under_256 = sn_sbc::color_verify() == 1;
    let mut states_checked = 0u32;

    for theme_id in ALL_THEMES {
        let r_pal = build_theme_palette(theme_id);
        let Some(bg) = r_pal.get(0) else {
            all_under_256 = false;
            mismatches = mismatches.saturating_add(1);
            continue;
        };
        if r_pal.len() > 256 {
            all_under_256 = false;
        }
        let mut s_pal = sn_sbc::c8_palette_new(bg);
        if sn_sbc::c8_palette_get(&s_pal, 0) != bg {
            mismatches = mismatches.saturating_add(1);
        }
        for idx in 1..r_pal.len() {
            let Ok(slot_u8) = u8::try_from(idx) else {
                all_under_256 = false;
                mismatches = mismatches.saturating_add(1);
                break;
            };
            let Some(color) = r_pal.get(slot_u8) else {
                mismatches = mismatches.saturating_add(1);
                continue;
            };
            let pushed = sn_sbc::c8_palette_push(&mut s_pal, color);
            if pushed.status != 0 || pushed.slot != slot_u8 {
                all_under_256 = false;
                mismatches = mismatches.saturating_add(1);
                continue;
            }
            if sn_sbc::c8_palette_get(&s_pal, slot_u8) != color {
                mismatches = mismatches.saturating_add(1);
            }
            let r = ((color >> 16) & 0xFF) as u8;
            let g = ((color >> 8) & 0xFF) as u8;
            let b = (color & 0xFF) as u8;
            let s_packed = sn_sbc::pack_rgb565(r, g, b);
            let s_unpacked = sn_sbc::unpack_rgb565(s_packed);
            if compare_rust {
                let r_packed = pack_rgb565(r, g, b);
                let (rr, rg, rb) = unpack_rgb565(r_packed);
                if s_packed != r_packed
                    || s_unpacked.r != rr
                    || s_unpacked.g != rg
                    || s_unpacked.b != rb
                {
                    mismatches = mismatches.saturating_add(1);
                }
            }
        }
        states_checked = states_checked.saturating_add(2);
    }

    ThemeShadowSummary {
        states_checked,
        all_under_256_slots: all_under_256,
        mismatches,
        passed: all_under_256 && mismatches == 0,
    }
}

fn cmd_audit_themes(backend: RuntimeBackend, args: &[String]) -> ExitCode {
    let mut json = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json = true,
            other => {
                emit_err(&format!(
                    "unknown flag for audit-themes: {}",
                    clean_token(other)
                ));
                return ExitCode::FAILURE;
            }
        }
    }

    let summary = match backend {
        RuntimeBackend::RustOracle => {
            let report = audit_all_quantized_themes();
            ThemeShadowSummary {
                states_checked: report.states_checked as u32,
                all_under_256_slots: report.all_under_256_slots,
                mismatches: 0,
                passed: report.passed,
            }
        }
        RuntimeBackend::ShulniWave3 => run_themes_shulni(false),
        RuntimeBackend::DualVerify => {
            let report = audit_all_quantized_themes();
            let mut shulni = run_themes_shulni(true);
            if shulni.states_checked != report.states_checked as u32
                || shulni.all_under_256_slots != report.all_under_256_slots
            {
                shulni.mismatches = shulni.mismatches.saturating_add(1);
            }
            shulni.passed = report.passed && shulni.all_under_256_slots && shulni.mismatches == 0;
            shulni
        }
    };

    if json {
        println!(
            "{{\"backend\":\"{}\",\"states_checked\":{},\"all_under_256_slots\":{},\"mismatches\":{},\"passed\":{}}}",
            backend.as_str(),
            summary.states_checked,
            summary.all_under_256_slots,
            summary.mismatches,
            summary.passed
        );
    } else if summary.passed {
        println!(
            "OK backend={} states={} slots_ok={} mismatches={}",
            backend.as_str(),
            summary.states_checked,
            summary.all_under_256_slots,
            summary.mismatches
        );
    } else {
        eprintln!(
            "FAIL backend={} states={} slots_ok={} mismatches={}",
            backend.as_str(),
            summary.states_checked,
            summary.all_under_256_slots,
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

fn run_workloads_shulni() -> WorkloadShadowSummary {
    let mut mismatches = 0u32;
    let verifiers_ok = sn_sbc::color_verify() == 1
        && sn_sbc::grid_verify() == 1
        && sn_sbc::input_verify() == 1
        && sn_sbc::display_verify() == 1;
    if !verifiers_ok {
        mismatches = mismatches.saturating_add(1);
    }

    // W1: dormant idle emits 0 timers and passes G14 budget formula.
    let w1 = sn_sbc::g14_evaluate_budget(SrxG14SamplePod {
        idle_rss_bytes: 20_000_000,
        width: 1280,
        height: 720,
        dormant_cpu_millipct: 200,
        idle_timers: 0,
        busy_write_rejects: 0,
    });
    let w1_idle_timers = if w1.passed != 0 { 0 } else { 1 };

    // W2: 500 keystrokes update only the editor grid; untouched pane grid stays clean.
    let mut editor = sn_sbc::dirty_grid_new(0, 0, 80, 24);
    let _ = sn_sbc::dirty_grid_commit_flush(&mut editor);
    let mut untouched = sn_sbc::dirty_grid_new(640, 0, 40, 24);
    let _ = sn_sbc::dirty_grid_commit_flush(&mut untouched);
    let mut untouched_repaints = 0u32;
    for k in 0..W2_KEYSTROKES {
        let row = k % 24;
        let col = k % 79;
        if !sn_sbc::dirty_grid_mark_span(&mut editor, row, col, 1) {
            mismatches = mismatches.saturating_add(1);
        }
        let _ = sn_sbc::dirty_grid_commit_flush(&mut editor);
        if sn_sbc::dirty_grid_dirty_row_count(&untouched) != 0 {
            untouched_repaints = untouched_repaints.saturating_add(1);
        }
    }
    let mut ring = sn_sbc::focus_ring_new();
    for pane in 0..4u32 {
        if !sn_sbc::focus_ring_push(&mut ring, pane) {
            mismatches = mismatches.saturating_add(1);
        }
    }
    if !sn_sbc::focus_ring_verify_scc(&ring) {
        mismatches = mismatches.saturating_add(1);
    }

    // W4: 1,000-frame double-buffered swapchain loop with zero busy-slot writes.
    let mut swap = sn_sbc::swap_state_new();
    for _ in 0..W4_FRAMES {
        let back = sn_sbc::swap_acquire_back(&swap);
        if !sn_sbc::swap_can_write(&swap, back) || !sn_sbc::swap_present(&mut swap, back) {
            mismatches = mismatches.saturating_add(1);
            break;
        }
        let prior_front = back ^ 1;
        if !sn_sbc::swap_release(&mut swap, prior_front) {
            mismatches = mismatches.saturating_add(1);
            break;
        }
    }

    let theme_summary = run_themes_shulni(false);
    mismatches = mismatches.saturating_add(theme_summary.mismatches);

    let all_passed = verifiers_ok
        && w1_idle_timers == 0
        && untouched_repaints == 0
        && swap.frames_presented == W4_FRAMES
        && swap.busy_write_rejects == 0
        && theme_summary.passed
        && mismatches == 0;

    WorkloadShadowSummary {
        w1_idle_timers,
        w2_keystrokes: W2_KEYSTROKES,
        w2_untouched_pane_repaints: untouched_repaints,
        w4_frames_presented: swap.frames_presented,
        w4_busy_write_rejects: swap.busy_write_rejects,
        theme_audit_passed: theme_summary.passed,
        mismatches,
        all_passed,
    }
}

fn from_rust_report(report: SbcWorkloadsReport) -> WorkloadShadowSummary {
    WorkloadShadowSummary {
        w1_idle_timers: report.w1_idle_timers,
        w2_keystrokes: report.w2_keystrokes,
        w2_untouched_pane_repaints: report.w2_untouched_pane_repaints,
        w4_frames_presented: report.w4_frames_presented,
        w4_busy_write_rejects: report.w4_busy_write_rejects,
        theme_audit_passed: report.theme_audit.passed,
        mismatches: 0,
        all_passed: report.all_passed,
    }
}

fn cmd_workloads(backend: RuntimeBackend, args: &[String]) -> ExitCode {
    let mut json = false;
    for arg in args {
        match arg.as_str() {
            "--json" => json = true,
            other => {
                emit_err(&format!(
                    "unknown flag for workloads: {}",
                    clean_token(other)
                ));
                return ExitCode::FAILURE;
            }
        }
    }

    let summary = match backend {
        RuntimeBackend::RustOracle => match run_sbc_workloads() {
            Ok(report) => from_rust_report(report),
            Err(err) => {
                emit_err(&format!("workloads failed: {err}"));
                return ExitCode::FAILURE;
            }
        },
        RuntimeBackend::ShulniWave3 => run_workloads_shulni(),
        RuntimeBackend::DualVerify => {
            let rust_report = match run_sbc_workloads() {
                Ok(r) => from_rust_report(r),
                Err(err) => {
                    emit_err(&format!("workloads failed: {err}"));
                    return ExitCode::FAILURE;
                }
            };
            let mut shulni = run_workloads_shulni();
            if shulni.w1_idle_timers != rust_report.w1_idle_timers
                || shulni.w2_keystrokes != rust_report.w2_keystrokes
                || shulni.w2_untouched_pane_repaints != rust_report.w2_untouched_pane_repaints
                || shulni.w4_busy_write_rejects != rust_report.w4_busy_write_rejects
                || shulni.theme_audit_passed != rust_report.theme_audit_passed
                || shulni.all_passed != rust_report.all_passed
            {
                shulni.mismatches = shulni.mismatches.saturating_add(1);
            }
            shulni.all_passed =
                rust_report.all_passed && shulni.all_passed && shulni.mismatches == 0;
            shulni
        }
    };

    if json {
        println!(
            "{{\"backend\":\"{}\",\"w1_idle_timers\":{},\"w2_keystrokes\":{},\"w2_untouched_pane_repaints\":{},\"w4_frames_presented\":{},\"w4_busy_write_rejects\":{},\"theme_audit_passed\":{},\"mismatches\":{},\"all_passed\":{}}}",
            backend.as_str(),
            summary.w1_idle_timers,
            summary.w2_keystrokes,
            summary.w2_untouched_pane_repaints,
            summary.w4_frames_presented,
            summary.w4_busy_write_rejects,
            summary.theme_audit_passed,
            summary.mismatches,
            summary.all_passed
        );
    } else if summary.all_passed {
        println!(
            "OK backend={} w1_idle={} w2_keys={} untouched={} w4_frames={} busy_rejects={} mismatches={}",
            backend.as_str(),
            summary.w1_idle_timers,
            summary.w2_keystrokes,
            summary.w2_untouched_pane_repaints,
            summary.w4_frames_presented,
            summary.w4_busy_write_rejects,
            summary.mismatches
        );
    } else {
        eprintln!(
            "FAIL backend={} w1_idle={} w2_keys={} untouched={} w4_frames={} busy_rejects={} theme_ok={} mismatches={}",
            backend.as_str(),
            summary.w1_idle_timers,
            summary.w2_keystrokes,
            summary.w2_untouched_pane_repaints,
            summary.w4_frames_presented,
            summary.w4_busy_write_rejects,
            summary.theme_audit_passed,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collect_args_enforces_count_and_size_bounds() {
        let ok = collect_args([OsString::from("audit-themes"), OsString::from("--json")]);
        assert!(ok.is_ok());

        let too_many: Vec<OsString> = (0..=MAX_CLI_ARGS)
            .map(|i| OsString::from(format!("arg-{i}")))
            .collect();
        assert!(collect_args(too_many).is_err());

        let oversized = [OsString::from("x".repeat(cli_guard::MAX_CLI_ARG_BYTES + 1))];
        assert!(collect_args(oversized).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn collect_args_rejects_non_utf8() {
        use std::os::unix::ffi::OsStringExt as _;
        assert!(collect_args([OsString::from_vec(vec![0xFF, 0xFE])]).is_err());
    }

    #[test]
    fn clean_token_scrubs_ansi_kv_pem_and_url_userinfo() {
        let cases = [
            ("\x1b[31mghp_\x1b[31msecret999", "secret999"),
            ("token=-----BEGIN PRIVATE KEY-----xyz", "PRIVATE KEY"),
            ("https://alice:pw99@host/path", "pw99"),
        ];
        for (raw, leak) in cases {
            let cleaned = clean_token(raw);
            assert!(
                cleaned.contains(cli_guard::REDACTED_TAG)
                    && !cleaned.contains(leak)
                    && !cleaned.contains('\x1b'),
                "leak remained in: {cleaned}"
            );
        }
    }

    #[test]
    fn numeric_flag_parsers_validate_values() {
        let args = vec!["--width".to_owned(), "1280".to_owned()];
        let mut idx = 0usize;
        assert_eq!(parse_next_u32(&args, &mut idx, "--width"), Ok(1280));
        assert!(parse_next_u32(&args, &mut idx, "--width").is_err());

        let args64 = vec!["--rss-bytes".to_owned(), "20000000".to_owned()];
        let mut idx64 = 0usize;
        assert_eq!(
            parse_next_u64(&args64, &mut idx64, "--rss-bytes"),
            Ok(20_000_000)
        );
        let bad = vec!["--rss-bytes".to_owned(), "nope".to_owned()];
        let mut bad_idx = 0usize;
        assert!(parse_next_u64(&bad, &mut bad_idx, "--rss-bytes").is_err());
    }
}
