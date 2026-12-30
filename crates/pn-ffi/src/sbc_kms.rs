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
mod linux {
    use super::*;
    use core::ffi::{c_int, c_long, c_ulong, c_void};
    use core::mem::{offset_of, size_of};
    use std::fs::OpenOptions;
    use std::io;
    use std::os::unix::fs::OpenOptionsExt;
    use std::os::unix::io::{AsRawFd, RawFd};
    use std::ptr;

    const O_CLOEXEC: i32 = 0o2000000;
    const PROT_READ: i32 = 1;
    const PROT_WRITE: i32 = 2;
    const MAP_SHARED: i32 = 1;
    const POLLIN: i16 = 0x0001;

    const fn iowr(nr: u8, size: usize) -> u64 {
        (3u64 << 30) | ((size as u64) << 16) | (0x64u64 << 8) | (nr as u64)
    }
    const fn io(nr: u8) -> u64 {
        (0x64u64 << 8) | (nr as u64)
    }

    const DRM_IOCTL_SET_CLIENT_CAP: u64 = iowr(0x0d, size_of::<DrmSetClientCap>());
    const DRM_IOCTL_SET_MASTER: u64 = io(0x1e);
    const DRM_IOCTL_DROP_MASTER: u64 = io(0x1f);
    const DRM_IOCTL_MODE_GETCRTC: u64 = iowr(0xa1, size_of::<DrmModeCrtc>());
    const DRM_IOCTL_MODE_GETRESOURCES: u64 = iowr(0xa0, size_of::<DrmModeCardRes>());
    const DRM_IOCTL_MODE_SETCRTC: u64 = iowr(0xa2, size_of::<DrmModeCrtc>());
    const DRM_IOCTL_MODE_GETENCODER: u64 = iowr(0xa6, size_of::<DrmModeGetEncoder>());
    const DRM_IOCTL_MODE_GETCONNECTOR: u64 = iowr(0xa7, size_of::<DrmModeGetConnector>());
    const DRM_IOCTL_MODE_GETPROPERTY: u64 = iowr(0xaa, size_of::<DrmModeGetProperty>());
    const DRM_IOCTL_MODE_RMFB: u64 = iowr(0xaf, size_of::<u32>());
    const DRM_IOCTL_MODE_PAGE_FLIP: u64 = iowr(0xb0, size_of::<DrmModeCrtcPageFlip>());
    const DRM_IOCTL_MODE_CREATE_DUMB: u64 = iowr(0xb2, size_of::<DrmModeCreateDumb>());
    const DRM_IOCTL_MODE_MAP_DUMB: u64 = iowr(0xb3, size_of::<DrmModeMapDumb>());
    const DRM_IOCTL_MODE_DESTROY_DUMB: u64 = iowr(0xb4, size_of::<DrmModeDestroyDumb>());
    const DRM_IOCTL_MODE_GETPLANERESOURCES: u64 = iowr(0xb5, size_of::<DrmModeGetPlaneRes>());
    const DRM_IOCTL_MODE_GETPLANE: u64 = iowr(0xb6, size_of::<DrmModeGetPlane>());
    const DRM_IOCTL_MODE_ADDFB2: u64 = iowr(0xb8, size_of::<DrmModeFbCmd2>());
    const DRM_IOCTL_MODE_OBJ_GETPROPERTIES: u64 = iowr(0xb9, size_of::<DrmModeObjGetProperties>());
    const DRM_IOCTL_MODE_OBJ_SETPROPERTY: u64 = iowr(0xba, size_of::<DrmModeObjSetProperty>());
    const DRM_IOCTL_MODE_CREATEPROPBLOB: u64 = iowr(0xbd, size_of::<DrmModeCreateBlob>());
    const DRM_IOCTL_MODE_DESTROYPROPBLOB: u64 = iowr(0xbe, size_of::<DrmModeDestroyBlob>());
    const _: () = {
        assert!(DRM_IOCTL_SET_MASTER == 0x641e);
        assert!(DRM_IOCTL_DROP_MASTER == 0x641f);
        assert!(DRM_IOCTL_MODE_GETCRTC == 0xc068_64a1);
    };

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct DrmSetClientCap {
        capability: u64,
        value: u64,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct DrmModeCardRes {
        fb_id_ptr: u64,
        crtc_id_ptr: u64,
        connector_id_ptr: u64,
        encoder_id_ptr: u64,
        count_fbs: u32,
        count_crtcs: u32,
        count_connectors: u32,
        count_encoders: u32,
        min_width: u32,
        max_width: u32,
        min_height: u32,
        max_height: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct DrmModeModeinfo {
        clock: u32,
        hdisplay: u16,
        hsync_start: u16,
        hsync_end: u16,
        htotal: u16,
        hskew: u16,
        vdisplay: u16,
        vsync_start: u16,
        vsync_end: u16,
        vtotal: u16,
        vscan: u16,
        vrefresh: u32,
        flags: u32,
        type_: u32,
        name: [u8; DRM_DISPLAY_MODE_LEN],
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct DrmModeCrtc {
        set_connectors_ptr: u64,
        count_connectors: u32,
        crtc_id: u32,
        fb_id: u32,
        x: u32,
        y: u32,
        gamma_size: u32,
        mode_valid: u32,
        mode: DrmModeModeinfo,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct DrmModeGetEncoder {
        encoder_id: u32,
        encoder_type: u32,
        crtc_id: u32,
        possible_crtcs: u32,
        possible_clones: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct DrmModeGetConnector {
        encoders_ptr: u64,
        modes_ptr: u64,
        props_ptr: u64,
        prop_values_ptr: u64,
        count_modes: u32,
        count_props: u32,
        count_encoders: u32,
        encoder_id: u32,
        connector_id: u32,
        connector_type: u32,
        connector_type_id: u32,
        connection: u32,
        mm_width: u32,
        mm_height: u32,
        subpixel: u32,
        pad: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct DrmModeGetPlaneRes {
        plane_id_ptr: u64,
        count_planes: u32,
        pad: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct DrmModeGetPlane {
        plane_id: u32,
        crtc_id: u32,
        fb_id: u32,
        possible_crtcs: u32,
        gamma_size: u32,
        count_format_types: u32,
        format_type_ptr: u64,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct DrmModeGetProperty {
        values_ptr: u64,
        enum_blob_ptr: u64,
        prop_id: u32,
        flags: u32,
        name: [u8; DRM_PROP_NAME_LEN],
        count_values: u32,
        count_enum_blobs: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct DrmModeObjGetProperties {
        props_ptr: u64,
        prop_values_ptr: u64,
        count_props: u32,
        obj_id: u32,
        obj_type: u32,
        pad: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct DrmModeObjSetProperty {
        value: u64,
        prop_id: u32,
        obj_id: u32,
        obj_type: u32,
        pad: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct DrmModeCreateDumb {
        height: u32,
        width: u32,
        bpp: u32,
        flags: u32,
        handle: u32,
        pitch: u32,
        size: u64,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct DrmModeMapDumb {
        handle: u32,
        pad: u32,
        offset: u64,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct DrmModeDestroyDumb {
        handle: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct DrmModeFbCmd2 {
        fb_id: u32,
        width: u32,
        height: u32,
        pixel_format: u32,
        flags: u32,
        handles: [u32; 4],
        pitches: [u32; 4],
        offsets: [u32; 4],
        modifier: [u64; 4],
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct DrmModeCrtcPageFlip {
        crtc_id: u32,
        fb_id: u32,
        flags: u32,
        reserved: u32,
        user_data: u64,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct DrmModeCreateBlob {
        data: u64,
        length: u32,
        blob_id: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct DrmModeDestroyBlob {
        blob_id: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct DrmColorLut {
        red: u16,
        green: u16,
        blue: u16,
        reserved: u16,
    }

    #[repr(C)]
    struct PollFd {
        fd: i32,
        events: i16,
        revents: i16,
    }

    const _: () = {
        assert!(size_of::<DrmWaitVblank>() == 8 + 2 * size_of::<c_long>());
        assert!(size_of::<DrmModeGetBlob>() == 16);
        assert!(size_of::<DrmSetClientCap>() == 16);
        assert!(size_of::<DrmModeCardRes>() == 64);
        assert!(size_of::<DrmModeModeinfo>() == 68);
        assert!(size_of::<DrmModeCrtc>() == 104);
        assert!(size_of::<DrmModeGetEncoder>() == 20);
        assert!(size_of::<DrmModeGetConnector>() == 80);
        assert!(size_of::<DrmModeGetPlaneRes>() == 16);
        assert!(size_of::<DrmModeGetPlane>() == 32);
        assert!(size_of::<DrmModeGetProperty>() == 64);
        assert!(size_of::<DrmModeObjGetProperties>() == 32);
        assert!(offset_of!(DrmModeObjGetProperties, obj_type) == 24);
        assert!(size_of::<DrmModeObjSetProperty>() == 24);
        assert!(size_of::<DrmModeCreateDumb>() == 32);
        assert!(size_of::<DrmModeMapDumb>() == 16);
        assert!(size_of::<DrmModeDestroyDumb>() == 4);
        assert!(size_of::<DrmModeFbCmd2>() == 104);
        assert!(offset_of!(DrmModeFbCmd2, modifier) == 72);
        assert!(size_of::<DrmModeCrtcPageFlip>() == 24);
        assert!(size_of::<DrmModeCreateBlob>() == 16);
        assert!(size_of::<DrmColorLut>() == 8);
    };

    unsafe extern "C" {
        fn ioctl(fd: c_int, request: c_ulong, arg: *mut c_void) -> c_int;
        fn mmap(
            addr: *mut c_void,
            len: usize,
            prot: i32,
            flags: i32,
            fd: i32,
            offset: i64,
        ) -> *mut c_void;
        fn munmap(addr: *mut c_void, len: usize) -> i32;
        fn poll(fds: *mut PollFd, nfds: c_ulong, timeout: i32) -> i32;
        fn read(fd: i32, buf: *mut c_void, count: usize) -> isize;
    }

    fn drm_err(op: &'static str) -> KmsError {
        KmsError::Drm {
            op,
            detail: io::Error::last_os_error().to_string(),
        }
    }

    fn ioctl_mut<T>(fd: RawFd, req: u64, arg: &mut T, op: &'static str) -> Result<(), KmsError> {
        // SAFETY: `fd` is an open DRM device. `arg` is a live `repr(C)` struct whose
        // layout matches the kernel ioctl identified by `req`.
        let rc = unsafe { ioctl(fd, req as c_ulong, (arg as *mut T).cast()) };
        if rc < 0 { Err(drm_err(op)) } else { Ok(()) }
    }

    fn ioctl_none(fd: RawFd, req: u64, op: &'static str) -> Result<(), KmsError> {
        // SAFETY: `fd` is an open DRM device and `req` is an argument-less `DRM_IO` ioctl.
        let rc = unsafe { ioctl(fd, req as c_ulong, ptr::null_mut()) };
        if rc < 0 { Err(drm_err(op)) } else { Ok(()) }
    }

    fn empty_crtc(crtc_id: u32) -> DrmModeCrtc {
        DrmModeCrtc {
            set_connectors_ptr: 0,
            count_connectors: 0,
            crtc_id,
            fb_id: 0,
            x: 0,
            y: 0,
            gamma_size: 0,
            mode_valid: 0,
            mode: DrmModeModeinfo {
                clock: 0,
                hdisplay: 0,
                hsync_start: 0,
                hsync_end: 0,
                htotal: 0,
                hskew: 0,
                vdisplay: 0,
                vsync_start: 0,
                vsync_end: 0,
                vtotal: 0,
                vscan: 0,
                vrefresh: 0,
                flags: 0,
                type_: 0,
                name: [0; DRM_DISPLAY_MODE_LEN],
            },
        }
    }

    const MAX_DRM_OBJECTS: usize = 1_024;
    const MAX_DRM_FORMATS: usize = 256;
    const MAX_DRM_PROPS: usize = 256;
    const MAX_DRM_MODES: usize = 512;

    fn bounded_drm_count(count: u32, max: usize, op: &'static str) -> Result<usize, KmsError> {
        let n = count as usize;
        if n > max {
            return Err(KmsError::Drm {
                op,
                detail: format!("DRM object count {n} exceeds cap {max}"),
            });
        }
        Ok(n)
    }

    fn open_drm(path: &Path) -> Result<std::fs::File, KmsError> {
        validate_drm_device_path(path)?;
        let meta = std::fs::symlink_metadata(path).map_err(|e| KmsError::DeviceUnavailable {
            path: super::sanitize_drm_path_for_error(path),
            detail: e.to_string(),
        })?;
        if meta.file_type().is_symlink() {
            return Err(KmsError::DeviceUnavailable {
                path: super::sanitize_drm_path_for_error(path),
                detail: "DRM device path must not be a symlink".to_owned(),
            });
        }
        OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(O_CLOEXEC)
            .open(path)
            .map_err(|e| KmsError::DeviceUnavailable {
                path: super::sanitize_drm_path_for_error(path),
                detail: e.to_string(),
            })
    }

    fn cstr_name(bytes: &[u8]) -> &str {
        let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
        core::str::from_utf8(&bytes[..end]).unwrap_or("")
    }

    fn scale_u16(channel: u8) -> u16 {
        (u16::from(channel) << 8) | u16::from(channel)
    }

    struct DumbBuf {
        handle: u32,
        fb_id: u32,
        pitch: u32,
        size: usize,
        map: *mut u8,
    }

    impl DumbBuf {
        fn destroy(&mut self, fd: RawFd) {
            if !self.map.is_null() {
                // SAFETY: `map` came from `mmap` of this dumb buffer and `size` is the mapped length.
                let _ = unsafe { munmap(self.map.cast(), self.size) };
                self.map = ptr::null_mut();
            }
            if self.fb_id != 0 {
                let mut fb = self.fb_id;
                let _ = ioctl_mut(fd, DRM_IOCTL_MODE_RMFB, &mut fb, "rmfb");
                self.fb_id = 0;
            }
            if self.handle != 0 {
                let mut destroy = DrmModeDestroyDumb {
                    handle: self.handle,
                };
                let _ = ioctl_mut(
                    fd,
                    DRM_IOCTL_MODE_DESTROY_DUMB,
                    &mut destroy,
                    "destroy_dumb",
                );
                self.handle = 0;
            }
        }
    }

    pub(super) struct LinuxKmsDisplay {
        file: std::fs::File,
        pub caps: PlaneCaps,
        pub format: SbcFormat,
        pub width: u32,
        pub height: u32,
        bpp: u32,
        crtc_id: u32,
        connector_id: u32,
        mode: DrmModeModeinfo,
        bufs: [DumbBuf; 2],
        front: usize,
        gamma_prop: Option<u32>,
        gamma_blob: u32,
        modeset_done: bool,
        saved_crtc: DrmModeCrtc,
        crtc_touched: bool,
        is_master: bool,
        crtc_index: u32,
        flip_stats: FlipStats,
        pending_submit: Option<u32>,
    }

    impl Drop for LinuxKmsDisplay {
        fn drop(&mut self) {
            // Restore first: it needs DRM master and the CRTC must not scan out a freed buffer.
            let _ = self.restore_crtc();
            let fd = self.file.as_raw_fd();
            if self.gamma_blob != 0 {
                let mut blob = DrmModeDestroyBlob {
                    blob_id: self.gamma_blob,
                };
                let _ = ioctl_mut(
                    fd,
                    DRM_IOCTL_MODE_DESTROYPROPBLOB,
                    &mut blob,
                    "destroy_blob",
                );
                self.gamma_blob = 0;
            }
            self.bufs[0].destroy(fd);
            self.bufs[1].destroy(fd);
            let _ = self.drop_master();
        }
    }

    fn probe_caps(fd: RawFd) -> Result<PlaneCaps, KmsError> {
        let mut cap = DrmSetClientCap {
            capability: DRM_CLIENT_CAP_UNIVERSAL_PLANES,
            value: 1,
        };
        let _ = ioctl_mut(fd, DRM_IOCTL_SET_CLIENT_CAP, &mut cap, "set_client_cap");

        let mut plane_res = DrmModeGetPlaneRes {
            plane_id_ptr: 0,
            count_planes: 0,
            pad: 0,
        };
        ioctl_mut(
            fd,
            DRM_IOCTL_MODE_GETPLANERESOURCES,
            &mut plane_res,
            "get_plane_resources",
        )?;
        let plane_count = bounded_drm_count(
            plane_res.count_planes,
            MAX_DRM_OBJECTS,
            "get_plane_resources",
        )?;
        let mut plane_ids = vec![0u32; plane_count];
        if !plane_ids.is_empty() {
            plane_res.plane_id_ptr = plane_ids.as_mut_ptr() as u64;
            ioctl_mut(
                fd,
                DRM_IOCTL_MODE_GETPLANERESOURCES,
                &mut plane_res,
                "get_plane_resources",
            )?;
            let got = (plane_res.count_planes as usize).min(plane_ids.len());
            plane_ids.truncate(got);
        }
        let mut has_c8 = false;
        for plane_id in plane_ids {
            let mut plane = DrmModeGetPlane {
                plane_id,
                crtc_id: 0,
                fb_id: 0,
                possible_crtcs: 0,
                gamma_size: 0,
                count_format_types: 0,
                format_type_ptr: 0,
            };
            ioctl_mut(fd, DRM_IOCTL_MODE_GETPLANE, &mut plane, "get_plane")?;
            let fmt_count =
                bounded_drm_count(plane.count_format_types, MAX_DRM_FORMATS, "get_plane")?;
            let mut formats = vec![0u32; fmt_count];
            if !formats.is_empty() {
                plane.format_type_ptr = formats.as_mut_ptr() as u64;
                ioctl_mut(fd, DRM_IOCTL_MODE_GETPLANE, &mut plane, "get_plane")?;
                let got = (plane.count_format_types as usize).min(formats.len());
                formats.truncate(got);
            }
            if formats.contains(&DRM_FORMAT_C8) {
                has_c8 = true;
            }
        }

        let mut res = DrmModeCardRes {
            fb_id_ptr: 0,
            crtc_id_ptr: 0,
            connector_id_ptr: 0,
            encoder_id_ptr: 0,
            count_fbs: 0,
            count_crtcs: 0,
            count_connectors: 0,
            count_encoders: 0,
            min_width: 0,
            max_width: 0,
            min_height: 0,
            max_height: 0,
        };
        ioctl_mut(fd, DRM_IOCTL_MODE_GETRESOURCES, &mut res, "get_resources")?;
        let crtc_count = bounded_drm_count(res.count_crtcs, MAX_DRM_OBJECTS, "get_resources")?;
        let conn_count = bounded_drm_count(res.count_connectors, MAX_DRM_OBJECTS, "get_resources")?;
        let enc_count = bounded_drm_count(res.count_encoders, MAX_DRM_OBJECTS, "get_resources")?;
        let fb_count = bounded_drm_count(res.count_fbs, MAX_DRM_OBJECTS, "get_resources")?;
        let mut crtcs = vec![0u32; crtc_count];
        res.crtc_id_ptr = if crtcs.is_empty() {
            0
        } else {
            crtcs.as_mut_ptr() as u64
        };
        let mut connectors = vec![0u32; conn_count];
        res.connector_id_ptr = if connectors.is_empty() {
            0
        } else {
            connectors.as_mut_ptr() as u64
        };
        let mut encoders = vec![0u32; enc_count];
        res.encoder_id_ptr = if encoders.is_empty() {
            0
        } else {
            encoders.as_mut_ptr() as u64
        };
        let mut fbs = vec![0u32; fb_count];
        res.fb_id_ptr = if fbs.is_empty() {
            0
        } else {
            fbs.as_mut_ptr() as u64
        };
        ioctl_mut(fd, DRM_IOCTL_MODE_GETRESOURCES, &mut res, "get_resources")?;
        let got_crtcs = (res.count_crtcs as usize).min(crtcs.len());
        crtcs.truncate(got_crtcs);

        let mut has_gamma = false;
        for crtc_id in crtcs {
            if crtc_gamma_lut_prop(fd, crtc_id)?.is_some() {
                has_gamma = true;
                break;
            }
        }
        Ok(PlaneCaps::new(has_c8, has_gamma))
    }

    /// Returns the current value of property `prop_id` on CRTC `crtc_id`.
    fn crtc_prop_value(fd: RawFd, crtc_id: u32, prop_id: u32) -> Result<u64, KmsError> {
        let mut props = DrmModeObjGetProperties {
            props_ptr: 0,
            prop_values_ptr: 0,
            count_props: 0,
            obj_id: crtc_id,
            obj_type: DRM_MODE_OBJECT_CRTC,
            pad: 0,
        };
        ioctl_mut(
            fd,
            DRM_IOCTL_MODE_OBJ_GETPROPERTIES,
            &mut props,
            "obj_get_properties",
        )?;
        let count = bounded_drm_count(props.count_props, MAX_DRM_PROPS, "obj_get_properties")?;
        let mut ids = vec![0u32; count];
        let mut values = vec![0u64; count];
        if !ids.is_empty() {
            props.props_ptr = ids.as_mut_ptr() as u64;
            props.prop_values_ptr = values.as_mut_ptr() as u64;
            ioctl_mut(
                fd,
                DRM_IOCTL_MODE_OBJ_GETPROPERTIES,
                &mut props,
                "obj_get_properties",
            )?;
        }
        let got = (props.count_props as usize).min(ids.len());
        ids.iter()
            .zip(values.iter())
            .take(got)
            .find(|(id, _)| **id == prop_id)
            .map(|(_, value)| *value)
            .ok_or_else(|| KmsError::Drm {
                op: "obj_get_properties",
                detail: format!("CRTC {crtc_id} has no property {prop_id}"),
            })
    }

    fn crtc_gamma_lut_prop(fd: RawFd, crtc_id: u32) -> Result<Option<u32>, KmsError> {
        let mut props = DrmModeObjGetProperties {
            props_ptr: 0,
            prop_values_ptr: 0,
            count_props: 0,
            obj_id: crtc_id,
            obj_type: DRM_MODE_OBJECT_CRTC,
            pad: 0,
        };
        ioctl_mut(
            fd,
            DRM_IOCTL_MODE_OBJ_GETPROPERTIES,
            &mut props,
            "obj_get_properties",
        )?;
        let prop_count = bounded_drm_count(props.count_props, MAX_DRM_PROPS, "obj_get_properties")?;
        let mut ids = vec![0u32; prop_count];
        let mut values = vec![0u64; prop_count];
        if !ids.is_empty() {
            props.props_ptr = ids.as_mut_ptr() as u64;
            props.prop_values_ptr = values.as_mut_ptr() as u64;
            ioctl_mut(
                fd,
                DRM_IOCTL_MODE_OBJ_GETPROPERTIES,
                &mut props,
                "obj_get_properties",
            )?;
            let got = (props.count_props as usize).min(ids.len());
            ids.truncate(got);
        }
        for prop_id in ids {
            let mut prop = DrmModeGetProperty {
                values_ptr: 0,
                enum_blob_ptr: 0,
                prop_id,
                flags: 0,
                name: [0; DRM_PROP_NAME_LEN],
                count_values: 0,
                count_enum_blobs: 0,
            };
            ioctl_mut(fd, DRM_IOCTL_MODE_GETPROPERTY, &mut prop, "get_property")?;
            if cstr_name(&prop.name) == "GAMMA_LUT" {
                return Ok(Some(prop_id));
            }
        }
        Ok(None)
    }

    fn pick_output(
        fd: RawFd,
        want_w: u32,
        want_h: u32,
    ) -> Result<(u32, u32, DrmModeModeinfo, u32), KmsError> {
        let mut res = DrmModeCardRes {
            fb_id_ptr: 0,
            crtc_id_ptr: 0,
            connector_id_ptr: 0,
            encoder_id_ptr: 0,
            count_fbs: 0,
            count_crtcs: 0,
            count_connectors: 0,
            count_encoders: 0,
            min_width: 0,
            max_width: 0,
            min_height: 0,
            max_height: 0,
        };
        ioctl_mut(fd, DRM_IOCTL_MODE_GETRESOURCES, &mut res, "get_resources")?;
        let conn_count = bounded_drm_count(res.count_connectors, MAX_DRM_OBJECTS, "get_resources")?;
        let crtc_count = bounded_drm_count(res.count_crtcs, MAX_DRM_OBJECTS, "get_resources")?;
        let mut connectors = vec![0u32; conn_count];
        let mut crtcs = vec![0u32; crtc_count];
        res.connector_id_ptr = if connectors.is_empty() {
            0
        } else {
            connectors.as_mut_ptr() as u64
        };
        res.crtc_id_ptr = if crtcs.is_empty() {
            0
        } else {
            crtcs.as_mut_ptr() as u64
        };
        res.encoder_id_ptr = 0;
        res.fb_id_ptr = 0;
        res.count_encoders = 0;
        res.count_fbs = 0;
        ioctl_mut(fd, DRM_IOCTL_MODE_GETRESOURCES, &mut res, "get_resources")?;
        let got_conns = (res.count_connectors as usize).min(connectors.len());
        let got_crtcs = (res.count_crtcs as usize).min(crtcs.len());
        connectors.truncate(got_conns);
        crtcs.truncate(got_crtcs);

        for connector_id in connectors {
            let mut conn = DrmModeGetConnector {
                encoders_ptr: 0,
                modes_ptr: 0,
                props_ptr: 0,
                prop_values_ptr: 0,
                count_modes: 0,
                count_props: 0,
                count_encoders: 0,
                encoder_id: 0,
                connector_id,
                connector_type: 0,
                connector_type_id: 0,
                connection: 0,
                mm_width: 0,
                mm_height: 0,
                subpixel: 0,
                pad: 0,
            };
            ioctl_mut(fd, DRM_IOCTL_MODE_GETCONNECTOR, &mut conn, "get_connector")?;
            if conn.connection != DRM_MODE_CONNECTED || conn.count_modes == 0 {
                continue;
            }
            let mode_count = bounded_drm_count(conn.count_modes, MAX_DRM_MODES, "get_connector")?;
            let enc_count =
                bounded_drm_count(conn.count_encoders, MAX_DRM_OBJECTS, "get_connector")?;
            let mut modes = vec![
                DrmModeModeinfo {
                    clock: 0,
                    hdisplay: 0,
                    hsync_start: 0,
                    hsync_end: 0,
                    htotal: 0,
                    hskew: 0,
                    vdisplay: 0,
                    vsync_start: 0,
                    vsync_end: 0,
                    vtotal: 0,
                    vscan: 0,
                    vrefresh: 0,
                    flags: 0,
                    type_: 0,
                    name: [0; DRM_DISPLAY_MODE_LEN],
                };
                mode_count
            ];
            let mut enc_ids = vec![0u32; enc_count];
            conn.modes_ptr = modes.as_mut_ptr() as u64;
            conn.encoders_ptr = if enc_ids.is_empty() {
                0
            } else {
                enc_ids.as_mut_ptr() as u64
            };
            conn.props_ptr = 0;
            conn.prop_values_ptr = 0;
            conn.count_props = 0;
            ioctl_mut(fd, DRM_IOCTL_MODE_GETCONNECTOR, &mut conn, "get_connector")?;
            let got_modes = (conn.count_modes as usize).min(modes.len());
            let got_encs = (conn.count_encoders as usize).min(enc_ids.len());
            modes.truncate(got_modes);
            enc_ids.truncate(got_encs);
            let mode = modes
                .iter()
                .copied()
                .find(|m| u32::from(m.hdisplay) == want_w && u32::from(m.vdisplay) == want_h)
                .or_else(|| modes.first().copied())
                .ok_or(KmsError::NoConnectedOutput)?;
            let encoder_id = if conn.encoder_id != 0 {
                conn.encoder_id
            } else {
                enc_ids.first().copied().unwrap_or(0)
            };
            if encoder_id == 0 {
                continue;
            }
            let mut encoder = DrmModeGetEncoder {
                encoder_id,
                encoder_type: 0,
                crtc_id: 0,
                possible_crtcs: 0,
                possible_clones: 0,
            };
            ioctl_mut(fd, DRM_IOCTL_MODE_GETENCODER, &mut encoder, "get_encoder")?;
            let crtc_id = if encoder.crtc_id != 0 {
                encoder.crtc_id
            } else {
                crtcs
                    .iter()
                    .enumerate()
                    .find(|(idx, _)| {
                        u32::try_from(*idx)
                            .ok()
                            .and_then(|shift| 1u32.checked_shl(shift))
                            .is_some_and(|bit| encoder.possible_crtcs & bit != 0)
                    })
                    .map(|(_, id)| *id)
                    .unwrap_or(0)
            };
            if crtc_id == 0 {
                continue;
            }
            let index = crtcs.iter().position(|&c| c == crtc_id).unwrap_or(0);
            return Ok((
                connector_id,
                crtc_id,
                mode,
                u32::try_from(index).unwrap_or(0),
            ));
        }
        Err(KmsError::NoConnectedOutput)
    }

    fn destroy_dumb_handle(fd: RawFd, handle: u32) {
        if handle != 0 {
            let mut destroy = DrmModeDestroyDumb { handle };
            let _ = ioctl_mut(
                fd,
                DRM_IOCTL_MODE_DESTROY_DUMB,
                &mut destroy,
                "destroy_dumb",
            );
        }
    }

    fn create_dumb(
        fd: RawFd,
        width: u32,
        height: u32,
        bpp: u32,
        fourcc: u32,
    ) -> Result<DumbBuf, KmsError> {
        let mut dumb = DrmModeCreateDumb {
            height,
            width,
            bpp,
            flags: 0,
            handle: 0,
            pitch: 0,
            size: 0,
        };
        ioctl_mut(fd, DRM_IOCTL_MODE_CREATE_DUMB, &mut dumb, "create_dumb")?;
        let size = match usize::try_from(dumb.size) {
            Ok(s) if s > 0 => s,
            _ => {
                destroy_dumb_handle(fd, dumb.handle);
                return Err(KmsError::Drm {
                    op: "create_dumb",
                    detail: "dumb buffer size is zero or exceeds usize".to_owned(),
                });
            }
        };
        let row_bytes = (width as usize).checked_mul((bpp / 8) as usize);
        let needed = (dumb.pitch as usize).checked_mul(height as usize);
        if row_bytes.is_none_or(|rb| (dumb.pitch as usize) < rb) || needed.is_none_or(|n| n > size)
        {
            destroy_dumb_handle(fd, dumb.handle);
            return Err(KmsError::Drm {
                op: "create_dumb",
                detail: "dumb buffer pitch or size is smaller than mode geometry".to_owned(),
            });
        }
        let mut map = DrmModeMapDumb {
            handle: dumb.handle,
            pad: 0,
            offset: 0,
        };
        if let Err(err) = ioctl_mut(fd, DRM_IOCTL_MODE_MAP_DUMB, &mut map, "map_dumb") {
            destroy_dumb_handle(fd, dumb.handle);
            return Err(err);
        }
        let map_offset = match i64::try_from(map.offset) {
            Ok(off) => off,
            Err(_) => {
                destroy_dumb_handle(fd, dumb.handle);
                return Err(KmsError::Drm {
                    op: "map_dumb",
                    detail: "dumb buffer map offset exceeds i64".to_owned(),
                });
            }
        };
        // SAFETY: DRM returned a valid map offset for this dumb handle on `fd`.
        let ptr = unsafe {
            mmap(
                ptr::null_mut(),
                size,
                PROT_READ | PROT_WRITE,
                MAP_SHARED,
                fd,
                map_offset,
            )
        };
        if ptr.is_null() || ptr as isize == -1 {
            let err = drm_err("mmap");
            destroy_dumb_handle(fd, dumb.handle);
            return Err(err);
        }
        let mut fb = DrmModeFbCmd2 {
            fb_id: 0,
            width,
            height,
            pixel_format: fourcc,
            flags: 0,
            handles: [dumb.handle, 0, 0, 0],
            pitches: [dumb.pitch, 0, 0, 0],
            offsets: [0; 4],
            modifier: [0; 4],
        };
        if let Err(err) = ioctl_mut(fd, DRM_IOCTL_MODE_ADDFB2, &mut fb, "addfb2") {
            // SAFETY: `ptr` is the mapping created above for `size` bytes.
            let _ = unsafe { munmap(ptr, size) };
            destroy_dumb_handle(fd, dumb.handle);
            return Err(err);
        }
        Ok(DumbBuf {
            handle: dumb.handle,
            fb_id: fb.fb_id,
            pitch: dumb.pitch,
            size,
            map: ptr.cast(),
        })
    }

    /// Reads one batch of DRM events and returns the sequence of each flip-complete event.
    fn read_drm_events(fd: RawFd) -> Result<Vec<u32>, KmsError> {
        let mut buf = [0u8; MAX_DRM_EVENT_READ_BYTES];
        // SAFETY: `buf` is a writable stack array of `buf.len()` bytes.
        let n = unsafe { read(fd, buf.as_mut_ptr().cast(), buf.len()) };
        if n < 0 {
            return Err(drm_err("read_event"));
        }
        parse_drm_flip_sequences(&buf[..n as usize])
    }

    #[repr(C)]
    struct DrmWaitVblank {
        kind: u32,
        sequence: u32,
        tval_sec: c_long,
        tval_usec: c_long,
    }

    const DRM_VBLANK_RELATIVE: u32 = 0x1;
    const DRM_IOCTL_WAIT_VBLANK: u64 = iowr(0x3a, size_of::<DrmWaitVblank>());

    /// Reads the current vblank counter of CRTC `index` without waiting.
    fn current_vblank(fd: RawFd, index: u32) -> Result<u32, KmsError> {
        let bits = vblank_crtc_bits(index).ok_or_else(|| KmsError::Drm {
            op: "wait_vblank",
            detail: format!("CRTC index {index} exceeds 31"),
        })?;
        let mut req = DrmWaitVblank {
            kind: DRM_VBLANK_RELATIVE | bits,
            sequence: 0,
            tval_sec: 0,
            tval_usec: 0,
        };
        ioctl_mut(fd, DRM_IOCTL_WAIT_VBLANK, &mut req, "wait_vblank")?;
        Ok(req.sequence)
    }

    #[repr(C)]
    struct DrmModeGetBlob {
        blob_id: u32,
        length: u32,
        data: u64,
    }

    const DRM_IOCTL_MODE_GETPROPBLOB: u64 = iowr(0xac, size_of::<DrmModeGetBlob>());

    /// Blocks for the flip of the bounded `--frames` mode. The run mode never calls it.
    fn wait_flip(fd: RawFd) -> Result<Vec<u32>, KmsError> {
        let mut pfd = PollFd {
            fd,
            events: POLLIN,
            revents: 0,
        };
        // SAFETY: `pfd` is a live poll descriptor for the DRM fd.
        let rc = unsafe { poll(&mut pfd, 1, 1_000) };
        if rc <= 0 || (pfd.revents & POLLIN) == 0 {
            return Err(KmsError::Drm {
                op: "page_flip_wait",
                detail: "timed out waiting for DRM flip event".to_owned(),
            });
        }
        let seqs = read_drm_events(fd)?;
        if seqs.is_empty() {
            return Err(KmsError::Drm {
                op: "read_event",
                detail: "DRM event read held no flip-complete event".to_owned(),
            });
        }
        Ok(seqs)
    }

    pub(super) fn probe_drm(path: &Path) -> Result<DrmProbe, KmsError> {
        let file = open_drm(path)?;
        let fd = file.as_raw_fd();
        let caps = probe_caps(fd)?;
        let selected = if sbc_select_format(caps) == SbcFormat::C8 as u32 {
            SbcFormat::C8
        } else {
            SbcFormat::Rgb565
        };
        let (_conn, _crtc, mode, _index) =
            pick_output(fd, 0, 0).or_else(|_| pick_output(fd, 1280, 720))?;
        Ok(DrmProbe {
            device: path.display().to_string(),
            caps,
            selected_format: selected,
            connector_width: u32::from(mode.hdisplay),
            connector_height: u32::from(mode.vdisplay),
        })
    }

    impl LinuxKmsDisplay {
        pub(super) fn open(
            width: u32,
            height: u32,
            path: &Path,
            forced: Option<SbcFormat>,
        ) -> Result<Self, KmsError> {
            let file = open_drm(path)?;
            let fd = file.as_raw_fd();
            // Take master explicitly. Closing `file` on any later error releases it.
            ioctl_none(fd, DRM_IOCTL_SET_MASTER, "set_master")?;
            let caps = probe_caps(fd)?;
            let probed = if sbc_select_format(caps) == SbcFormat::C8 as u32 {
                SbcFormat::C8
            } else {
                SbcFormat::Rgb565
            };
            let format = match forced {
                Some(SbcFormat::Rgb565) => SbcFormat::Rgb565,
                Some(SbcFormat::C8) if probed == SbcFormat::C8 => SbcFormat::C8,
                Some(SbcFormat::C8) => {
                    return Err(KmsError::Drm {
                        op: "select_format",
                        detail: "C8 scanout requires DRM_FORMAT_C8 and GAMMA_LUT".to_owned(),
                    });
                }
                Some(SbcFormat::Unknown) | None => probed,
            };
            let (connector_id, crtc_id, mode, crtc_index) = pick_output(fd, width, height)?;
            let mut saved_crtc = empty_crtc(crtc_id);
            ioctl_mut(fd, DRM_IOCTL_MODE_GETCRTC, &mut saved_crtc, "get_crtc")?;
            saved_crtc.set_connectors_ptr = 0;
            saved_crtc.count_connectors = 0;
            let scan_w = u32::from(mode.hdisplay);
            let scan_h = u32::from(mode.vdisplay);
            if scan_w == 0 || scan_h == 0 || scan_w > 1920 || scan_h > 1080 {
                return Err(KmsError::Drm {
                    op: "pick_output",
                    detail: format!("connector mode {scan_w}x{scan_h} exceeds the 1080p cap"),
                });
            }
            let (bpp, fourcc) = match format {
                SbcFormat::C8 => (8, DRM_FORMAT_C8),
                SbcFormat::Rgb565 | SbcFormat::Unknown => (16, DRM_FORMAT_RGB565),
            };
            let buf0 = create_dumb(fd, scan_w, scan_h, bpp, fourcc)?;
            let buf1 = match create_dumb(fd, scan_w, scan_h, bpp, fourcc) {
                Ok(buf) => buf,
                Err(err) => {
                    let mut first = buf0;
                    first.destroy(fd);
                    return Err(err);
                }
            };
            let gamma_prop = if format == SbcFormat::C8 {
                crtc_gamma_lut_prop(fd, crtc_id)?
            } else {
                None
            };
            Ok(Self {
                file,
                caps,
                format,
                width: scan_w,
                height: scan_h,
                bpp,
                crtc_id,
                connector_id,
                mode,
                bufs: [buf0, buf1],
                front: 0,
                gamma_prop,
                gamma_blob: 0,
                modeset_done: false,
                saved_crtc,
                crtc_touched: false,
                is_master: true,
                crtc_index,
                flip_stats: FlipStats::default(),
                pending_submit: None,
            })
        }

        pub(super) fn set_master(&mut self) -> Result<(), KmsError> {
            ioctl_none(self.file.as_raw_fd(), DRM_IOCTL_SET_MASTER, "set_master")?;
            self.is_master = true;
            Ok(())
        }

        pub(super) fn drop_master(&mut self) -> Result<(), KmsError> {
            if !self.is_master {
                return Ok(());
            }
            self.is_master = false;
            ioctl_none(self.file.as_raw_fd(), DRM_IOCTL_DROP_MASTER, "drop_master")
        }

        pub(super) fn force_modeset(&mut self) {
            self.modeset_done = false;
        }

        /// Puts back the CRTC state saved at open and clears the programmed `GAMMA_LUT`.
        pub(super) fn restore_crtc(&mut self) -> Result<(), KmsError> {
            if !self.crtc_touched || !self.is_master {
                return Ok(());
            }
            self.crtc_touched = false;
            self.modeset_done = false;
            let fd = self.file.as_raw_fd();
            if let (Some(prop_id), true) = (self.gamma_prop, self.gamma_blob != 0) {
                let mut reset = DrmModeObjSetProperty {
                    value: 0,
                    prop_id,
                    obj_id: self.crtc_id,
                    obj_type: DRM_MODE_OBJECT_CRTC,
                    pad: 0,
                };
                let _ = ioctl_mut(
                    fd,
                    DRM_IOCTL_MODE_OBJ_SETPROPERTY,
                    &mut reset,
                    "reset_gamma_lut",
                );
            }
            let mut crtc = self.saved_crtc;
            if crtc.fb_id != 0 && crtc.mode_valid != 0 {
                crtc.set_connectors_ptr = (&self.connector_id as *const u32) as u64;
                crtc.count_connectors = 1;
            } else {
                crtc = empty_crtc(self.crtc_id);
            }
            ioctl_mut(fd, DRM_IOCTL_MODE_SETCRTC, &mut crtc, "restore_crtc")
        }

        fn program_gamma(&mut self, palette: &C8Palette) -> Result<(), KmsError> {
            let Some(prop_id) = self.gamma_prop else {
                return Err(KmsError::MissingPalette);
            };
            let fd = self.file.as_raw_fd();
            let mut lut = [DrmColorLut {
                red: 0,
                green: 0,
                blue: 0,
                reserved: 0,
            }; GAMMA_LUT_ENTRIES];
            for (idx, slot) in lut.iter_mut().enumerate() {
                let argb = palette.get(idx as u8).unwrap_or(0);
                let (r, g, b) = argb_to_rgb(argb);
                slot.red = scale_u16(r);
                slot.green = scale_u16(g);
                slot.blue = scale_u16(b);
            }
            if self.gamma_blob != 0 {
                let mut destroy = DrmModeDestroyBlob {
                    blob_id: self.gamma_blob,
                };
                let _ = ioctl_mut(
                    fd,
                    DRM_IOCTL_MODE_DESTROYPROPBLOB,
                    &mut destroy,
                    "destroy_blob",
                );
                self.gamma_blob = 0;
            }
            let mut blob = DrmModeCreateBlob {
                data: lut.as_ptr() as u64,
                length: (size_of::<DrmColorLut>() * GAMMA_LUT_ENTRIES) as u32,
                blob_id: 0,
            };
            ioctl_mut(fd, DRM_IOCTL_MODE_CREATEPROPBLOB, &mut blob, "create_blob")?;
            let mut set = DrmModeObjSetProperty {
                value: u64::from(blob.blob_id),
                prop_id,
                obj_id: self.crtc_id,
                obj_type: DRM_MODE_OBJECT_CRTC,
                pad: 0,
            };
            if let Err(err) = ioctl_mut(
                fd,
                DRM_IOCTL_MODE_OBJ_SETPROPERTY,
                &mut set,
                "set_gamma_lut",
            ) {
                let mut destroy = DrmModeDestroyBlob {
                    blob_id: blob.blob_id,
                };
                let _ = ioctl_mut(
                    fd,
                    DRM_IOCTL_MODE_DESTROYPROPBLOB,
                    &mut destroy,
                    "destroy_blob",
                );
                return Err(err);
            }
            self.gamma_blob = blob.blob_id;
            Ok(())
        }

        pub(super) fn present(
            &mut self,
            src: &[u8],
            src_stride: u32,
            palette: Option<&C8Palette>,
        ) -> Result<(), KmsError> {
            if self.present_async(src, src_stride, palette)? == PresentKind::FlipQueued {
                let seqs = wait_flip(self.file.as_raw_fd())?;
                self.flip_stats.record(self.pending_submit.take(), &seqs);
            }
            Ok(())
        }

        pub(super) fn raw_fd(&self) -> RawFd {
            self.file.as_raw_fd()
        }

        pub(super) fn handle_drm_events(&mut self) -> Result<u32, KmsError> {
            let seqs = read_drm_events(self.file.as_raw_fd())?;
            self.flip_stats.record(self.pending_submit.take(), &seqs);
            Ok(u32::try_from(seqs.len()).unwrap_or(u32::MAX))
        }

        pub(super) fn flip_stats(&self) -> FlipStats {
            self.flip_stats
        }

        pub(super) fn program_palette(&mut self, palette: &C8Palette) -> Result<(), KmsError> {
            self.program_gamma(palette)
        }

        pub(super) fn read_gamma_lut(&self) -> Result<Vec<[u8; 3]>, KmsError> {
            let fd = self.file.as_raw_fd();
            let Some(prop_id) = self.gamma_prop else {
                return Err(KmsError::MissingPalette);
            };
            let blob_id = crtc_prop_value(fd, self.crtc_id, prop_id)?;
            let blob_id = u32::try_from(blob_id)
                .ok()
                .filter(|b| *b != 0)
                .ok_or_else(|| KmsError::Drm {
                    op: "get_blob",
                    detail: "CRTC holds no GAMMA_LUT blob".to_owned(),
                })?;
            let mut blob = DrmModeGetBlob {
                blob_id,
                length: 0,
                data: 0,
            };
            ioctl_mut(fd, DRM_IOCTL_MODE_GETPROPBLOB, &mut blob, "get_blob")?;
            let len = bounded_drm_count(blob.length, 4_096 * 8, "get_blob")?;
            let mut bytes = vec![0u8; len];
            blob.data = bytes.as_mut_ptr() as u64;
            ioctl_mut(fd, DRM_IOCTL_MODE_GETPROPBLOB, &mut blob, "get_blob")?;
            bytes.truncate((blob.length as usize).min(len));
            parse_gamma_lut_blob(&bytes)
        }

        pub(super) fn present_async(
            &mut self,
            src: &[u8],
            src_stride: u32,
            palette: Option<&C8Palette>,
        ) -> Result<PresentKind, KmsError> {
            let bpp_bytes = (self.bpp / 8) as usize;
            let row_bytes = (self.width as usize)
                .checked_mul(bpp_bytes)
                .ok_or_else(|| KmsError::Drm {
                    op: "present",
                    detail: "row byte size overflows usize".to_owned(),
                })?;
            let expected = (src_stride as usize)
                .checked_mul(self.height as usize)
                .ok_or_else(|| KmsError::Drm {
                    op: "present",
                    detail: "source buffer size overflows usize".to_owned(),
                })?;
            if src.len() < expected || (src_stride as usize) < row_bytes {
                return Err(KmsError::BufferSize {
                    expected,
                    got: src.len(),
                });
            }
            if self.format == SbcFormat::C8 {
                let pal = palette.ok_or(KmsError::MissingPalette)?;
                self.program_gamma(pal)?;
            }
            let back = 1 - self.front;
            let pitch = self.bufs[back].pitch as usize;
            let map = self.bufs[back].map;
            let buf_size = self.bufs[back].size;
            let dst_needed = pitch.checked_mul(self.height as usize);
            if map.is_null() {
                return Err(KmsError::Drm {
                    op: "present",
                    detail: "dumb buffer is unmapped".to_owned(),
                });
            }
            if pitch < row_bytes || dst_needed.is_none_or(|n| n > buf_size) {
                return Err(KmsError::Drm {
                    op: "present",
                    detail: "dumb buffer mapping is smaller than frame geometry".to_owned(),
                });
            }
            for y in 0..self.height as usize {
                let src_off = y * (src_stride as usize);
                let dst_off = y * pitch;
                // SAFETY: `map` is a live writable mapping of `buf_size` bytes.
                // Both `src_off + row_bytes <= src.len()` and `dst_off + row_bytes <= buf_size`
                // are verified above.
                unsafe {
                    ptr::copy_nonoverlapping(
                        src.as_ptr().add(src_off),
                        map.add(dst_off),
                        row_bytes,
                    );
                }
            }
            let fd = self.file.as_raw_fd();
            let fb_id = self.bufs[back].fb_id;
            if !self.modeset_done {
                let mut crtc = DrmModeCrtc {
                    set_connectors_ptr: (&self.connector_id as *const u32) as u64,
                    count_connectors: 1,
                    crtc_id: self.crtc_id,
                    fb_id,
                    x: 0,
                    y: 0,
                    gamma_size: 0,
                    mode_valid: 1,
                    mode: self.mode,
                };
                ioctl_mut(fd, DRM_IOCTL_MODE_SETCRTC, &mut crtc, "setcrtc")?;
                self.modeset_done = true;
                self.crtc_touched = true;
                self.front = back;
                Ok(PresentKind::Modeset)
            } else {
                let mut flip = DrmModeCrtcPageFlip {
                    crtc_id: self.crtc_id,
                    fb_id,
                    flags: DRM_MODE_PAGE_FLIP_EVENT,
                    reserved: 0,
                    user_data: 0,
                };
                let submit = current_vblank(fd, self.crtc_index)?;
                ioctl_mut(fd, DRM_IOCTL_MODE_PAGE_FLIP, &mut flip, "page_flip")?;
                self.pending_submit = Some(submit);
                self.front = back;
                Ok(PresentKind::FlipQueued)
            }
        }
    }
}
