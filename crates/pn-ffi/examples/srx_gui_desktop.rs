//! Opt-in `srx-gui-desktop` spike binary (`crates/pn-ffi --features desktop-host`).

#![deny(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use std::ffi::OsString;
use std::process::ExitCode;

use pn_core::{A11yRole, DisplayListError, DisplayOp, Rect, RenderBand, SrxDisplayList};
use pn_ffi::desktop_host::DesktopHost;
use pn_platform::{HostCapabilities, RecoveryOutcome};

#[path = "../src/bin/cli_guard/mod.rs"]
mod cli_guard;

const MAX_CLI_ARGS: usize = 16;
const MAX_CLI_TOKEN_CHARS: usize = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DesktopMode {
    Live,
    HeadlessSmoke,
    Help,
    Version,
}

fn emit_err(prefix: &str, err: &str) {
    eprintln!("{prefix}: {}", cli_guard::sanitize_terminal_text(err));
}

fn print_help() {
    println!("srx-gui-desktop [--headless-smoke | --help | --version]");
}

fn parse_cli_args<I>(raw: I) -> Result<DesktopMode, String>
where
    I: IntoIterator<Item = OsString>,
{
    let args = cli_guard::collect_cli_args_os(raw, MAX_CLI_ARGS, cli_guard::MAX_CLI_ARG_BYTES)?;
    match args.as_slice() {
        [] => Ok(DesktopMode::Live),
        [arg] if arg == "--headless-smoke" => Ok(DesktopMode::HeadlessSmoke),
        [arg] if matches!(arg.as_str(), "--help" | "-h" | "help") => Ok(DesktopMode::Help),
        [arg] if matches!(arg.as_str(), "--version" | "-V") => Ok(DesktopMode::Version),
        [first, ..] => {
            let bad = if matches!(
                first.as_str(),
                "--headless-smoke" | "--help" | "-h" | "help" | "--version" | "-V"
            ) {
                args.get(1).map_or(first.as_str(), String::as_str)
            } else {
                first.as_str()
            };
            Err(format!(
                "unknown or unexpected argument: {}",
                cli_guard::sanitize_cli_token(bad, MAX_CLI_TOKEN_CHARS)
            ))
        }
    }
}

fn run_headless_smoke() -> Result<(), String> {
    let width = 320u32;
    let height = 200u32;
    let mut host = DesktopHost::new(width, height, 0xFF12_151C, "smoke-session")
        .map_err(|err| err.to_string())?;

    let mut list = SrxDisplayList::new();
    list.push(
        RenderBand::Chrome,
        DisplayOp::FillRect {
            rect: Rect::new(0, 0, width, height),
            color_argb: 0xFF1A_1F2B,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        },
    )
    .map_err(|err| err.to_string())?;
    list.begin_sealed_safety();
    let sealed_rejected = matches!(
        list.push(
            RenderBand::Overlay,
            DisplayOp::CachedVectorTile {
                rect: Rect::new(0, 0, 16, 16),
                tile_hash: 1,
            },
        ),
        Err(DisplayListError::SealedSafetyViolation)
    );

    let mut target = vec![0u32; (width as usize) * (height as usize)];
    let damage = [Rect::new(0, 0, width, height)];
    let stats = host
        .submit_and_blit(&list, &damage, &mut target)
        .map_err(|err| err.to_string())?;

    let caps = HostCapabilities {
        has_display: true,
        has_tty: true,
        software_fallback_ok: true,
        is_windows: cfg!(target_os = "windows"),
    };
    let _ = host.record_gpu_device_loss(1_000, caps);
    let _ = host.record_gpu_device_loss(2_000, caps);
    let outcome = host.record_gpu_device_loss(3_000, caps);
    let sw_fallback_ok = matches!(outcome, RecoveryOutcome::SwitchSoftware(_));

    let sleep_deadline = host.next_wait_deadline_us(100, false);
    let _ = host.next_wait_deadline_us(90_000_100, false);
    let dormancy = host.dormancy();

    let metrics_a = host.shape_text_run("Hello 日本語", 14.0);
    let metrics_b = host.shape_text_run("Hello 日本語", 14.0);
    let tree = host.build_accesskit_tree(
        "Prangri Smoke",
        true,
        &[
            (2, A11yRole::TextInput, "Editor"),
            (3, A11yRole::ModalDialog, "Safety"),
        ],
    );

    println!(
        "{{\"gui_backend\":\"{}\",\"core_backend\":\"{}\",\"frames\":{},\"sealed_tile_rejected\":{},\"sw_fallback_ok\":{},\"idle_deadline_none\":{},\"dormant_us\":{},\"shaped_run_id\":{},\"shaped_hits\":{},\"a11y_nodes\":{}}}",
        host.gui_backend().as_str(),
        host.core_backend().as_str(),
        stats.frames_submitted,
        sealed_rejected,
        sw_fallback_ok,
        sleep_deadline.is_none(),
        dormancy.dormant_duration_us,
        metrics_a.run_id,
        host.shaper().hits(),
        tree.nodes.len()
    );
    if !sealed_rejected || !sw_fallback_ok || sleep_deadline.is_some() || metrics_a != metrics_b {
        return Err("headless desktop-host smoke invariant failed".to_owned());
    }
    Ok(())
}

fn main() -> ExitCode {
    let mode = match parse_cli_args(std::env::args_os().skip(1)) {
        Ok(m) => m,
        Err(err) => {
            emit_err("srx-gui-desktop argument error", &err);
            return ExitCode::FAILURE;
        }
    };
    match mode {
        DesktopMode::Help => {
            print_help();
            ExitCode::SUCCESS
        }
        DesktopMode::Version => {
            println!("srx-gui-desktop {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        DesktopMode::HeadlessSmoke => match run_headless_smoke() {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                emit_err("srx-gui-desktop smoke failed", &err);
                ExitCode::FAILURE
            }
        },
        DesktopMode::Live => {
            let host = match DesktopHost::new(800, 600, 0xFF12_151C, "desktop-live") {
                Ok(h) => h,
                Err(err) => {
                    emit_err("srx-gui-desktop init failed", &err.to_string());
                    return ExitCode::FAILURE;
                }
            };
            match host.run_window_loop("Prangri Desktop Host Spike") {
                Ok(()) => ExitCode::SUCCESS,
                Err(err) => {
                    emit_err("srx-gui-desktop window error", &err.to_string());
                    ExitCode::FAILURE
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn os_args(items: &[&str]) -> Vec<OsString> {
        items.iter().map(OsString::from).collect()
    }

    #[test]
    fn parses_supported_modes() {
        assert_eq!(parse_cli_args(os_args(&[])), Ok(DesktopMode::Live));
        assert_eq!(
            parse_cli_args(os_args(&["--headless-smoke"])),
            Ok(DesktopMode::HeadlessSmoke)
        );
        assert_eq!(parse_cli_args(os_args(&["--help"])), Ok(DesktopMode::Help));
        assert_eq!(parse_cli_args(os_args(&["-h"])), Ok(DesktopMode::Help));
        assert_eq!(parse_cli_args(os_args(&["help"])), Ok(DesktopMode::Help));
        assert_eq!(
            parse_cli_args(os_args(&["--version"])),
            Ok(DesktopMode::Version)
        );
        assert_eq!(parse_cli_args(os_args(&["-V"])), Ok(DesktopMode::Version));
    }

    #[test]
    fn rejects_extra_oversized_and_too_many_args() {
        assert!(parse_cli_args(os_args(&["--headless-smoke", "extra"])).is_err());
        let oversized = vec![OsString::from("x".repeat(cli_guard::MAX_CLI_ARG_BYTES + 1))];
        assert!(parse_cli_args(oversized).is_err());
        let too_many: Vec<OsString> = (0..=MAX_CLI_ARGS)
            .map(|i| OsString::from(format!("--flag-{i}")))
            .collect();
        assert!(parse_cli_args(too_many).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn rejects_non_utf8_os_arg() {
        use std::os::unix::ffi::OsStringExt as _;
        let invalid = vec![OsString::from_vec(vec![0xFF, 0xFE])];
        assert!(parse_cli_args(invalid).is_err());
    }

    #[test]
    fn scrubs_ansi_split_secrets_kv_pem_and_url_userinfo() {
        let samples = [
            ("--bad=\x1b[31mghp_\x1b[31msecret999", "secret999"),
            ("--bad=token=-----BEGIN PRIVATE KEY-----abc", "PRIVATE KEY"),
            ("--bad=https://alice:pw99@host/path", "pw99"),
        ];
        for (input, leak) in samples {
            let err = match parse_cli_args(os_args(&[input])) {
                Ok(mode) => panic!("expected error for {mode:?}"),
                Err(msg) => msg,
            };
            assert!(
                err.contains(cli_guard::REDACTED_TAG)
                    && !err.contains(leak)
                    && !err.contains('\x1b'),
                "failed to sanitize error: {err}"
            );
        }
    }
}
