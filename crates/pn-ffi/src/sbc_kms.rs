//! Opt-in Linux KMS/DRM scanout leaf for `pn-ffi --features sbc-kms`.
//!
//! The ten runtime crates stay `#![forbid(unsafe_code)]`. This module owns DRM
//! ioctls, dumb-buffer mapping, `C8` `GAMMA_LUT` programming, and tear-free
//! page flips for `G13-HW-KMS-SOAK`.

use core::fmt;
use std::path::{Path, PathBuf};

use pn_sbc::{C8Palette, PlaneCaps, SbcFormat};
#[cfg(target_os = "linux")]
use pn_sbc::{argb_to_rgb, sbc_select_format};

/// Default DRM device node used when `SRX_DRM_DEVICE` is unset.
pub const DEFAULT_DRM_DEVICE: &str = "/dev/dri/card0";
/// Maximum accepted raw UTF-8 byte length for a DRM device path.
pub const MAX_DRM_DEVICE_PATH_BYTES: usize = 4_096;
const MAX_ERROR_DRM_PATH_BYTES: usize = 256;

/// `DRM_FORMAT_C8` fourcc (`C8  `).
pub const DRM_FORMAT_C8: u32 = 0x2020_3843;
/// `DRM_FORMAT_RGB565` fourcc (`RG16`).
pub const DRM_FORMAT_RGB565: u32 = 0x3631_4752;

#[cfg(target_os = "linux")]
const DRM_MODE_CONNECTED: u32 = 1;
#[cfg(target_os = "linux")]
const DRM_MODE_OBJECT_CRTC: u32 = 0xcccc_cccc;
#[cfg(target_os = "linux")]
const DRM_CLIENT_CAP_UNIVERSAL_PLANES: u64 = 2;
#[cfg(target_os = "linux")]
const DRM_MODE_PAGE_FLIP_EVENT: u32 = 0x01;
/// `DRM_EVENT_VBLANK` event type.
pub const DRM_EVENT_VBLANK: u32 = 0x01;
/// `DRM_EVENT_FLIP_COMPLETE` event type.
pub const DRM_EVENT_FLIP_COMPLETE: u32 = 0x02;
/// Maximum byte count read from the DRM descriptor in one event read.
pub const MAX_DRM_EVENT_READ_BYTES: usize = 4_096;
const DRM_EVENT_HEADER_BYTES: usize = 8;

/// Counts `DRM_EVENT_FLIP_COMPLETE` records in one DRM event read.
///
/// Other event types are skipped. Truncated records, lengths below the 8-byte
/// header, and reads above [`MAX_DRM_EVENT_READ_BYTES`] fail closed.
pub fn parse_drm_events(bytes: &[u8]) -> Result<u32, KmsError> {
    if bytes.len() > MAX_DRM_EVENT_READ_BYTES {
        return Err(KmsError::Drm {
            op: "read_event",
            detail: format!(
                "DRM event read of {} bytes exceeds cap {MAX_DRM_EVENT_READ_BYTES}",
                bytes.len()
            ),
        });
    }
    let mut flips = 0u32;
    let mut rest = bytes;
    while !rest.is_empty() {
        if rest.len() < DRM_EVENT_HEADER_BYTES {
            return Err(KmsError::Drm {
                op: "read_event",
                detail: format!("short DRM event header ({} bytes)", rest.len()),
            });
        }
        let kind = u32::from_ne_bytes([rest[0], rest[1], rest[2], rest[3]]);
        let len = u32::from_ne_bytes([rest[4], rest[5], rest[6], rest[7]]) as usize;
        if len < DRM_EVENT_HEADER_BYTES || len > rest.len() {
            return Err(KmsError::Drm {
                op: "read_event",
                detail: format!("invalid DRM event length {len} ({} bytes left)", rest.len()),
            });
        }
        if kind == DRM_EVENT_FLIP_COMPLETE {
            flips = flips.saturating_add(1);
        }
        rest = &rest[len..];
    }
    Ok(flips)
}

/// Byte size of `struct drm_event_vblank`.
const DRM_EVENT_VBLANK_BYTES: usize = 32;
/// Offset of `sequence` in `struct drm_event_vblank`.
const DRM_EVENT_SEQUENCE_OFFSET: usize = 24;

/// Returns the vblank `sequence` of each `DRM_EVENT_FLIP_COMPLETE` record in one read.
///
/// [`parse_drm_events`] checks the record framing first. A flip-complete record
/// shorter than `struct drm_event_vblank` fails closed.
pub fn parse_drm_flip_sequences(bytes: &[u8]) -> Result<Vec<u32>, KmsError> {
    let _ = parse_drm_events(bytes)?;
    let mut out = Vec::new();
    let mut rest = bytes;
    while !rest.is_empty() {
        let kind = u32::from_ne_bytes([rest[0], rest[1], rest[2], rest[3]]);
        let len = u32::from_ne_bytes([rest[4], rest[5], rest[6], rest[7]]) as usize;
        if kind == DRM_EVENT_FLIP_COMPLETE {
            if len < DRM_EVENT_VBLANK_BYTES {
                return Err(KmsError::Drm {
                    op: "read_event",
                    detail: format!("flip-complete event of {len} bytes is too short"),
                });
            }
            let at = DRM_EVENT_SEQUENCE_OFFSET;
            out.push(u32::from_ne_bytes([
                rest[at],
                rest[at + 1],
                rest[at + 2],
                rest[at + 3],
            ]));
        }
        rest = &rest[len..];
    }
    Ok(out)
}

/// Counts vblanks that passed between a flip submit and its completion.
///
/// `submit_seq` is the vblank counter read just before `PAGE_FLIP`. A flip that
/// completes on the next vblank misses `0`. The 32-bit counter can wrap. A flip
/// counter behind the submit counter is a driver fault and counts as `1` miss.
#[must_use]
pub const fn missed_vblanks(submit_seq: u32, flip_seq: u32) -> u64 {
    let delta = flip_seq.wrapping_sub(submit_seq);
    if delta > u32::MAX / 2 {
        1
    } else {
        delta.saturating_sub(1) as u64
    }
}

/// Flip accounting for the `G13-HW-KMS-SOAK` record.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlipStats {
    /// Count of `DRM_EVENT_FLIP_COMPLETE` events.
    pub flip_complete_events: u64,
    /// Sum of [`missed_vblanks`] over the flips with a known submit counter.
    pub missed_vblanks: u64,
}

impl FlipStats {
    /// Records the flip sequences of one event read. `submit` pairs with the first flip.
    pub fn record(&mut self, mut submit: Option<u32>, flip_seqs: &[u32]) {
        for &seq in flip_seqs {
            self.flip_complete_events = self.flip_complete_events.saturating_add(1);
            if let Some(sub) = submit.take() {
                self.missed_vblanks = self.missed_vblanks.saturating_add(missed_vblanks(sub, seq));
            }
        }
    }
}

/// Returns the `DRM_VBLANK_HIGH_CRTC` bits of `drm_wait_vblank.type` for CRTC `index`.
#[must_use]
pub const fn vblank_crtc_bits(index: u32) -> Option<u32> {
    if index > 31 {
        None
    } else {
        Some((index << 1) & 0x3e)
    }
}

/// Parses a `GAMMA_LUT` blob of `struct drm_color_lut` entries into 8-bit RGB.
///
/// Each channel keeps its high byte, as an 8-bit scanout path does.
pub fn parse_gamma_lut_blob(bytes: &[u8]) -> Result<Vec<[u8; 3]>, KmsError> {
    const ENTRY_BYTES: usize = 8;
    if bytes.is_empty() || !bytes.len().is_multiple_of(ENTRY_BYTES) || bytes.len() > 4_096 * 8 {
        return Err(KmsError::Drm {
            op: "get_blob",
            detail: format!("GAMMA_LUT blob of {} bytes is not a LUT", bytes.len()),
        });
    }
    Ok(bytes
        .as_chunks::<ENTRY_BYTES>()
        .0
        .iter()
        .map(|e| {
            let ch = |i: usize| (u16::from_ne_bytes([e[i], e[i + 1]]) >> 8) as u8;
            [ch(0), ch(2), ch(4)]
        })
        .collect())
}
#[cfg(target_os = "linux")]
const DRM_PROP_NAME_LEN: usize = 32;
#[cfg(target_os = "linux")]
const DRM_DISPLAY_MODE_LEN: usize = 32;
#[cfg(target_os = "linux")]
const GAMMA_LUT_ENTRIES: usize = 256;

/// Errors returned by the SBC KMS/DRM leaf.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KmsError {
    /// Host is not Linux, so KMS/DRM is unavailable.
    UnsupportedHost,
    /// DRM device node is missing or cannot open.
    DeviceUnavailable { path: String, detail: String },
    /// DRM ioctl or mapping failed.
    Drm { op: &'static str, detail: String },
    /// No connected connector with a usable mode exists.
    NoConnectedOutput,
    /// Framebuffer bytes do not match the active swapchain.
    BufferSize { expected: usize, got: usize },
    /// Palette is required for `C8` scanout and was omitted.
    MissingPalette,
    /// Evdev input device path, open, or record stream is not valid.
    InputDevice { path: String, detail: String },
    /// Virtual terminal path, open, or mode change failed.
    Vt { path: String, detail: String },
    /// Signal mask or `signalfd` setup failed.
    Signal { detail: String },
}

impl fmt::Display for KmsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedHost => f.write_str("KMS/DRM scanout requires Linux"),
            Self::DeviceUnavailable { path, detail } => {
                write!(f, "DRM device '{path}' is unavailable: {detail}")
            }
            Self::Drm { op, detail } => write!(f, "DRM {op} failed: {detail}"),
            Self::NoConnectedOutput => f.write_str("no connected DRM connector with a usable mode"),
            Self::BufferSize { expected, got } => {
                write!(f, "scanout buffer size {got} does not match {expected}")
            }
            Self::MissingPalette => f.write_str("C8 scanout requires a 256-entry palette"),
            Self::InputDevice { path, detail } => {
                write!(f, "evdev input device '{path}' is unavailable: {detail}")
            }
            Self::Vt { path, detail } => write!(f, "VT '{path}' is unavailable: {detail}"),
            Self::Signal { detail } => write!(f, "signal setup failed: {detail}"),
        }
    }
}

impl core::error::Error for KmsError {}

/// Result of a DRM plane and CRTC capability probe.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrmProbe {
    pub device: String,
    pub caps: PlaneCaps,
    pub selected_format: SbcFormat,
    pub connector_width: u32,
    pub connector_height: u32,
}

/// Returns `true` when this host can attempt Linux KMS/DRM.
#[must_use]
pub const fn kms_host_supported() -> bool {
    cfg!(target_os = "linux")
}

fn truncate_utf8(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

fn is_unsafe_drm_path_char(ch: char) -> bool {
    if ch.is_control() || ch.is_whitespace() {
        return true;
    }
    matches!(
        ch as u32,
        0x00AD
            | 0x034F
            | 0x0600..=0x0605
            | 0x061C
            | 0x06DD
            | 0x070F
            | 0x0890..=0x0891
            | 0x08E2
            | 0x115F..=0x1160
            | 0x17B4..=0x17B5
            | 0x180B..=0x180E
            | 0x200B..=0x200F
            | 0x2028..=0x202E
            | 0x2060..=0x206F
            | 0x3164
            | 0xFE00..=0xFE0F
            | 0xFEFF
            | 0xFFA0
            | 0xFFF9..=0xFFFB
            | 0x1BCA0..=0x1BCA3
            | 0x1D173..=0x1D17A
            | 0xE0000..=0xE007F
            | 0xE0100..=0xE01EF
    )
}

pub(crate) fn sanitize_drm_path_for_error(path: &Path) -> String {
    let raw = path.to_string_lossy();
    let bounded_raw = truncate_utf8(raw.as_ref(), MAX_DRM_DEVICE_PATH_BYTES);
    let cleaned: String = bounded_raw
        .chars()
        .filter(|&ch| !is_unsafe_drm_path_char(ch))
        .collect();
    truncate_utf8(&cleaned, MAX_ERROR_DRM_PATH_BYTES).to_owned()
}

/// Validates that a DRM device path is non-empty, bounded, absolute, traversal-free,
/// and free of control, whitespace, and invisible/BiDi characters.
pub fn validate_drm_device_path(path: &Path) -> Result<(), KmsError> {
    if path.as_os_str().is_empty() {
        return Err(KmsError::DeviceUnavailable {
            path: String::new(),
            detail: "DRM device path must not be empty".to_owned(),
        });
    }
    let raw = path.to_string_lossy();
    if raw.len() > MAX_DRM_DEVICE_PATH_BYTES {
        return Err(KmsError::DeviceUnavailable {
            path: sanitize_drm_path_for_error(path),
            detail: format!("DRM device path exceeds {MAX_DRM_DEVICE_PATH_BYTES} bytes"),
        });
    }
    if !path.is_absolute() {
        return Err(KmsError::DeviceUnavailable {
            path: sanitize_drm_path_for_error(path),
            detail: "DRM device path must be absolute".to_owned(),
        });
    }
    if path
        .components()
        .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err(KmsError::DeviceUnavailable {
            path: sanitize_drm_path_for_error(path),
            detail: "DRM device path must not contain '..' traversal".to_owned(),
        });
    }
    if raw.chars().any(is_unsafe_drm_path_char) {
        return Err(KmsError::DeviceUnavailable {
            path: sanitize_drm_path_for_error(path),
            detail:
                "DRM device path must not contain control, whitespace, or invisible/BiDi characters"
                    .to_owned(),
        });
    }
    Ok(())
}

/// Resolves the DRM device path from `SRX_DRM_DEVICE` or [`DEFAULT_DRM_DEVICE`].
#[must_use]
pub fn drm_device_path() -> PathBuf {
    std::env::var_os("SRX_DRM_DEVICE")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(DEFAULT_DRM_DEVICE))
}

/// Probes `DRM_FORMAT_C8` and CRTC `GAMMA_LUT` on `device`.
pub fn probe_drm(device: Option<&Path>) -> Result<DrmProbe, KmsError> {
    #[cfg(target_os = "linux")]
    {
        linux::probe_drm(device.unwrap_or_else(|| Path::new(DEFAULT_DRM_DEVICE)))
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = device;
        Err(KmsError::UnsupportedHost)
    }
}

/// How [`KmsDisplay::present_async`] put the frame on screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresentKind {
    /// Synchronous `SETCRTC`. No flip event follows.
    Modeset,
    /// Asynchronous page flip. One `DRM_EVENT_FLIP_COMPLETE` follows.
    FlipQueued,
}

/// Double-buffered KMS/DRM scanout surface.
pub struct KmsDisplay {
    #[cfg(target_os = "linux")]
    inner: linux::LinuxKmsDisplay,
    #[cfg(not(target_os = "linux"))]
    _unsupported: (),
}

impl KmsDisplay {
    /// Opens `device`, probes plane caps, and modesets a connected output.
    pub fn open(width: u32, height: u32, device: Option<&Path>) -> Result<Self, KmsError> {
        Self::open_with_format(width, height, device, None)
    }

    /// Opens `device` and forces `format` when the hardware path must fall back to `RGB565`.
    pub fn open_with_format(
        width: u32,
        height: u32,
        device: Option<&Path>,
        format: Option<SbcFormat>,
    ) -> Result<Self, KmsError> {
        #[cfg(target_os = "linux")]
        {
            Ok(Self {
                inner: linux::LinuxKmsDisplay::open(
                    width,
                    height,
                    device.unwrap_or_else(|| Path::new(DEFAULT_DRM_DEVICE)),
                    format,
                )?,
            })
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = (width, height, device, format);
            Err(KmsError::UnsupportedHost)
        }
    }

    /// Returns probed plane capabilities.
    #[must_use]
    pub fn caps(&self) -> PlaneCaps {
        #[cfg(target_os = "linux")]
        {
            self.inner.caps
        }
        #[cfg(not(target_os = "linux"))]
        {
            PlaneCaps::new(false, false)
        }
    }

    /// Returns the active scanout format.
    #[must_use]
    pub fn format(&self) -> SbcFormat {
        #[cfg(target_os = "linux")]
        {
            self.inner.format
        }
        #[cfg(not(target_os = "linux"))]
        {
            SbcFormat::Unknown
        }
    }

    /// Returns scanout width in pixels.
    #[must_use]
    pub fn width(&self) -> u32 {
        #[cfg(target_os = "linux")]
        {
            self.inner.width
        }
        #[cfg(not(target_os = "linux"))]
        {
            0
        }
    }

    /// Returns scanout height in pixels.
    #[must_use]
    pub fn height(&self) -> u32 {
        #[cfg(target_os = "linux")]
        {
            self.inner.height
        }
        #[cfg(not(target_os = "linux"))]
        {
            0
        }
    }

    /// Copies `src` into the back buffer and presents it without waiting.
    ///
    /// The first call after open or [`Self::force_modeset`] uses `SETCRTC`.
    /// Later calls queue a page flip; poll [`Self::raw_fd`] and call
    /// [`Self::handle_drm_events`] for the flip-complete event.
    pub fn present_async(
        &mut self,
        src: &[u8],
        src_stride: u32,
        palette: Option<&C8Palette>,
    ) -> Result<PresentKind, KmsError> {
        #[cfg(target_os = "linux")]
        {
            self.inner.present_async(src, src_stride, palette)
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = (src, src_stride, palette);
            Err(KmsError::UnsupportedHost)
        }
    }

    /// Returns the flip-complete and missed-vblank counts since open.
    #[must_use]
    pub fn flip_stats(&self) -> FlipStats {
        #[cfg(target_os = "linux")]
        {
            self.inner.flip_stats()
        }
        #[cfg(not(target_os = "linux"))]
        {
            FlipStats::default()
        }
    }

    /// Programs `palette` into the CRTC `GAMMA_LUT`. `C8` scanout only.
    pub fn program_palette(&mut self, palette: &C8Palette) -> Result<(), KmsError> {
        #[cfg(target_os = "linux")]
        {
            self.inner.program_palette(palette)
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = palette;
            Err(KmsError::UnsupportedHost)
        }
    }

    /// Reads the CRTC `GAMMA_LUT` blob back from the kernel as 8-bit colors.
    pub fn read_gamma_lut(&self) -> Result<Vec<[u8; 3]>, KmsError> {
        #[cfg(target_os = "linux")]
        {
            self.inner.read_gamma_lut()
        }
        #[cfg(not(target_os = "linux"))]
        {
            Err(KmsError::UnsupportedHost)
        }
    }

    /// Returns the DRM descriptor for `poll`.
    #[cfg(target_os = "linux")]
    #[must_use]
    pub fn raw_fd(&self) -> std::os::unix::io::RawFd {
        self.inner.raw_fd()
    }

    /// Reads one batch of DRM events and returns the flip-complete count.
    pub fn handle_drm_events(&mut self) -> Result<u32, KmsError> {
        #[cfg(target_os = "linux")]
        {
            self.inner.handle_drm_events()
        }
        #[cfg(not(target_os = "linux"))]
        {
            Err(KmsError::UnsupportedHost)
        }
    }

    /// Takes DRM master again (`DRM_IOCTL_SET_MASTER`) after a VT switch back.
    pub fn set_master(&mut self) -> Result<(), KmsError> {
        #[cfg(target_os = "linux")]
        {
            self.inner.set_master()
        }
        #[cfg(not(target_os = "linux"))]
        {
            Err(KmsError::UnsupportedHost)
        }
    }

    /// Releases DRM master (`DRM_IOCTL_DROP_MASTER`) before a VT switch away or exit.
    pub fn drop_master(&mut self) -> Result<(), KmsError> {
        #[cfg(target_os = "linux")]
        {
            self.inner.drop_master()
        }
        #[cfg(not(target_os = "linux"))]
        {
            Err(KmsError::UnsupportedHost)
        }
    }

    /// Makes the next [`Self::present`] reprogram the CRTC with `SETCRTC`.
    pub fn force_modeset(&mut self) {
        #[cfg(target_os = "linux")]
        self.inner.force_modeset();
    }

    /// Restores the CRTC state saved at open. Drop calls it too.
    pub fn restore_crtc(&mut self) -> Result<(), KmsError> {
        #[cfg(target_os = "linux")]
        {
            self.inner.restore_crtc()
        }
        #[cfg(not(target_os = "linux"))]
        {
            Err(KmsError::UnsupportedHost)
        }
    }

    /// Copies `src` into the back dumb buffer, programs `C8` gamma when needed, and page-flips.
    pub fn present(
        &mut self,
        src: &[u8],
        src_stride: u32,
        palette: Option<&C8Palette>,
    ) -> Result<(), KmsError> {
        #[cfg(target_os = "linux")]
        {
            self.inner.present(src, src_stride, palette)
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = (src, src_stride, palette);
            Err(KmsError::UnsupportedHost)
        }
    }
}

#[cfg(target_os = "linux")]
mod linux;
