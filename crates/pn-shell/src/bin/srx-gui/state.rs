//! State dump and replay commands.

use super::*;

pub(super) fn cmd_dump_state(args: &[String]) -> u8 {
    let mut out_path: Option<String> = None;
    let mut width_opt: Option<u32> = None;
    let mut height_opt: Option<u32> = None;
    let mut theme_opt: Option<SbcThemeId> = None;
    let mut chrome_posture_opt: Option<ChromePosture> = None;
    let mut cvd_safe = false;
    let mut safety_modal = false;
    let mut max_bytes_opt: Option<usize> = None;
    let mut max_ops_opt: Option<usize> = None;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--out" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("ERR missing value for --out");
                    return 2;
                };
                if let Err(err) = set_once_path(&mut out_path, val, "--out") {
                    eprintln!("ERR {err}");
                    return 2;
                }
            }
            "--width" => {
                i += 1;
                let Some(val) = args.get(i).and_then(|s| parse_strict_u32(s)) else {
                    eprintln!("ERR invalid value for --width");
                    return 2;
                };
                if let Err(err) = set_once_val(&mut width_opt, val, "--width") {
                    eprintln!("ERR {err}");
                    return 2;
                }
            }
            "--height" => {
                i += 1;
                let Some(val) = args.get(i).and_then(|s| parse_strict_u32(s)) else {
                    eprintln!("ERR invalid value for --height");
                    return 2;
                };
                if let Err(err) = set_once_val(&mut height_opt, val, "--height") {
                    eprintln!("ERR {err}");
                    return 2;
                }
            }
            "--theme" => {
                i += 1;
                let Some(slug) = args.get(i) else {
                    eprintln!("ERR missing value for --theme");
                    return 2;
                };
                let Some(parsed) = SbcThemeId::from_slug(slug) else {
                    eprintln!("ERR unknown theme slug: {}", sanitize_cli_err(slug));
                    return 2;
                };
                if let Err(err) = set_once_val(&mut theme_opt, parsed, "--theme") {
                    eprintln!("ERR {err}");
                    return 2;
                }
            }
            "--chrome-posture" => {
                i += 1;
                let Some(raw) = args.get(i) else {
                    eprintln!("ERR missing value for --chrome-posture");
                    return 2;
                };
                let Some(posture) = ChromePosture::parse_str(raw) else {
                    eprintln!("ERR invalid chrome posture: {}", sanitize_cli_err(raw));
                    return 2;
                };
                if let Err(err) = set_once_val(&mut chrome_posture_opt, posture, "--chrome-posture")
                {
                    eprintln!("ERR {err}");
                    return 2;
                }
            }
            "--max-bytes" => {
                i += 1;
                let Some(val) = args.get(i).and_then(|s| parse_strict_usize(s)) else {
                    eprintln!("ERR invalid value for --max-bytes");
                    return 2;
                };
                if let Err(err) = set_once_val(&mut max_bytes_opt, val, "--max-bytes") {
                    eprintln!("ERR {err}");
                    return 2;
                }
            }
            "--max-ops" => {
                i += 1;
                let Some(val) = args.get(i).and_then(|s| parse_strict_usize(s)) else {
                    eprintln!("ERR invalid value for --max-ops");
                    return 2;
                };
                if let Err(err) = set_once_val(&mut max_ops_opt, val, "--max-ops") {
                    eprintln!("ERR {err}");
                    return 2;
                }
            }
            "--cvd" => {
                if let Err(err) = set_once_flag(&mut cvd_safe, "--cvd") {
                    eprintln!("ERR {err}");
                    return 2;
                }
            }
            "--safety-modal" => {
                if let Err(err) = set_once_flag(&mut safety_modal, "--safety-modal") {
                    eprintln!("ERR {err}");
                    return 2;
                }
            }
            other => {
                eprintln!(
                    "ERR unknown flag for dump-state: {}",
                    sanitize_cli_err(other)
                );
                return 2;
            }
        }
        i += 1;
    }

    let width = width_opt.unwrap_or(640);
    let height = height_opt.unwrap_or(360);
    let theme = theme_opt.unwrap_or(SbcThemeId::PrangriDark);
    let mut caps = SnapshotCaps::default();
    if let Some(v) = max_bytes_opt {
        caps.max_bytes = v;
    }
    if let Some(v) = max_ops_opt {
        caps.max_ops = v;
    }

    let risk = if safety_modal {
        RiskTier::High
    } else {
        RiskTier::Low
    };
    let mut wb =
        match PrangriWorkbench::new(width, height, theme, WorkspaceKind::IdeFull, risk, cvd_safe) {
            Ok(w) => w,
            Err(err) => {
                eprintln!(
                    "ERR workbench init failed: {}",
                    sanitize_cli_err(&err.to_string())
                );
                return 1;
            }
        };
    wb.set_pane_text(PaneId::Rail, "EXPLORER\npn-core\npn-shell");
    wb.set_pane_text(
        PaneId::Editor,
        "//! Prangri snapshot\npub fn idle() -> u32 { 0 }",
    );
    wb.set_pane_text(PaneId::Diff, "--- a/lib.rs\n+++ b/lib.rs");
    wb.set_pane_text(PaneId::Terminal, "$ srx-gui dump-state");
    if let Some(posture) = chrome_posture_opt {
        let _ = wb.set_chrome_posture(posture, false);
    }
    if safety_modal && let Err(err) = wb.open_lane_b_quarantine_diff("snapshot-1", "+review", 0) {
        eprintln!(
            "ERR safety modal init failed: {}",
            sanitize_cli_err(&err.to_string())
        );
        return 1;
    }
    if let Err(err) = wb.step_frame(0) {
        eprintln!(
            "ERR step_frame failed: {}",
            sanitize_cli_err(&err.to_string())
        );
        return 3;
    }

    let json = dump_workbench_state_json(&wb, caps);
    if let Some(path) = out_path {
        if let Err(err) = write_atomic_nofollow(Path::new(&path), json.as_bytes()) {
            eprintln!(
                "ERR write failed for {}: {}",
                sanitize_cli_err(&path),
                sanitize_cli_err(&err.to_string())
            );
            return 1;
        }
    } else {
        println!("{json}");
    }
    0
}

pub(super) fn cmd_replay(args: &[String]) -> u8 {
    let mut events_path: Option<String> = None;
    let mut out_path: Option<String> = None;
    let mut expected_fnv1a: Option<u64> = None;
    let mut max_bytes_opt: Option<usize> = None;
    let mut max_ops_opt: Option<usize> = None;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--events" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("ERR missing value for --events");
                    return 2;
                };
                if let Err(err) = set_once_path(&mut events_path, val, "--events") {
                    eprintln!("ERR {err}");
                    return 2;
                }
            }
            "--out" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("ERR missing value for --out");
                    return 2;
                };
                if let Err(err) = set_once_path(&mut out_path, val, "--out") {
                    eprintln!("ERR {err}");
                    return 2;
                }
            }
            "--expected-fnv1a" => {
                i += 1;
                let Some(raw) = args.get(i) else {
                    eprintln!("ERR missing value for --expected-fnv1a");
                    return 2;
                };
                let Some(val) = parse_expected_fnv1a(raw) else {
                    eprintln!(
                        "ERR invalid hex digest for --expected-fnv1a: {}",
                        sanitize_cli_err(raw)
                    );
                    return 2;
                };
                if let Err(err) = set_once_val(&mut expected_fnv1a, val, "--expected-fnv1a") {
                    eprintln!("ERR {err}");
                    return 2;
                }
            }
            "--max-bytes" => {
                i += 1;
                let Some(val) = args.get(i).and_then(|s| parse_strict_usize(s)) else {
                    eprintln!("ERR invalid value for --max-bytes");
                    return 2;
                };
                if let Err(err) = set_once_val(&mut max_bytes_opt, val, "--max-bytes") {
                    eprintln!("ERR {err}");
                    return 2;
                }
            }
            "--max-ops" => {
                i += 1;
                let Some(val) = args.get(i).and_then(|s| parse_strict_usize(s)) else {
                    eprintln!("ERR invalid value for --max-ops");
                    return 2;
                };
                if let Err(err) = set_once_val(&mut max_ops_opt, val, "--max-ops") {
                    eprintln!("ERR {err}");
                    return 2;
                }
            }
            other => {
                eprintln!("ERR unknown flag for replay: {}", sanitize_cli_err(other));
                return 2;
            }
        }
        i += 1;
    }

    let Some(path) = events_path else {
        eprintln!("ERR replay requires --events PATH");
        return 2;
    };
    let mut caps = SnapshotCaps::default();
    if let Some(v) = max_bytes_opt {
        caps.max_bytes = v;
    }
    if let Some(v) = max_ops_opt {
        caps.max_ops = v;
    }
    let raw_bytes =
        match read_regular_file_capped_nofollow(Path::new(&path), DEFAULT_MAX_REPLAY_FILE_BYTES) {
            Ok(b) => b,
            Err(err) => {
                eprintln!(
                    "ERR read failed for {}: {}",
                    sanitize_cli_err(&path),
                    sanitize_cli_err(&err.to_string())
                );
                return 1;
            }
        };
    let raw_str = match String::from_utf8(raw_bytes) {
        Ok(s) => s,
        Err(err) => {
            eprintln!(
                "ERR invalid UTF-8 in {}: {}",
                sanitize_cli_err(&path),
                sanitize_cli_err(&err.to_string())
            );
            return 2;
        }
    };

    let output = match run_replay_json(&raw_str, expected_fnv1a, caps) {
        Ok(out) => out,
        Err(err) => {
            eprintln!("ERR {}", sanitize_cli_err(&err.to_string()));
            return err.exit_code();
        }
    };

    if let Some(path) = out_path {
        if let Err(err) = write_atomic_nofollow(Path::new(&path), output.snapshot_json.as_bytes()) {
            eprintln!(
                "ERR write failed for {}: {}",
                sanitize_cli_err(&path),
                sanitize_cli_err(&err.to_string())
            );
            return 1;
        }
    } else {
        println!("{}", output.snapshot_json);
    }
    0
}
