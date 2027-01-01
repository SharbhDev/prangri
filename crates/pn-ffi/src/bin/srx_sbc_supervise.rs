//! `srx-sbc-supervise`: external `G14-HW-PI-ZERO` measurement of `srx-sbc-kms --run`.
//!
//! The supervisor creates a `uinput` keyboard, starts the display process on its
//! evdev node, waits for a dormant window, and samples `/proc/<pid>` from outside.
//! It then floods the keyboard at `30 Hz` and samples the CPU of the display process.
//! It prints one `pn-measured-evidence/1` record on stdout and writes no file.
//! Only a Raspberry Pi Zero 2 W host gets the `Measured` tag.

#[path = "cli_guard/mod.rs"]
mod cli_guard;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use pn_ffi::sbc_evidence::{
    FLOOD_HZ, G14Results, MIN_FLOOD_SECS, MIN_IDLE_SECS, ProcSample, cpu_millipct,
    is_full_commit_id, is_unsafe_evidence_char,
};

const DISPLAY_BINARY: &str = "srx-sbc-kms";
const DEFAULT_SETTLE_SECS: u64 = 5;
const MAX_WINDOW_SECS: u64 = 3_600;
const MAX_SUPERVISE_ARGS: usize = 32;
const MAX_DISPLAY_PATH_BYTES: usize = 4_096;
const MAX_STDERR_ERROR_BYTES: usize = 256;
const MAX_STDERR_RAW_SCAN_BYTES: usize = 1_024;

fn sanitize_stderr_error(raw: &str) -> String {
    let scrubbed = cli_guard::sanitize_terminal_text(raw);
    let end = if scrubbed.len() <= MAX_STDERR_RAW_SCAN_BYTES {
        scrubbed.len()
    } else {
        let mut idx = MAX_STDERR_RAW_SCAN_BYTES;
        while !scrubbed.is_char_boundary(idx) {
            idx -= 1;
        }
        idx
    };
    let mut out = String::with_capacity(end.min(MAX_STDERR_ERROR_BYTES));
    for ch in scrubbed[..end].chars() {
        if is_unsafe_evidence_char(ch) {
            continue;
        }
        if out.len().saturating_add(ch.len_utf8()) > MAX_STDERR_ERROR_BYTES {
            break;
        }
        out.push(ch);
    }
    out
}

#[derive(Debug, PartialEq, Eq)]
struct CliArgs {
    commit: String,
    display: Option<PathBuf>,
    settle_secs: u64,
    idle_secs: u64,
    flood_secs: u64,
    flood_hz: u64,
}

enum ParsedCli {
    Help,
    Run(CliArgs),
}

fn parse_secs(flag: &str, value: Option<&String>, min: u64) -> Result<u64, String> {
    let raw = value.ok_or_else(|| format!("missing value for {flag}"))?;
    let secs = raw
        .parse::<u64>()
        .map_err(|_| format!("{flag} needs an integer"))?;
    if secs < min || secs > MAX_WINDOW_SECS {
        return Err(format!("{flag} must be in {min}..={MAX_WINDOW_SECS}"));
    }
    Ok(secs)
}

fn parse_args_from<I, S>(raw: I) -> Result<ParsedCli, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let raw: Vec<String> = raw
        .into_iter()
        .take(MAX_SUPERVISE_ARGS + 1)
        .map(|s| s.as_ref().to_owned())
        .collect();
    if raw.len() > MAX_SUPERVISE_ARGS {
        return Err("too many arguments".to_owned());
    }
    let mut commit = None;
    let mut args = CliArgs {
        commit: String::new(),
        display: None,
        settle_secs: DEFAULT_SETTLE_SECS,
        idle_secs: MIN_IDLE_SECS,
        flood_secs: MIN_FLOOD_SECS,
        flood_hz: FLOOD_HZ,
    };
    let mut seen: Vec<String> = Vec::new();
    let mut idx = 0;
    while idx < raw.len() {
        let flag = raw[idx].as_str();
        let value = raw.get(idx + 1);
        idx += 2;
        if matches!(flag, "--help" | "-h") {
            if raw.len() > 1 {
                return Err("unexpected argument with --help".to_owned());
            }
            return Ok(ParsedCli::Help);
        }
        if seen.iter().any(|s| s == flag) {
            return Err(format!("duplicate flag {flag}"));
        }
        match flag {
            "--commit" => {
                let sha = value.ok_or("missing value for --commit")?;
                if !is_full_commit_id(sha) {
                    return Err("--commit needs a 40-digit lowercase hex id".to_owned());
                }
                commit = Some(sha.clone());
            }
            "--display" => {
                let raw_path = value.ok_or("missing value for --display")?;
                if raw_path.is_empty()
                    || raw_path.len() > MAX_DISPLAY_PATH_BYTES
                    || raw_path.chars().any(is_unsafe_evidence_char)
                {
                    return Err("--display path is invalid".to_owned());
                }
                let path = PathBuf::from(raw_path);
                if path
                    .components()
                    .any(|c| matches!(c, std::path::Component::ParentDir))
                    || path.file_name().and_then(|n| n.to_str()) != Some(DISPLAY_BINARY)
                {
                    return Err(format!("--display must name the {DISPLAY_BINARY} binary"));
                }
                args.display = Some(path);
            }
            "--settle-secs" => args.settle_secs = parse_secs(flag, value, 1)?,
            "--idle-secs" => args.idle_secs = parse_secs(flag, value, MIN_IDLE_SECS)?,
            "--flood-secs" => args.flood_secs = parse_secs(flag, value, MIN_FLOOD_SECS)?,
            "--flood-hz" => {
                let hz = value
                    .and_then(|v| v.parse::<u64>().ok())
                    .ok_or("--flood-hz needs an integer")?;
                if hz != FLOOD_HZ {
                    return Err(format!("--flood-hz must be {FLOOD_HZ} for G14"));
                }
                args.flood_hz = hz;
            }
            _ => {
                return Err(
                    "unknown argument (expected --commit SHA --display PATH --settle-secs N \
                     --idle-secs N --flood-secs N --flood-hz 30)"
                        .to_owned(),
                );
            }
        }
        seen.push(flag.to_owned());
    }
    args.commit = commit.ok_or("--commit SHA is required")?;
    Ok(ParsedCli::Run(args))
}

/// Builds the display argv. The record copies it into `command`.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn display_command(display: &Path, input: &Path) -> Vec<String> {
    vec![
        display.display().to_string(),
        "--run".to_owned(),
        "--input".to_owned(),
        input.display().to_string(),
    ]
}

/// One measured window: samples at its start and end and its length.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Window {
    start: ProcSample,
    end: ProcSample,
    elapsed_ms: u64,
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
impl Window {
    fn cpu_millipct(&self, clk_tck: u64) -> Result<u64, String> {
        cpu_millipct(
            self.end.cpu_ticks_since(&self.start),
            clk_tck,
            self.elapsed_ms,
        )
        .ok_or_else(|| "cannot compute CPU: zero clock rate or window".to_owned())
    }
}

/// Converts the dormant and flood windows into the `G14` results.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn g14_results(
    idle: &Window,
    flood: &Window,
    clk_tck: u64,
    flood_hz: u64,
    flood_secs: u64,
) -> Result<G14Results, String> {
    Ok(G14Results {
        idle_secs: idle.elapsed_ms / 1_000,
        idle_rss_bytes: idle.end.rss_bytes,
        dormant_cpu_millipct: idle.cpu_millipct(clk_tck)?,
        idle_voluntary_ctxt_switches: idle.end.voluntary_switches_since(&idle.start),
        flood_hz,
        flood_secs,
        flood_cpu_millipct: flood.cpu_millipct(clk_tck)?,
    })
}

fn print_help() {
    println!(
        "srx-sbc-supervise: measure G14-HW-PI-ZERO from outside the display process.\n\
         \n\
         USAGE:\n\
         \tsrx-sbc-supervise --commit SHA [--display PATH] [--settle-secs N]\n\
         \t                  [--idle-secs N] [--flood-secs N] [--flood-hz 30]\n\
         \n\
         It starts srx-sbc-kms --run on a uinput keyboard, samples /proc/<pid> over a\n\
         dormant window of 60 s or more, then floods the keyboard at 30 Hz.\n\
         It prints one pn-measured-evidence/1 record on stdout and writes no file.\n\
         Only a Raspberry Pi Zero 2 W host gets the Measured tag."
    );
}

#[cfg(not(target_os = "linux"))]
fn supervise(_args: &CliArgs) -> Result<(String, bool), String> {
    Err("srx-sbc-supervise requires Linux /proc, uinput, and KMS/DRM".to_owned())
}

#[cfg(target_os = "linux")]
fn supervise(args: &CliArgs) -> Result<(String, bool), String> {
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    use pn_ffi::sbc_evidence::{G14_GATE, HostInfo, evidence_record, now_unix};
    use pn_ffi::sbc_runtime::{clock_ticks_per_sec, send_sigterm};
    use pn_ffi::sbc_uinput::{FloodPlan, UinputDevice};

    /// Kills the child if the supervisor stops early, so no display process leaks.
    struct ChildGuard(std::process::Child);
    impl Drop for ChildGuard {
        fn drop(&mut self) {
            if let Ok(None) = self.0.try_wait() {
                let _ = send_sigterm(self.0.id());
                for _ in 0..50 {
                    if let Ok(Some(_)) = self.0.try_wait() {
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(100));
                }
                let _ = self.0.kill();
                let _ = self.0.wait();
            }
        }
    }

    fn window(
        pid: u32,
        secs: u64,
        during: impl FnOnce() -> Result<(), String>,
    ) -> Result<Window, String> {
        let start = ProcSample::read(pid)?;
        let t0 = Instant::now();
        during()?;
        let end = ProcSample::read(pid)?;
        let elapsed_ms = u64::try_from(t0.elapsed().as_millis()).unwrap_or(u64::MAX);
        if elapsed_ms < secs.saturating_mul(1_000) {
            return Err(format!(
                "window ended after {elapsed_ms} ms, before {secs} s"
            ));
        }
        Ok(Window {
            start,
            end,
            elapsed_ms,
        })
    }

    let host = HostInfo::read()?;
    let clk_tck = clock_ticks_per_sec();
    if clk_tck == 0 {
        return Err("sysconf(_SC_CLK_TCK) failed".to_owned());
    }
    let plan = FloodPlan::new(args.flood_hz, args.flood_secs).map_err(|e| e.to_string())?;
    let mut keyboard = UinputDevice::create().map_err(|e| e.to_string())?;
    let node = keyboard.event_node(3_000).map_err(|e| e.to_string())?;
    let display = match &args.display {
        Some(path) => path.clone(),
        None => std::env::current_exe()
            .map_err(|e| format!("cannot locate current_exe: {e}"))?
            .with_file_name(DISPLAY_BINARY),
    };
    let argv = display_command(&display, &node);
    let child = Command::new(&argv[0])
        .args(&argv[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .spawn()
        .map_err(|e| format!("cannot start {}: {e}", display.display()))?;
    let mut guard = ChildGuard(child);
    let pid = guard.0.id();

    std::thread::sleep(Duration::from_secs(args.settle_secs));
    if let Ok(Some(status)) = guard.0.try_wait() {
        return Err(format!("display process exited during settle: {status}"));
    }
    let idle = window(pid, args.idle_secs, || {
        std::thread::sleep(Duration::from_secs(args.idle_secs));
        Ok(())
    })?;
    let flood = window(pid, args.flood_secs, || {
        keyboard.flood(plan).map(|_| ()).map_err(|e| e.to_string())
    })?;
    if let Ok(Some(status)) = guard.0.try_wait() {
        return Err(format!(
            "display process exited during measurement: {status}"
        ));
    }
    send_sigterm(pid).map_err(|e| e.to_string())?;
    let status = guard.0.wait().map_err(|e| format!("wait failed: {e}"))?;
    if !status.success() {
        return Err(format!("display process exit after SIGTERM: {status}"));
    }

    let results = g14_results(&idle, &flood, clk_tck, plan.hz(), plan.secs())?;
    let record = evidence_record(
        G14_GATE,
        now_unix(),
        &host,
        &args.commit,
        &argv.join(" "),
        &results.to_json(),
    );
    Ok((record, results.passed()))
}

fn main() -> ExitCode {
    let raw_args = match cli_guard::collect_cli_args_os(
        std::env::args_os().skip(1),
        MAX_SUPERVISE_ARGS,
        cli_guard::MAX_CLI_ARG_BYTES,
    ) {
        Ok(args) => args,
        Err(err) => {
            eprintln!("srx-sbc-supervise error: {}", sanitize_stderr_error(&err));
            return ExitCode::FAILURE;
        }
    };
    let args = match parse_args_from(&raw_args) {
        Ok(ParsedCli::Help) => {
            print_help();
            return ExitCode::SUCCESS;
        }
        Ok(ParsedCli::Run(args)) => args,
        Err(err) => {
            eprintln!("srx-sbc-supervise error: {}", sanitize_stderr_error(&err));
            return ExitCode::FAILURE;
        }
    };
    match supervise(&args) {
        Ok((record, passed)) => {
            println!("{record}");
            if passed {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(err) => {
            eprintln!("srx-sbc-supervise error: {}", sanitize_stderr_error(&err));
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

    fn sample(rss_bytes: u64, cpu_ticks: u64, voluntary_ctxt_switches: u64) -> ProcSample {
        ProcSample {
            rss_bytes,
            cpu_ticks,
            voluntary_ctxt_switches,
        }
    }

    #[test]
    fn parse_args_defaults_to_the_spec_windows() {
        let Ok(ParsedCli::Run(args)) = parse_args_from(["--commit", SHA]) else {
            panic!("expected defaults");
        };
        assert_eq!(
            args,
            CliArgs {
                commit: SHA.to_owned(),
                display: None,
                settle_secs: DEFAULT_SETTLE_SECS,
                idle_secs: 60,
                flood_secs: 10,
                flood_hz: 30,
            }
        );
        assert!(matches!(parse_args_from(["--help"]), Ok(ParsedCli::Help)));
    }

    #[test]
    fn parse_args_rejects_bad_or_short_settings() {
        for argv in [
            vec![],
            vec!["--commit", "abc"],
            vec!["--commit", SHA, "--commit", SHA],
            vec!["--commit", SHA, "--idle-secs", "59"],
            vec!["--commit", SHA, "--flood-secs", "9"],
            vec!["--commit", SHA, "--flood-hz", "60"],
            vec!["--commit", SHA, "--display", "/usr/bin/other"],
            vec!["--commit", SHA, "--idle-secs"],
            vec!["--commit", SHA, "--probe", "x"],
        ] {
            assert!(parse_args_from(&argv).is_err(), "{argv:?}");
        }
    }

    #[test]
    fn display_command_runs_the_kiosk_on_the_injector_node() {
        let argv = display_command(
            Path::new("/usr/local/bin/srx-sbc-kms"),
            Path::new("/dev/input/event4"),
        );
        assert_eq!(
            argv.join(" "),
            "/usr/local/bin/srx-sbc-kms --run --input /dev/input/event4"
        );
        assert!(
            !argv
                .iter()
                .any(|a| a == "--probe" || a == "--help" || a == "--allow-no-vt"),
            "the measured kiosk must keep VT switch handling"
        );
    }

    #[test]
    fn results_come_from_the_external_windows() {
        let idle = Window {
            start: sample(20_000 * 1024, 100, 7),
            end: sample(20_480 * 1024, 100, 7),
            elapsed_ms: 60_004,
        };
        let flood = Window {
            start: sample(20_480 * 1024, 100, 7),
            end: sample(20_480 * 1024, 130, 307),
            elapsed_ms: 10_000,
        };
        let Ok(r) = g14_results(&idle, &flood, 100, 30, 10) else {
            panic!("results");
        };
        assert_eq!(r.idle_secs, 60);
        assert_eq!(r.idle_rss_bytes, 20_480 * 1024);
        assert_eq!(r.dormant_cpu_millipct, 0);
        assert_eq!(r.idle_voluntary_ctxt_switches, 0);
        assert_eq!(r.flood_cpu_millipct, 3_000);
        assert!(r.passed());

        let busy = Window {
            end: sample(20_480 * 1024, 101, 8),
            ..idle
        };
        let Ok(r) = g14_results(&busy, &flood, 100, 30, 10) else {
            panic!("results");
        };
        assert_eq!(
            r.idle_voluntary_ctxt_switches, 1,
            "one wake breaks zero timers"
        );
        assert!(!r.passed());
        assert!(g14_results(&idle, &flood, 0, 30, 10).is_err());
    }

    #[test]
    fn parse_args_and_stderr_sanitizer_enforce_m30_hardening() {
        let too_many: Vec<&str> = std::iter::repeat_n("--help", MAX_SUPERVISE_ARGS + 1).collect();
        assert!(parse_args_from(&too_many).is_err());
        assert!(parse_args_from(["--help", "--bogus"]).is_err());

        let too_long_display = format!("/{}/srx-sbc-kms", "a".repeat(MAX_DISPLAY_PATH_BYTES));
        for bad_display in [
            "/usr/bin/../bin/srx-sbc-kms",
            "/tmp/\x1b[31m/srx-sbc-kms",
            "/tmp/\u{202E}/srx-sbc-kms",
            too_long_display.as_str(),
        ] {
            assert!(
                parse_args_from(["--commit", SHA, "--display", bad_display]).is_err(),
                "{bad_display:?}"
            );
        }

        let mut hostile =
            "err \x1b[31m\u{202E}\u{200B}\u{0600}\u{1BCA0}\u{1D173}\u{E0041}Bearer s3cr3t ghp_tok123 "
                .to_owned();
        hostile.push_str(&"x".repeat(2_048));
        let cleaned = sanitize_stderr_error(&hostile);
        assert!(cleaned.len() <= MAX_STDERR_ERROR_BYTES);
        assert!(!cleaned.chars().any(is_unsafe_evidence_char));
        assert!(!cleaned.contains("[31m"));
        assert!(!cleaned.contains("s3cr3t"));
        assert!(!cleaned.contains("ghp_tok123"));
        assert!(cleaned.contains(cli_guard::REDACTED_TAG));
        for (raw, leak) in [
            ("gh\x1bp_topsecret123", "topsecret123"),
            ("SRX-SEC\x1bRET:srxleak001", "srxleak001"),
            ("gh\x1b[p_barecsi456", "barecsi456"),
            ("gh\u{009B}p_c1split789", "c1split789"),
            ("sk\x1b[-ant-secret789", "secret789"),
            ("sk\x1b[-proj-secret789", "secret789"),
            ("SRX\x1b[-SECRET:topsecret", "topsecret"),
            ("SRX-SECRET\x1b[:topsecret", "topsecret"),
            (
                "\x1b[-----BEGIN PRIVATE KEY-----\nMIIE_secret_body\n-----END PRIVATE KEY-----",
                "MIIE_secret_body",
            ),
            ("sk\u{009B}-ant-secret789", "secret789"),
            ("ghp_abc\x1b[31;1mdef999", "def999"),
            ("err: gh\x1bp_m40one \x1b[31;ghp_m40two", "m40one"),
            ("err: gh\x1bp_m40one \x1b[31;ghp_m40two", "m40two"),
            ("err: gh\x1b[p_m40bare \x1b[31;ghp_m40tail", "m40bare"),
            ("err: sk\x1b[-ant-m40ant \x1b[31;ghp_m40tail2", "m40ant"),
            ("err: SRX-SECRET\x1b[:m40col \x1b[31;ghp_m40tail3", "m40col"),
            (
                "err: ghp_abc\x1b[31;1mm40semi \x1b[31;ghp_m40tail4",
                "m40semi",
            ),
            (
                "err: ht\x1b[31mtps://alice:m40urlpw@host.test/a \x1b[31;ghp_m40tail5",
                "m40urlpw",
            ),
        ] {
            let out = cli_guard::sanitize_terminal_text(raw);
            assert!(
                !out.contains(leak)
                    && !out.contains("PRIVATE KEY")
                    && !out.contains('\x1b')
                    && out.contains(cli_guard::REDACTED_TAG),
                "leaked canary for {raw:?}: {out:?}"
            );
        }
        assert_eq!(
            cli_guard::sanitize_terminal_text(
                "\x1b[31merr: ghp_plain111 and gh\x1bp_split222\x1b[0m"
            ),
            "err: [REDACTED:K-INV-12] and [REDACTED:K-INV-12]"
        );
        assert_eq!(
            cli_guard::sanitize_terminal_text("\x1b[H\x1b[2J\x1b[31mhello\x1b[0m"),
            "hello"
        );
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStringExt;
            let invalid = std::ffi::OsString::from_vec(vec![0xFF]);
            assert!(
                cli_guard::collect_cli_args_os(
                    [invalid],
                    MAX_SUPERVISE_ARGS,
                    cli_guard::MAX_CLI_ARG_BYTES
                )
                .is_err()
            );
        }
    }
}
