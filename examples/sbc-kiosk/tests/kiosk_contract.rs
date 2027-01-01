//! Contract tests for the example kiosk. They run without a display.

use std::path::PathBuf;

use pn_example_sbc_kiosk::{
    Command, KioskApp, KioskArgs, MAX_CLI_ARG_BYTES, MAX_CLI_ARGS, collect_bounded_cli_args,
    parse_args, render_ppm, sanitize_cli_output,
};
use pn_ffi::sbc_kiosk::{KioskScreen, KioskSurface, MAX_KIOSK_INPUTS};
use pn_sbc::{KeyEvent, PaneId, SbcDeviceConfig, SbcFormat, SbcThemeId};

fn surface(format: SbcFormat) -> KioskSurface {
    KioskSurface {
        width: 640,
        height: 480,
        format,
        has_gamma_lut: true,
    }
}

fn app(config: &SbcDeviceConfig) -> KioskApp {
    match KioskApp::new(surface(SbcFormat::Rgb565), config) {
        Ok(app) => app,
        Err(err) => panic!("app: {err}"),
    }
}

fn press(app: &mut KioskApp, keys: &[KeyEvent]) -> usize {
    match app.on_keys(keys) {
        Ok(changed) => changed,
        Err(err) => panic!("on_keys: {err}"),
    }
}

fn type_text(app: &mut KioskApp, text: &str) {
    let keys: Vec<KeyEvent> = text.chars().map(KeyEvent::Char).collect();
    let _ = press(app, &keys);
}

fn editor_row(app: &KioskApp, row: u32) -> String {
    let Some(grid) = app.host().scene().pane(PaneId::Editor) else {
        panic!("editor pane");
    };
    let text: String = (0..grid.cols())
        .filter_map(|col| grid.cell(col, row).map(|c| c.ch))
        .collect();
    text.trim_end().to_owned()
}

fn run_args(argv: &[&str]) -> KioskArgs {
    match parse_args(argv.iter().copied()) {
        Ok(Command::Run(args)) => args,
        other => panic!("expected run for {argv:?}, got {other:?}"),
    }
}

#[test]
fn arguments_default_to_a_vt_guarded_run() {
    assert_eq!(run_args(&[]), KioskArgs::default());
    assert!(!run_args(&[]).allow_no_vt);
    assert_eq!(parse_args(["--help"]), Ok(Command::Help));
}

#[test]
fn arguments_select_config_inputs_and_preview() {
    let args = run_args(&[
        "--config",
        "/etc/prangri/kiosk.conf",
        "--input",
        "/dev/input/event0",
        "--input",
        "/dev/input/event2",
        "--allow-no-vt",
    ]);
    assert_eq!(args.config, Some(PathBuf::from("/etc/prangri/kiosk.conf")));
    assert_eq!(
        args.inputs,
        vec![
            PathBuf::from("/dev/input/event0"),
            PathBuf::from("/dev/input/event2")
        ]
    );
    assert!(args.allow_no_vt);
    assert_eq!(
        run_args(&["--render-ppm", "out.ppm"]).render_ppm,
        Some(PathBuf::from("out.ppm"))
    );
}

#[test]
fn bad_arguments_fail_without_echoing_them() {
    let mut too_many = Vec::new();
    let paths: Vec<String> = (0..=MAX_KIOSK_INPUTS)
        .map(|i| format!("/dev/input/event{i}"))
        .collect();
    for path in &paths {
        too_many.push("--input");
        too_many.push(path.as_str());
    }
    for argv in [
        vec!["--hostile\u{1b}[31m"],
        vec!["--config"],
        vec!["--input"],
        vec!["--render-ppm"],
        vec!["--config", "a", "--config", "b"],
        vec!["--render-ppm", "a", "--render-ppm", "b"],
        vec!["--allow-no-vt", "--allow-no-vt"],
        vec!["--input", "/dev/dri/card0"],
        vec![
            "--input",
            "/dev/input/event0",
            "--input",
            "/dev/input/event0",
        ],
        vec!["--render-ppm", "a", "--input", "/dev/input/event0"],
        vec!["--help", "--config", "a"],
        too_many,
    ] {
        let Err(msg) = parse_args(argv.iter().copied()) else {
            panic!("expected rejection for {argv:?}");
        };
        assert!(!msg.contains("hostile"), "{msg}");
        assert!(!msg.chars().any(char::is_control), "{msg:?}");
    }
}

#[test]
fn typing_edits_the_editor_pane() {
    let mut app = app(&SbcDeviceConfig::default());
    type_text(&mut app, "hi");
    assert_eq!(editor_row(&app, 0), "hi");
    let _ = press(&mut app, &[KeyEvent::Enter]);
    type_text(&mut app, "x");
    assert_eq!(editor_row(&app, 1), "x");
    let _ = press(&mut app, &[KeyEvent::Backspace, KeyEvent::Backspace]);
    type_text(&mut app, "!");
    assert_eq!(editor_row(&app, 0), "hi!");
}

#[test]
fn keys_without_a_meaning_report_no_change() {
    let mut app = app(&SbcDeviceConfig::default());
    assert_eq!(press(&mut app, &[KeyEvent::Escape, KeyEvent::Up]), 0);
    assert_eq!(press(&mut app, &[KeyEvent::Backspace]), 0);
    assert_eq!(press(&mut app, &[KeyEvent::Char('\u{1b}')]), 0);
    assert_eq!(press(&mut app, &[KeyEvent::Char('a')]), 1);
}

#[test]
fn long_input_wraps_and_the_newest_row_stays_visible() {
    let mut app = app(&SbcDeviceConfig::default());
    let Some(grid) = app.host().scene().pane(PaneId::Editor) else {
        panic!("editor pane");
    };
    let (cols, rows) = (grid.cols(), grid.rows());
    let wide = "w".repeat(cols as usize);
    type_text(&mut app, &wide);
    type_text(&mut app, "z");
    assert_eq!(editor_row(&app, 1), "z");

    for _ in 0..(rows * 20) {
        let _ = press(&mut app, &[KeyEvent::Enter]);
    }
    type_text(&mut app, "last");
    assert_eq!(editor_row(&app, rows - 1), "last");
    assert!(app.line_count() <= KioskApp::MAX_LINES);
}

#[test]
fn config_selects_theme_and_cvd_and_f6_toggles_cvd() {
    let config = SbcDeviceConfig {
        theme: SbcThemeId::HcLight,
        cvd_safe: true,
        ..SbcDeviceConfig::default()
    };
    let mut app = app(&config);
    assert_eq!(app.host().theme(), SbcThemeId::HcLight);
    assert!(app.host().cvd_safe());
    assert_eq!(press(&mut app, &[KeyEvent::F6]), 1);
    assert!(!app.host().cvd_safe());
}

#[test]
fn frames_are_complete_in_both_scanout_formats() {
    for (format, bytes_per_pixel) in [(SbcFormat::C8, 1), (SbcFormat::Rgb565, 2)] {
        let Ok(mut app) = KioskApp::new(surface(format), &SbcDeviceConfig::default()) else {
            panic!("app for {format:?}");
        };
        let Ok(frame) = app.frame() else {
            panic!("frame for {format:?}");
        };
        assert!(frame.stride_bytes >= 640 * bytes_per_pixel);
        assert_eq!(frame.bytes.len(), frame.stride_bytes as usize * 480);
        assert!(frame.bytes.iter().any(|&b| b != 0));
    }
}

#[test]
fn preview_renders_the_configured_mode_without_a_display() {
    let path = std::env::temp_dir().join(format!("sbc-kiosk-{}.ppm", std::process::id()));
    let Ok(config) = SbcDeviceConfig::parse(b"resolution = 320x240\nformat = rgb565\n") else {
        panic!("config");
    };
    assert_eq!(render_ppm(&config, &path), Ok(()));
    let bytes = std::fs::read(&path).unwrap_or_default();
    let _ = std::fs::remove_file(&path);
    assert!(bytes.starts_with(b"P6\n320 240\n255\n"));
}

#[test]
fn shipped_sample_config_matches_the_defaults() {
    assert_eq!(
        SbcDeviceConfig::parse(include_bytes!("../kiosk.conf")),
        Ok(SbcDeviceConfig::default())
    );
}

#[test]
fn render_ppm_rejects_symlinks_directories_and_reserved_paths() {
    let Ok(config) = SbcDeviceConfig::parse(b"resolution = 64x64\nformat = rgb565\n") else {
        panic!("config");
    };
    let dir = std::env::temp_dir().join(format!("sbc-kiosk-hardening-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(std::fs::create_dir_all(&dir).is_ok());

    assert!(render_ppm(&config, &dir).is_err());
    assert!(render_ppm(&config, std::path::Path::new("CON")).is_err());
    assert!(render_ppm(&config, std::path::Path::new("CONIN$")).is_err());
    assert!(render_ppm(&config, std::path::Path::new("CONOUT$")).is_err());

    #[cfg(unix)]
    {
        let victim = dir.join("victim.ppm");
        assert!(std::fs::write(&victim, "keep").is_ok());
        let link = dir.join("link.ppm");
        assert!(std::os::unix::fs::symlink(&victim, &link).is_ok());
        assert!(render_ppm(&config, &link).is_err());
        assert_eq!(
            std::fs::read_to_string(&victim).ok(),
            Some("keep".to_owned())
        );

        let real_sub = dir.join("real-sub");
        assert!(std::fs::create_dir_all(&real_sub).is_ok());
        let link_dir = dir.join("link-dir");
        assert!(std::os::unix::fs::symlink(&real_sub, &link_dir).is_ok());
        assert!(render_ppm(&config, &link_dir.join("nested").join("out.ppm")).is_err());
        assert!(!real_sub.join("nested").exists());
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cli_bounds_path_validation_key_filter_and_scrubbing() {
    use std::ffi::OsString;

    let too_many: Vec<OsString> = (0..=MAX_CLI_ARGS)
        .map(|i| OsString::from(i.to_string()))
        .collect();
    assert!(collect_bounded_cli_args(too_many).is_err());
    assert!(
        collect_bounded_cli_args(vec![OsString::from("a".repeat(MAX_CLI_ARG_BYTES + 1))]).is_err()
    );
    assert!(collect_bounded_cli_args(vec![OsString::from("bad\0arg")]).is_err());

    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt as _;
        assert!(collect_bounded_cli_args(vec![OsString::from_vec(vec![0xFF, 0xFE])]).is_err());
    }

    let big = "a".repeat(MAX_CLI_ARG_BYTES + 1);
    for bad in [
        vec!["--config", ""],
        vec!["--render-ppm", "--foo"],
        vec!["--config", "k\u{202E}.conf"],
        vec!["--render-ppm", "o\u{FE0F}.ppm"],
        vec!["--render-ppm", "CON"],
        vec!["--render-ppm", "CONIN$"],
        vec!["--render-ppm", "COM0"],
        vec!["--render-ppm", "LPT0.ppm"],
        vec!["--render-ppm", "CON .ppm"],
        vec!["--render-ppm", " out.ppm"],
        vec!["--render-ppm", "out*.ppm"],
        vec!["--render-ppm", "out?.ppm"],
        vec!["--render-ppm", "out|a.ppm"],
        vec!["--render-ppm", "out\"a.ppm"],
        vec!["--render-ppm", "out<a.ppm"],
        vec!["--render-ppm", "out>a.ppm"],
        vec!["--config", big.as_str()],
    ] {
        assert!(parse_args(bad).is_err(), "expected rejection");
    }

    let mut kiosk = app(&SbcDeviceConfig::default());
    assert_eq!(
        press(
            &mut kiosk,
            &[
                KeyEvent::Char('\u{202E}'),
                KeyEvent::Char('\u{200B}'),
                KeyEvent::Char('\u{FE0F}'),
            ]
        ),
        0
    );

    let hostile =
        "\x1b[31mBearer secret123\x1b[0m \u{202E}ghp_abc token=xyz https://user:pw@host.test/a";
    let clean = sanitize_cli_output(hostile);
    assert!(!clean.contains('\x1b'));
    assert!(!clean.contains('\u{202E}'));
    assert!(!clean.contains("secret123"));
    assert!(!clean.contains("ghp_abc"));
    assert!(!clean.contains("xyz"));
    assert!(!clean.contains("user:pw"));
    assert!(clean.contains("[REDACTED:K-INV-12]"));

    for (raw, leak) in [
        ("gh\x1bp_topsecret123", "topsecret123"),
        ("gh\x1b[p_barecsi456", "barecsi456"),
        ("gh\u{009B}p_c1split789", "c1split789"),
        ("sk\x1b[-ant-secret789", "secret789"),
        ("SRX\x1b[-SECRET:topsecret", "topsecret"),
        ("SRX-SECRET\x1b[:topsecret", "topsecret"),
        (
            "\x1b[-----BEGIN PRIVATE KEY-----\nMIIE_secret\n-----END PRIVATE KEY-----",
            "MIIE_secret",
        ),
        ("ghp_abc\x1b[31;1mdef999", "def999"),
        (
            "Authorization: -----BEGIN PRIVATE KEY-----\nMIIE_kv_pem\n-----END PRIVATE KEY-----",
            "MIIE_kv_pem",
        ),
        (
            "password=-----BEGIN PRIVATE KEY-----\nMIIE_pw_pem\n-----END PRIVATE KEY-----",
            "MIIE_pw_pem",
        ),
        ("https:\x1b[31m//user:splitpw@host.test/a", "splitpw"),
    ] {
        let out = sanitize_cli_output(raw);
        assert!(
            !out.contains(leak)
                && !out.contains("PRIVATE KEY")
                && !out.contains('\x1b')
                && out.contains("[REDACTED:K-INV-12]"),
            "leaked {leak:?} in {out:?} for {raw:?}"
        );
    }
}

#[test]
fn sbc_kiosk_binary_handles_help_and_hostile_stderr() {
    use std::process::Command as Proc;

    let bin = env!("CARGO_BIN_EXE_sbc-kiosk");
    let Ok(help) = Proc::new(bin).arg("--help").output() else {
        panic!("spawn help");
    };
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("USAGE:"));

    let Ok(hostile) = Proc::new(bin)
        .arg("\x1b[31m--bad=Bearer topsecret\u{202E}\x1b[0m")
        .output()
    else {
        panic!("spawn hostile");
    };
    assert!(!hostile.status.success());
    let stderr = String::from_utf8_lossy(&hostile.stderr);
    assert!(!stderr.contains('\x1b'));
    assert!(!stderr.contains('\u{202E}'));
    assert!(!stderr.contains("topsecret"));
}
