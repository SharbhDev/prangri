//! Forkable Prangri SBC kiosk.
//!
//! To make your own kiosk, change [`KioskApp::view_model`] (what the screen
//! shows) and [`KioskApp::apply_key`] (what a key does). The display, VT, input,
//! and signal handling stay in `pn_ffi::sbc_kiosk`.

#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};

use pn_ffi::sbc_input::validate_evdev_device_path;
use pn_ffi::sbc_kiosk::{KioskFrame, KioskScreen, KioskSurface, MAX_KIOSK_INPUTS};
use pn_sbc::{
    DisplaySurface, KeyEvent, PaneId, RiskTier, SbcDeviceConfig, SbcFormat, SbcFormatPreference,
    SbcHost, SbcResolution, SbcViewModel, WorkspaceKind,
};

/// Command-line help text.
pub const HELP: &str = "sbc-kiosk: example Prangri kiosk on SbcHost

USAGE:
    sbc-kiosk [--config PATH] [--input /dev/input/eventN]... [--allow-no-vt]
    sbc-kiosk [--config PATH] --render-ppm PATH

--config reads the device configuration. Without it, the defaults apply.
--input adds one keyboard. Repeat it for more keyboards.
--allow-no-vt runs without VT switch handling. Keys can then reach the console.
--render-ppm writes one frame to a file and exits. It needs no display.

SRX_DRM_DEVICE selects the DRM node. SRX_VT_DEVICE selects the VT.";

/// Parsed run options.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KioskArgs {
    pub config: Option<PathBuf>,
    pub inputs: Vec<PathBuf>,
    pub allow_no_vt: bool,
    pub render_ppm: Option<PathBuf>,
}

/// What the command line asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Help,
    Run(KioskArgs),
}

fn set_once(slot: &mut Option<PathBuf>, value: Option<String>, flag: &str) -> Result<(), String> {
    let value = value.ok_or_else(|| format!("missing path for {flag}"))?;
    if slot.replace(PathBuf::from(value)).is_some() {
        return Err(format!("duplicate flag {flag}"));
    }
    Ok(())
}

/// Parses the arguments after the program name. Errors do not repeat them.
pub fn parse_args<I, S>(argv: I) -> Result<Command, String>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    let argv: Vec<String> = argv.into_iter().map(Into::into).collect();
    if let [only] = argv.as_slice()
        && (only == "--help" || only == "-h")
    {
        return Ok(Command::Help);
    }
    let mut args = KioskArgs::default();
    let mut rest = argv.into_iter();
    while let Some(flag) = rest.next() {
        match flag.as_str() {
            "--config" => set_once(&mut args.config, rest.next(), "--config")?,
            "--render-ppm" => set_once(&mut args.render_ppm, rest.next(), "--render-ppm")?,
            "--allow-no-vt" => {
                if args.allow_no_vt {
                    return Err("duplicate flag --allow-no-vt".to_owned());
                }
                args.allow_no_vt = true;
            }
            "--input" => {
                let value = rest.next().ok_or("missing path for --input")?;
                if args.inputs.len() >= MAX_KIOSK_INPUTS {
                    return Err(format!("at most {MAX_KIOSK_INPUTS} --input flags"));
                }
                let path = PathBuf::from(value);
                validate_evdev_device_path(&path)
                    .map_err(|_| "--input needs a /dev/input/eventN path")?;
                if args.inputs.contains(&path) {
                    return Err("duplicate --input path".to_owned());
                }
                args.inputs.push(path);
            }
            _ => return Err("unknown argument (see --help)".to_owned()),
        }
    }
    if args.render_ppm.is_some() && !args.inputs.is_empty() {
        return Err("--render-ppm cannot use --input".to_owned());
    }
    Ok(Command::Run(args))
}

/// The kiosk application: a text log that the keyboard edits.
pub struct KioskApp {
    host: SbcHost,
    lines: Vec<String>,
    surface: KioskSurface,
}

impl KioskApp {
    /// Maximum count of retained text lines.
    pub const MAX_LINES: usize = 64;

    /// Builds the app for `surface` with the theme and CVD mode of `config`.
    pub fn new(surface: KioskSurface, config: &SbcDeviceConfig) -> Result<Self, String> {
        let host = SbcHost::new(
            surface.width,
            surface.height,
            surface.plane_caps(),
            config.theme,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            config.cvd_safe,
        )
        .map_err(|e| format!("SbcHost::new failed: {e}"))?;
        let mut app = Self {
            host,
            lines: vec![String::new()],
            surface,
        };
        app.publish()?;
        Ok(app)
    }

    /// Borrows the host, for tests and previews.
    #[must_use]
    pub const fn host(&self) -> &SbcHost {
        &self.host
    }

    /// Returns the count of retained text lines.
    #[must_use]
    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    /// Returns `(columns, rows)` of the editor pane, at least `(1, 1)`.
    fn editor_size(&self) -> (usize, usize) {
        self.host
            .scene()
            .pane(PaneId::Editor)
            .map_or((1, 1), |grid| {
                (grid.cols().max(1) as usize, grid.rows().max(1) as usize)
            })
    }

    /// Fork point: the content of each pane.
    fn view_model(&self, cvd_safe: bool) -> SbcViewModel {
        let (_, rows) = self.editor_size();
        let first = self.lines.len().saturating_sub(rows);
        let format = match self.surface.format {
            SbcFormat::C8 => "C8",
            SbcFormat::Rgb565 | SbcFormat::Unknown => "RGB565",
        };
        SbcViewModel {
            rail: ["KIOSK", "", "Type to add text", "F6: CVD colors"]
                .map(str::to_owned)
                .to_vec(),
            editor: self.lines[first..].to_vec(),
            diff: Vec::new(),
            terminal: vec![
                format!("theme: {}", self.host.theme().slug()),
                format!(
                    "mode: {}x{} {format}",
                    self.surface.width, self.surface.height
                ),
                format!("cvd: {}", if cvd_safe { "on" } else { "off" }),
            ],
            workspace: WorkspaceKind::IdeFull,
            risk_tier: RiskTier::Low,
            theme: self.host.theme(),
            cvd_safe,
            focused: PaneId::Editor,
        }
    }

    /// Fork point: what one key does. Returns `true` when state changed.
    fn apply_key(&mut self, key: KeyEvent, cvd_safe: &mut bool) -> bool {
        match key {
            KeyEvent::Char(ch) if !ch.is_control() => {
                let (cols, _) = self.editor_size();
                if self
                    .lines
                    .last()
                    .is_none_or(|line| line.chars().count() >= cols)
                {
                    self.new_line();
                }
                if let Some(line) = self.lines.last_mut() {
                    line.push(ch);
                }
                true
            }
            KeyEvent::Enter => {
                self.new_line();
                true
            }
            KeyEvent::Backspace => {
                let popped = self.lines.last_mut().and_then(String::pop).is_some();
                if !popped && self.lines.len() > 1 {
                    let _ = self.lines.pop();
                    return true;
                }
                popped
            }
            KeyEvent::F6 => {
                *cvd_safe = !*cvd_safe;
                true
            }
            _ => false,
        }
    }

    fn new_line(&mut self) {
        if self.lines.len() >= Self::MAX_LINES {
            let _ = self.lines.remove(0);
        }
        self.lines.push(String::new());
    }

    fn publish(&mut self) -> Result<bool, String> {
        self.publish_with(self.host.cvd_safe())
    }

    fn publish_with(&mut self, cvd_safe: bool) -> Result<bool, String> {
        let view = self.view_model(cvd_safe);
        self.host
            .apply_view_model(&view)
            .map_err(|e| format!("apply_view_model failed: {e}"))
    }
}

impl KioskScreen for KioskApp {
    fn on_keys(&mut self, keys: &[KeyEvent]) -> Result<usize, String> {
        let mut cvd_safe = self.host.cvd_safe();
        let mut changed = false;
        for &key in keys {
            changed |= self.apply_key(key, &mut cvd_safe);
        }
        if !changed {
            return Ok(0);
        }
        Ok(usize::from(self.publish_with(cvd_safe)?))
    }

    fn frame(&mut self) -> Result<KioskFrame<'_>, String> {
        let _ = self
            .host
            .flush_to_idle()
            .map_err(|e| format!("render failed: {e}"))?;
        let display = self.host.display();
        Ok(KioskFrame {
            bytes: display.framebuffer().front_bytes(),
            stride_bytes: display.spec().stride_bytes,
            palette: self.host.palette(),
        })
    }
}

/// Renders the first frame of `config` to a `PPM` file without a display.
///
/// `resolution = auto` renders at `1280x720`.
pub fn render_ppm(config: &SbcDeviceConfig, path: &Path) -> Result<(), String> {
    let (width, height) = match config.resolution {
        SbcResolution::Auto => (1280, 720),
        SbcResolution::Fixed { width, height } => (width, height),
    };
    let format = if config.format == SbcFormatPreference::Rgb565 {
        SbcFormat::Rgb565
    } else {
        SbcFormat::C8
    };
    let surface = KioskSurface {
        width,
        height,
        format,
        has_gamma_lut: true,
    };
    let mut app = KioskApp::new(surface, config)?;
    let _ = app.frame()?;
    std::fs::write(path, app.host().encode_front_ppm())
        .map_err(|e| format!("cannot write preview: {e}"))
}
