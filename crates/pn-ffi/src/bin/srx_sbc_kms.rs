//! Live Linux KMS/DRM host for the `srx-sbc` scene (`pn-ffi --features sbc-kms`).

#![deny(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use pn_ffi::sbc_input::validate_evdev_device_path;
use pn_ffi::sbc_kms::{KmsDisplay, drm_device_path, probe_drm};
use pn_sbc::{
    Cell, DisplaySurface, HeadlessDisplay, KeyEvent, PaneId, PixelColor, PlaneCaps, RiskTier,
    SLOT_FG_PRIMARY, SbcFormat, SbcScene, SbcThemeId, WorkspaceKind, argb_to_rgb,
    build_theme_palette, pack_rgb565, sbc_blitter_within_1080p_cap,
};

enum ParsedCli {
    Help,
    Run(CliArgs),
}

/// Maximum count of `--input` evdev devices in `--run` mode.
const MAX_INPUT_DEVICES: usize = 8;

#[derive(Debug, PartialEq, Eq)]
struct CliArgs {
    width: u32,
    height: u32,
    frames: u32,
    probe_only: bool,
    run: bool,
    inputs: Vec<PathBuf>,
}

/// Editor-pane cursor that turns decoded keys into cell edits.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct EditorCursor {
    col: u32,
    row: u32,
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
impl EditorCursor {
    /// Applies `keys` to the editor pane and returns the count of keys that changed it.
    fn apply(
        &mut self,
        scene: &mut SbcScene,
        keys: &[KeyEvent],
        fg: PixelColor,
        bg: PixelColor,
    ) -> usize {
        let Some(editor) = scene.pane_mut(PaneId::Editor) else {
            return 0;
        };
        let (cols, rows) = (editor.cols().max(1), editor.rows().max(1));
        let mut changed = 0usize;
        for key in keys {
            match *key {
                KeyEvent::Char(ch) => {
                    if editor
                        .set_cell(self.col, self.row, Cell::new(ch, fg, bg))
                        .is_ok()
                    {
                        changed += 1;
                    }
                    self.col += 1;
                    if self.col >= cols {
                        self.col = 0;
                        self.row = (self.row + 1) % rows;
                    }
                }
                KeyEvent::Enter => {
                    self.col = 0;
                    self.row = (self.row + 1) % rows;
                    changed += 1;
                }
                KeyEvent::Backspace => {
                    self.col = self.col.saturating_sub(1);
                    if editor
                        .set_cell(self.col, self.row, Cell::new(' ', fg, bg))
                        .is_ok()
                    {
                        changed += 1;
                    }
                }
                _ => {}
            }
        }
        changed
    }
}

const MAX_CLI_TOKEN_RAW_BYTES: usize = 4_096;
const MAX_CLI_TOKEN_CHARS: usize = 64;

fn truncate_utf8(raw: &str, max_bytes: usize) -> &str {
    if raw.len() <= max_bytes {
        return raw;
    }
    let mut end = max_bytes;
    while end > 0 && !raw.is_char_boundary(end) {
        end -= 1;
    }
    &raw[..end]
}

const fn is_invisible_or_bidi(ch: char) -> bool {
    matches!(
        ch,
        '\u{00AD}'
            | '\u{034F}'
            | '\u{0600}'..='\u{0605}'
            | '\u{061C}'
            | '\u{06DD}'
            | '\u{070F}'
            | '\u{0890}'..='\u{0891}'
            | '\u{08E2}'
            | '\u{115F}'..='\u{1160}'
            | '\u{17B4}'..='\u{17B5}'
            | '\u{180B}'..='\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{3164}'
            | '\u{FE00}'..='\u{FE0F}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{FFF9}'..='\u{FFFB}'
            | '\u{1BCA0}'..='\u{1BCA3}'
            | '\u{1D173}'..='\u{1D17A}'
            | '\u{E0000}'..='\u{E007F}'
            | '\u{E0100}'..='\u{E01EF}'
    )
}

fn sanitize_cli_token(raw: &str) -> String {
    let bounded = truncate_utf8(raw, MAX_CLI_TOKEN_RAW_BYTES);
    let mut out = String::new();
    let mut count = 0usize;
    for ch in bounded.chars() {
        if ch.is_control() || is_invisible_or_bidi(ch) {
            continue;
        }
        if count >= MAX_CLI_TOKEN_CHARS {
            out.push_str("...");
            break;
        }
        out.push(ch);
        count += 1;
    }
    out
}

fn json_escape(raw: &str) -> String {
    use core::fmt::Write;
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c if is_invisible_or_bidi(c) => {}
            c => out.push(c),
        }
    }
    out
}

fn parse_args_from<I, S>(iter: I) -> Result<ParsedCli, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let raw_args: Vec<String> = iter.into_iter().map(|s| s.as_ref().to_owned()).collect();
    let mut args = CliArgs {
        width: 1280,
        height: 720,
        frames: 1,
        probe_only: false,
        run: false,
        inputs: Vec::new(),
    };
    let mut seen_run = false;
    let mut seen_probe = false;
    let mut seen_frames = false;
    let mut seen_width = false;
    let mut seen_height = false;
    let mut idx = 0usize;
    while let Some(arg) = raw_args.get(idx) {
        idx += 1;
        match arg.as_str() {
            "--help" | "-h" => {
                if raw_args.len() > 1 {
                    return Err("unexpected argument with --help (expected only --help)".to_owned());
                }
                return Ok(ParsedCli::Help);
            }
            "--run" => {
                if seen_run {
                    return Err("duplicate flag --run".to_owned());
                }
                seen_run = true;
                args.run = true;
            }
            "--input" => {
                let value = raw_args
                    .get(idx)
                    .ok_or_else(|| "missing evdev path for --input".to_owned())?;
                idx += 1;
                if args.inputs.len() >= MAX_INPUT_DEVICES {
                    return Err(format!(
                        "at most {MAX_INPUT_DEVICES} --input devices are allowed"
                    ));
                }
                let path = PathBuf::from(value);
                validate_evdev_device_path(&path).map_err(|e| format!("invalid --input: {e}"))?;
                if args.inputs.contains(&path) {
                    return Err(format!("duplicate --input '{}'", sanitize_cli_token(value)));
                }
                args.inputs.push(path);
            }
            "--probe" => {
                if seen_probe {
                    return Err("duplicate flag --probe".to_owned());
                }
                seen_probe = true;
                args.probe_only = true;
            }
            "--frames" => {
                if seen_frames {
                    return Err("duplicate flag --frames".to_owned());
                }
                seen_frames = true;
                let value = raw_args
                    .get(idx)
                    .ok_or_else(|| "missing integer value for --frames".to_owned())?;
                idx += 1;
                let text = value.as_str();
                args.frames = text
                    .parse::<u32>()
                    .map_err(|e| format!("invalid --frames '{}': {e}", sanitize_cli_token(text)))?;
            }
            "--width" => {
                if seen_width {
                    return Err("duplicate flag --width".to_owned());
                }
                seen_width = true;
                let value = raw_args
                    .get(idx)
                    .ok_or_else(|| "missing integer value for --width".to_owned())?;
                idx += 1;
                let text = value.as_str();
                args.width = text
                    .parse::<u32>()
                    .map_err(|e| format!("invalid --width '{}': {e}", sanitize_cli_token(text)))?;
            }
            "--height" => {
                if seen_height {
                    return Err("duplicate flag --height".to_owned());
                }
                seen_height = true;
                let value = raw_args
                    .get(idx)
                    .ok_or_else(|| "missing integer value for --height".to_owned())?;
                idx += 1;
                let text = value.as_str();
                args.height = text
                    .parse::<u32>()
                    .map_err(|e| format!("invalid --height '{}': {e}", sanitize_cli_token(text)))?;
            }
            other => {
                return Err(format!(
                    "unknown argument '{}' (expected --probe --run --input PATH --frames N --width W --height H)",
                    sanitize_cli_token(other)
                ));
            }
        }
    }
    if args.run && (seen_probe || seen_frames) {
        return Err("--run cannot be combined with --probe or --frames".to_owned());
    }
    if !args.run && !args.inputs.is_empty() {
        return Err("--input requires --run".to_owned());
    }
    Ok(ParsedCli::Run(args))
}

fn parse_args() -> Result<ParsedCli, String> {
    parse_args_from(env::args().skip(1))
}

fn print_help() {
    println!(
        "srx-sbc-kms: live Linux KMS/DRM host for the Prangri SBC scene\n\
         \n\
         USAGE:\n\
         \tsrx-sbc-kms [--probe] [--frames N] [--width W] [--height H]\n\
         \tsrx-sbc-kms --run [--input /dev/input/eventN]... [--width W] [--height H]\n\
         \n\
         --run blocks in poll on the DRM, signal, and input descriptors with no timeout.\n\
         It repaints only on input or flip-complete events and exits on SIGTERM or SIGINT.\n\
         Set SRX_VT_DEVICE to make VT switch setup mandatory."
    );
}

fn scene_colors(
    format: SbcFormat,
    palette: &pn_sbc::C8Palette,
) -> Result<(PixelColor, PixelColor), String> {
    match format {
        SbcFormat::C8 => Ok((PixelColor::Indexed(SLOT_FG_PRIMARY), PixelColor::Indexed(0))),
        SbcFormat::Rgb565 => {
            let (fr, fg, fb) = argb_to_rgb(palette.get(SLOT_FG_PRIMARY).unwrap_or(0x00FF_FFFF));
            let (br, bg, bb) = argb_to_rgb(palette.get(0).unwrap_or(0));
            Ok((
                PixelColor::Rgb565(pack_rgb565(fr, fg, fb)),
                PixelColor::Rgb565(pack_rgb565(br, bg, bb)),
            ))
        }
        SbcFormat::Unknown => Err("unsupported scanout format".to_owned()),
    }
}

/// Software frame state that the KMS leaf scans out.
struct Frame {
    display: HeadlessDisplay,
    scene: SbcScene,
    palette: pn_sbc::C8Palette,
    fg: PixelColor,
    bg: PixelColor,
}

impl Frame {
    fn for_display(kms: &KmsDisplay) -> Result<Self, String> {
        let width = kms.width();
        let height = kms.height();
        if !sbc_blitter_within_1080p_cap(width, height) {
            return Err(format!("KMS mode {width}x{height} exceeds the 1080p cap"));
        }
        let caps = PlaneCaps::new(kms.format() == SbcFormat::C8, kms.caps().has_gamma_lut != 0);
        let palette = build_theme_palette(SbcThemeId::PrangriDark);
        let (fg, bg) = scene_colors(kms.format(), &palette)?;
        let display = HeadlessDisplay::new(width, height, caps)
            .map_err(|e| format!("HeadlessDisplay::new failed: {e}"))?;
        if display.format() != kms.format() {
            return Err(format!(
                "software format {:?} does not match KMS format {:?}",
                display.format(),
                kms.format()
            ));
        }
        let scene = SbcScene::new(
            width,
            height,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
            fg,
            bg,
        )
        .map_err(|e| format!("SbcScene::new failed: {e}"))?;
        Ok(Self {
            display,
            scene,
            palette,
            fg,
            bg,
        })
    }

    fn render(&mut self) -> Result<(), String> {
        let _ = self
            .display
            .render_and_present(&mut self.scene, &self.palette)
            .map_err(|e| format!("render failed: {e}"))?;
        Ok(())
    }
}

fn validate_mode(args: &CliArgs) -> Result<(), String> {
    if args.width == 0 || args.height == 0 {
        return Err("width and height must be non-zero".to_owned());
    }
    if !sbc_blitter_within_1080p_cap(args.width, args.height) {
        return Err(format!(
            "requested mode {}x{} exceeds the 1080p cap",
            args.width, args.height
        ));
    }
    Ok(())
}

fn run_host(args: CliArgs) -> Result<(), String> {
    let path = drm_device_path();
    let probe = probe_drm(Some(path.as_path())).map_err(|e| format!("KMS probe failed: {e}"))?;
    if args.probe_only {
        println!(
            "{{\"device\":\"{}\",\"has_c8\":{},\"has_gamma_lut\":{},\"format\":\"{:?}\",\"connector_width\":{},\"connector_height\":{}}}",
            json_escape(&probe.device),
            probe.caps.has_c8 != 0,
            probe.caps.has_gamma_lut != 0,
            probe.selected_format,
            probe.connector_width,
            probe.connector_height
        );
        return Ok(());
    }
    validate_mode(&args)?;
    if args.run {
        let stats = kiosk::run(&args, path.as_path())?;
        println!(
            "{{\"binary\":\"srx-sbc-kms\",\"mode\":\"run\",\"device\":\"{}\",\"wakeups\":{},\"repaints\":{},\"modesets\":{},\"flips\":{},\"keys\":{},\"idle_timers\":0}}",
            json_escape(&probe.device),
            stats.wakeups,
            stats.repaints,
            stats.modesets,
            stats.flips,
            stats.keys
        );
        return Ok(());
    }
    if args.frames == 0 || args.frames > 100_000 {
        return Err(format!("frames must be in 1..=100000, got {}", args.frames));
    }

    let mut kms = KmsDisplay::open(args.width, args.height, Some(path.as_path()))
        .map_err(|e| format!("KMS open failed: {e}"))?;
    let mut frame = Frame::for_display(&kms)?;
    let (fg, bg) = (frame.fg, frame.bg);
    for n in 0..args.frames {
        if let Some(editor) = frame.scene.pane_mut(PaneId::Editor) {
            let cols = editor.cols().max(1);
            let ch = if n % 2 == 0 { 'A' } else { 'B' };
            let _ = editor
                .set_cell(n % cols, 0, Cell::new(ch, fg, bg))
                .map_err(|e| format!("editor set_cell failed: {e}"))?;
        }
        frame.render().map_err(|e| format!("frame {n}: {e}"))?;
        let spec = frame.display.spec();
        kms.present(
            frame.display.framebuffer().front_bytes(),
            spec.stride_bytes,
            Some(&frame.palette),
        )
        .map_err(|e| format!("KMS present failed: {e}"))?;
    }

    println!(
        "{{\"binary\":\"srx-sbc-kms\",\"device\":\"{}\",\"width\":{},\"height\":{},\"format\":\"{:?}\",\"frames\":{},\"busy_write_rejects\":{},\"idle_timers\":0}}",
        json_escape(&probe.device),
        kms.width(),
        kms.height(),
        kms.format(),
        frame.display.presented_frames(),
        frame.display.swap_state().busy_write_rejects
    );
    Ok(())
}

/// Counters reported by the `--run` mode on exit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct RunStats {
    wakeups: u64,
    repaints: u64,
    modesets: u64,
    flips: u64,
    keys: u64,
}

#[cfg(not(target_os = "linux"))]
mod kiosk {
    use super::{CliArgs, RunStats};

    pub(super) fn run(_args: &CliArgs, _device: &std::path::Path) -> Result<RunStats, String> {
        Err("--run requires Linux KMS/DRM".to_owned())
    }
}

#[cfg(target_os = "linux")]
mod kiosk {
    use std::path::Path;

    use pn_ffi::sbc_input::EvdevReader;
    use pn_ffi::sbc_kms::{KmsDisplay, PresentKind};
    use pn_ffi::sbc_runtime::{SignalFd, VtGuard, poll_readable, vt_device_path};
    use pn_ffi::sbc_session::{KioskSession, SessionAction, classify_signal};
    use pn_sbc::DisplaySurface;

    use super::{CliArgs, EditorCursor, Frame, RunStats};

    /// Live kiosk state. Fields drop in order: the CRTC restore in `kms` runs
    /// before `vt` puts the console back in text mode.
    struct Kiosk {
        kms: KmsDisplay,
        vt: Option<VtGuard>,
        frame: Frame,
        cursor: EditorCursor,
        stats: RunStats,
    }

    impl Kiosk {
        fn present(&mut self) -> Result<PresentKind, String> {
            self.frame.render()?;
            let spec = self.frame.display.spec();
            self.kms
                .present_async(
                    self.frame.display.framebuffer().front_bytes(),
                    spec.stride_bytes,
                    Some(&self.frame.palette),
                )
                .map_err(|e| format!("KMS present failed: {e}"))
        }

        /// Executes `actions` in order. Returns `true` on `Exit`.
        fn execute(&mut self, actions: &[SessionAction]) -> Result<bool, String> {
            for action in actions {
                match action {
                    SessionAction::SetMaster => {
                        self.kms.set_master().map_err(|e| e.to_string())?;
                    }
                    SessionAction::DropMaster => {
                        self.kms.drop_master().map_err(|e| e.to_string())?;
                    }
                    SessionAction::AckVtRelease => {
                        if let Some(vt) = &self.vt {
                            vt.ack_release().map_err(|e| e.to_string())?;
                        }
                    }
                    SessionAction::AckVtAcquire => {
                        if let Some(vt) = &self.vt {
                            vt.ack_acquire().map_err(|e| e.to_string())?;
                        }
                    }
                    SessionAction::Modeset => {
                        self.kms.force_modeset();
                        let _ = self.present()?;
                        self.stats.modesets += 1;
                    }
                    SessionAction::Repaint => {
                        if self.present()? == PresentKind::FlipQueued {
                            self.stats.repaints += 1;
                        }
                    }
                    SessionAction::RestoreCrtc => {
                        self.kms.restore_crtc().map_err(|e| e.to_string())?;
                    }
                    SessionAction::RestoreVt => {
                        if let Some(vt) = &mut self.vt {
                            vt.restore();
                        }
                    }
                    SessionAction::Exit => return Ok(true),
                }
            }
            Ok(false)
        }
    }

    pub(super) fn run(args: &CliArgs, device: &Path) -> Result<RunStats, String> {
        // Block the session signals before the VT layer can send SIGUSR1.
        let mut signals =
            SignalFd::block_session_signals().map_err(|e| format!("signal setup failed: {e}"))?;
        let (vt_path, explicit) = vt_device_path();
        let vt = match VtGuard::open(&vt_path) {
            Ok(guard) => Some(guard),
            Err(err) if !explicit => {
                eprintln!("srx-sbc-kms warning: VT switch handling disabled: {err}");
                None
            }
            Err(err) => return Err(format!("VT setup failed: {err}")),
        };
        let mut readers = Vec::with_capacity(args.inputs.len());
        for path in &args.inputs {
            readers.push(EvdevReader::open(path).map_err(|e| format!("input open failed: {e}"))?);
        }
        let kms = KmsDisplay::open(args.width, args.height, Some(device))
            .map_err(|e| format!("KMS open failed: {e}"))?;
        let frame = Frame::for_display(&kms)?;
        let mut kiosk = Kiosk {
            kms,
            vt,
            frame,
            cursor: EditorCursor::default(),
            stats: RunStats::default(),
        };
        let mut session = KioskSession::new();
        let result = event_loop(&mut kiosk, &mut session, &mut signals, &mut readers);
        if result.is_err() {
            // Best effort: Drop of `kiosk` repeats the restore if this fails.
            let _ = kiosk.execute(&session.shutdown());
        }
        result.map(|()| kiosk.stats)
    }

    fn event_loop(
        kiosk: &mut Kiosk,
        session: &mut KioskSession,
        signals: &mut SignalFd,
        readers: &mut Vec<EvdevReader>,
    ) -> Result<(), String> {
        if kiosk.execute(&session.start())? {
            return Ok(());
        }
        loop {
            let mut fds = vec![kiosk.kms.raw_fd(), signals.raw_fd()];
            fds.extend(readers.iter().map(EvdevReader::raw_fd));
            let ready = poll_readable(&fds).map_err(|e| e.to_string())?;
            kiosk.stats.wakeups += 1;
            let mut actions = Vec::new();
            if ready.get(1).copied().unwrap_or(false) {
                for signo in signals.read_signals().map_err(|e| e.to_string())? {
                    if let Some(signal) = classify_signal(signo) {
                        actions.extend(session.on_signal(signal));
                    }
                }
            }
            if ready.first().copied().unwrap_or(false) {
                let flips = kiosk.kms.handle_drm_events().map_err(|e| e.to_string())?;
                for _ in 0..flips {
                    kiosk.stats.flips += 1;
                    actions.extend(session.on_flip_complete());
                }
            }
            let mut gone = Vec::new();
            for (idx, reader) in readers.iter_mut().enumerate() {
                if !ready.get(idx + 2).copied().unwrap_or(false) {
                    continue;
                }
                match reader.read_keys() {
                    Ok(keys) => {
                        kiosk.stats.keys += keys.len() as u64;
                        if session.is_active() {
                            let (fg, bg) = (kiosk.frame.fg, kiosk.frame.bg);
                            let changed = kiosk.cursor.apply(&mut kiosk.frame.scene, &keys, fg, bg);
                            actions.extend(session.on_input(changed));
                        }
                    }
                    Err(err) => {
                        eprintln!("srx-sbc-kms warning: input device removed: {err}");
                        gone.push(idx);
                    }
                }
            }
            for idx in gone.into_iter().rev() {
                let _ = readers.remove(idx);
            }
            if kiosk.execute(&actions)? {
                return Ok(());
            }
        }
    }
}

fn main() -> ExitCode {
    match parse_args() {
        Ok(ParsedCli::Help) => {
            print_help();
            ExitCode::SUCCESS
        }
        Ok(ParsedCli::Run(args)) => match run_host(args) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("srx-sbc-kms error: {err}");
                ExitCode::FAILURE
            }
        },
        Err(err) => {
            eprintln!("srx-sbc-kms error: {err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_escape_escapes_quotes_backslashes_and_controls() {
        assert_eq!(
            json_escape(
                "/dev/dri/\"card0\"\\\n\r\t\0\x7f\u{0085}\u{009B}\u{202E}\u{200B}\u{0600}\u{1BCA0}\u{E0041}"
            ),
            "/dev/dri/\\\"card0\\\"\\\\\\n\\r\\t\\u0000\\u007f\\u0085\\u009b"
        );
        assert_eq!(json_escape("/dev/dri/card0"), "/dev/dri/card0");
    }

    #[test]
    fn parse_args_accepts_run_mode_with_bounded_input_devices() {
        let Ok(ParsedCli::Run(args)) = parse_args_from([
            "--run",
            "--input",
            "/dev/input/event0",
            "--input",
            "/dev/input/event3",
        ]) else {
            panic!("expected --run to parse");
        };
        assert!(args.run);
        assert_eq!(
            args.inputs,
            vec![
                PathBuf::from("/dev/input/event0"),
                PathBuf::from("/dev/input/event3")
            ]
        );
        assert!(matches!(
            parse_args_from(["--run"]),
            Ok(ParsedCli::Run(CliArgs { run: true, .. }))
        ));
    }

    #[test]
    fn parse_args_rejects_run_conflicts_and_bad_inputs() {
        let too_many: Vec<String> = (0..=MAX_INPUT_DEVICES)
            .flat_map(|i| ["--input".to_owned(), format!("/dev/input/event{i}")])
            .chain(["--run".to_owned()])
            .collect();
        for argv in [
            vec!["--run".to_owned(), "--run".to_owned()],
            vec!["--run".to_owned(), "--probe".to_owned()],
            vec!["--run".to_owned(), "--frames".to_owned(), "2".to_owned()],
            vec!["--input".to_owned(), "/dev/input/event0".to_owned()],
            vec!["--run".to_owned(), "--input".to_owned()],
            vec![
                "--run".to_owned(),
                "--input".to_owned(),
                "/dev/dri/card0".to_owned(),
            ],
            vec![
                "--run".to_owned(),
                "--input".to_owned(),
                "/dev/input/event0".to_owned(),
                "--input".to_owned(),
                "/dev/input/event0".to_owned(),
            ],
            too_many,
        ] {
            let Err(msg) = parse_args_from(&argv) else {
                panic!("expected rejection for {argv:?}");
            };
            assert!(
                !msg.chars()
                    .any(|c| c.is_control() || is_invisible_or_bidi(c)),
                "unsafe char in error: {msg:?}"
            );
        }
    }

    #[test]
    fn typed_keys_edit_the_editor_pane_and_report_changes() {
        let palette = build_theme_palette(SbcThemeId::PrangriDark);
        let Ok((fg, bg)) = scene_colors(SbcFormat::Rgb565, &palette) else {
            panic!("RGB565 colors");
        };
        let Ok(mut scene) = SbcScene::new(
            640,
            480,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
            fg,
            bg,
        ) else {
            panic!("scene");
        };
        let mut cursor = EditorCursor::default();
        let keys = [
            KeyEvent::Char('h'),
            KeyEvent::Char('i'),
            KeyEvent::Enter,
            KeyEvent::Char('x'),
            KeyEvent::Backspace,
        ];
        assert_eq!(cursor.apply(&mut scene, &keys, fg, bg), 5);
        assert_eq!(cursor, EditorCursor { col: 0, row: 1 });
        let Some(editor) = scene.pane_mut(PaneId::Editor) else {
            panic!("editor pane");
        };
        assert_eq!(editor.cell(0, 0).map(|c| c.ch), Some('h'));
        assert_eq!(editor.cell(1, 0).map(|c| c.ch), Some('i'));
        assert_eq!(editor.cell(0, 1).map(|c| c.ch), Some(' '));
        // Keys with no editor meaning change nothing and must not repaint.
        assert_eq!(
            cursor.apply(&mut scene, &[KeyEvent::F6, KeyEvent::Escape], fg, bg),
            0
        );
    }

    #[test]
    fn parse_args_from_handles_valid_and_rejects_duplicates_and_bad_flags() {
        assert!(matches!(parse_args_from(["--help"]), Ok(ParsedCli::Help)));
        assert!(matches!(parse_args_from(["-h"]), Ok(ParsedCli::Help)));
        assert!(parse_args_from(["--help", "--bogus"]).is_err());
        assert!(parse_args_from(["--probe", "--probe"]).is_err());
        let parsed = parse_args_from(["--width", "640", "--height", "480", "--frames", "5"]);
        assert!(matches!(
            parsed,
            Ok(ParsedCli::Run(CliArgs {
                width: 640,
                height: 480,
                frames: 5,
                probe_only: false,
                run: false,
                ..
            }))
        ));
        assert!(parse_args_from(["--frames", "1", "--frames", "2"]).is_err());
        assert!(parse_args_from(["--width", "640", "--width", "800"]).is_err());
        assert!(parse_args_from(["--height", "480", "--height", "600"]).is_err());
        assert!(parse_args_from(["--frames"]).is_err());
        assert!(parse_args_from(["--bogus"]).is_err());

        let hostile = format!(
            "bad\x1b[31m\x7f\u{009B}\u{202E}\u{200B}\u{0600}\u{1BCA0}\u{E0041}{}",
            "x".repeat(8_192)
        );
        for argv in [
            vec!["--frames".to_owned(), hostile.clone()],
            vec!["--width".to_owned(), hostile.clone()],
            vec!["--height".to_owned(), hostile.clone()],
            vec![hostile],
        ] {
            let Err(msg) = parse_args_from(argv) else {
                panic!("expected parse_args_from to reject hostile token");
            };
            assert!(
                msg.len() < 180,
                "error too long ({} bytes): {msg}",
                msg.len()
            );
            assert!(
                !msg.chars()
                    .any(|ch| ch.is_control() || is_invisible_or_bidi(ch)),
                "unsafe char leaked into error: {msg:?}"
            );
        }
    }
}
