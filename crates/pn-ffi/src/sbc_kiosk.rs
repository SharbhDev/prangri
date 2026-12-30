//! Reusable Linux kiosk loop for `pn-ffi --features sbc-kms`.
//!
//! An application implements [`KioskScreen`] in safe Rust and calls
//! [`run_kiosk`]. The loop owns the VT, DRM master, evdev readers, and signals.
//! It blocks in `poll` with no timeout and repaints only on input or
//! flip-complete events.

use core::fmt;
use std::path::PathBuf;

use pn_sbc::{C8Palette, KeyEvent, PlaneCaps, SbcFormat, SbcFormatPreference};

use crate::sbc_kms::KmsError;

/// Maximum count of evdev devices for one kiosk.
pub const MAX_KIOSK_INPUTS: usize = 8;

/// DRM operations that a switch from `C8` to `RGB565` can avoid.
const FORMAT_DEPENDENT_OPS: [&str; 7] = [
    "create_dumb",
    "map_dumb",
    "mmap",
    "addfb2",
    "create_blob",
    "set_gamma_lut",
    "setcrtc",
];

/// Scanout geometry and format that the application must render.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KioskSurface {
    pub width: u32,
    pub height: u32,
    pub format: SbcFormat,
    pub has_gamma_lut: bool,
}

impl KioskSurface {
    /// Returns the plane caps that make `pn-sbc` render in [`Self::format`].
    #[must_use]
    pub fn plane_caps(&self) -> PlaneCaps {
        PlaneCaps::new(self.format == SbcFormat::C8, self.has_gamma_lut)
    }
}

/// One complete frame that the loop copies to the display.
#[derive(Clone, Copy, Debug)]
pub struct KioskFrame<'a> {
    pub bytes: &'a [u8],
    pub stride_bytes: u32,
    pub palette: &'a C8Palette,
}

/// Application logic that the kiosk loop drives.
pub trait KioskScreen {
    /// Applies decoded keys and returns the count of changes to repaint.
    fn on_keys(&mut self, keys: &[KeyEvent]) -> Result<usize, String>;

    /// Renders pending changes and returns the complete frame.
    fn frame(&mut self) -> Result<KioskFrame<'_>, String>;
}

/// Device selection for one kiosk run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KioskOptions {
    /// Program name for warnings.
    pub name: &'static str,
    /// DRM primary node, for example `/dev/dri/card0`.
    pub drm_device: PathBuf,
    /// Requested mode width. `0` takes the first connector mode.
    pub width: u32,
    /// Requested mode height. `0` takes the first connector mode.
    pub height: u32,
    pub format: SbcFormatPreference,
    /// Evdev keyboard nodes, at most [`MAX_KIOSK_INPUTS`].
    pub inputs: Vec<PathBuf>,
    /// Stop when VT switch setup fails. Without it, console keys reach the VT.
    pub require_vt: bool,
}

/// Counters that the loop reports on exit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KioskStats {
    pub wakeups: u64,
    pub repaints: u64,
    pub modesets: u64,
    pub flips: u64,
    pub keys: u64,
}

/// Errors that stop the kiosk loop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KioskError {
    /// DRM, VT, signal, or input failure.
    Kms(KmsError),
    /// The application cannot build or render its screen.
    Screen(String),
    /// More than [`MAX_KIOSK_INPUTS`] input devices.
    TooManyInputs,
}

impl fmt::Display for KioskError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Kms(err) => fmt::Display::fmt(err, f),
            Self::Screen(detail) => write!(f, "screen failed: {detail}"),
            Self::TooManyInputs => {
                write!(f, "at most {MAX_KIOSK_INPUTS} input devices are allowed")
            }
        }
    }
}

impl core::error::Error for KioskError {}

impl From<KmsError> for KioskError {
    fn from(err: KmsError) -> Self {
        Self::Kms(err)
    }
}

/// Runs `attempt` with the format that `preference` forces.
///
/// [`SbcFormatPreference::Auto`] gets one more attempt in `RGB565` when a
/// format-dependent DRM operation fails.
pub fn open_with_fallback<T>(
    preference: SbcFormatPreference,
    mut attempt: impl FnMut(Option<SbcFormat>) -> Result<T, KioskError>,
) -> Result<T, KioskError> {
    match attempt(preference.forced()) {
        Err(KioskError::Kms(KmsError::Drm { op, detail }))
            if preference == SbcFormatPreference::Auto && FORMAT_DEPENDENT_OPS.contains(&op) =>
        {
            eprintln!("sbc-kiosk warning: {op} failed ({detail}); retrying in RGB565");
            attempt(Some(SbcFormat::Rgb565))
        }
        other => other,
    }
}

/// Runs the kiosk until `SIGTERM` or `SIGINT`, then restores the console.
///
/// `build` makes the screen for the opened surface. It runs a second time when
/// the `C8` to `RGB565` fallback reopens the display.
pub fn run_kiosk<S: KioskScreen>(
    options: &KioskOptions,
    build: impl FnMut(KioskSurface) -> Result<S, String>,
) -> Result<KioskStats, KioskError> {
    if options.inputs.len() > MAX_KIOSK_INPUTS {
        return Err(KioskError::TooManyInputs);
    }
    #[cfg(target_os = "linux")]
    {
        linux::run(options, build)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = build;
        Err(KioskError::Kms(KmsError::UnsupportedHost))
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use super::{
        KioskError, KioskFrame, KioskOptions, KioskScreen, KioskStats, KioskSurface,
        open_with_fallback,
    };
    use crate::sbc_input::EvdevReader;
    use crate::sbc_kms::{KmsDisplay, PresentKind};
    use crate::sbc_runtime::{SignalFd, VtGuard, poll_readable, vt_device_path};
    use crate::sbc_session::{KioskSession, SessionAction, classify_signal};

    /// Live kiosk state. Fields drop in order: the CRTC restore in `kms` runs
    /// before `vt` puts the console back in text mode.
    struct Kiosk<S> {
        kms: KmsDisplay,
        vt: Option<VtGuard>,
        screen: S,
        stats: KioskStats,
    }

    fn present<S: KioskScreen>(
        kms: &mut KmsDisplay,
        screen: &mut S,
    ) -> Result<PresentKind, KioskError> {
        let KioskFrame {
            bytes,
            stride_bytes,
            palette,
        } = screen.frame().map_err(KioskError::Screen)?;
        Ok(kms.present_async(bytes, stride_bytes, Some(palette))?)
    }

    impl<S: KioskScreen> Kiosk<S> {
        /// Executes `actions` in order. Returns `true` on `Exit`.
        fn execute(&mut self, actions: &[SessionAction]) -> Result<bool, KioskError> {
            for action in actions {
                match action {
                    SessionAction::SetMaster => self.kms.set_master()?,
                    SessionAction::DropMaster => self.kms.drop_master()?,
                    SessionAction::AckVtRelease => {
                        if let Some(vt) = &self.vt {
                            vt.ack_release()?;
                        }
                    }
                    SessionAction::AckVtAcquire => {
                        if let Some(vt) = &self.vt {
                            vt.ack_acquire()?;
                        }
                    }
                    SessionAction::Modeset => {
                        self.kms.force_modeset();
                        let _ = present(&mut self.kms, &mut self.screen)?;
                        self.stats.modesets += 1;
                    }
                    SessionAction::Repaint => {
                        if present(&mut self.kms, &mut self.screen)? == PresentKind::FlipQueued {
                            self.stats.repaints += 1;
                        }
                    }
                    SessionAction::RestoreCrtc => self.kms.restore_crtc()?,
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

    pub(super) fn run<S: KioskScreen>(
        options: &KioskOptions,
        mut build: impl FnMut(KioskSurface) -> Result<S, String>,
    ) -> Result<KioskStats, KioskError> {
        // Block the session signals before the VT layer can send SIGUSR1.
        let mut signals = SignalFd::block_session_signals()?;
        let (vt_path, explicit) = vt_device_path();
        let vt = match VtGuard::open(&vt_path) {
            Ok(guard) => Some(guard),
            Err(err) if !explicit && !options.require_vt => {
                eprintln!(
                    "{} warning: VT switch handling disabled: {err}",
                    options.name
                );
                None
            }
            Err(err) => return Err(err.into()),
        };
        let mut readers = Vec::with_capacity(options.inputs.len());
        for path in &options.inputs {
            readers.push(EvdevReader::open(path)?);
        }
        let (kms, screen) = open_with_fallback(options.format, |forced| {
            let mut kms = KmsDisplay::open_with_format(
                options.width,
                options.height,
                Some(options.drm_device.as_path()),
                forced,
            )?;
            let mut screen = build(KioskSurface {
                width: kms.width(),
                height: kms.height(),
                format: kms.format(),
                has_gamma_lut: kms.caps().has_gamma_lut != 0,
            })
            .map_err(KioskError::Screen)?;
            // The first present proves that this format can scan out.
            let _ = present(&mut kms, &mut screen)?;
            Ok((kms, screen))
        })?;
        let requested = (options.width, options.height);
        if requested != (0, 0) && requested != (kms.width(), kms.height()) {
            eprintln!(
                "{} warning: mode {}x{} is not available; using {}x{}",
                options.name,
                options.width,
                options.height,
                kms.width(),
                kms.height()
            );
        }
        let mut kiosk = Kiosk {
            kms,
            vt,
            screen,
            stats: KioskStats::default(),
        };
        let mut session = KioskSession::new();
        let result = event_loop(&mut kiosk, &mut session, &mut signals, &mut readers);
        if result.is_err() {
            // Best effort: Drop of `kiosk` repeats the restore if this fails.
            let _ = kiosk.execute(&session.shutdown());
        }
        result.map(|()| kiosk.stats)
    }

    fn event_loop<S: KioskScreen>(
        kiosk: &mut Kiosk<S>,
        session: &mut KioskSession,
        signals: &mut SignalFd,
        readers: &mut Vec<EvdevReader>,
    ) -> Result<(), KioskError> {
        if kiosk.execute(&session.start())? {
            return Ok(());
        }
        loop {
            let mut fds = vec![kiosk.kms.raw_fd(), signals.raw_fd()];
            fds.extend(readers.iter().map(EvdevReader::raw_fd));
            let ready = poll_readable(&fds)?;
            kiosk.stats.wakeups += 1;
            let mut actions = Vec::new();
            if ready.get(1).copied().unwrap_or(false) {
                for signo in signals.read_signals()? {
                    if let Some(signal) = classify_signal(signo) {
                        actions.extend(session.on_signal(signal));
                    }
                }
            }
            if ready.first().copied().unwrap_or(false) {
                let flips = kiosk.kms.handle_drm_events()?;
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
                            let changed =
                                kiosk.screen.on_keys(&keys).map_err(KioskError::Screen)?;
                            actions.extend(session.on_input(changed));
                        }
                    }
                    Err(err) => {
                        eprintln!("sbc-kiosk warning: input device removed: {err}");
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
