//! Fail-closed on-device configuration for SBC kiosks.
//!
//! The file is untrusted input. The parser accepts at most [`MAX_CONFIG_BYTES`]
//! of printable ASCII, tabs, and `LF` or `CRLF` line ends. It accepts blank
//! lines, full-line `#` comments, and `key = value` lines with these keys:
//!
//! | Key | Values | Default |
//! | :--- | :--- | :--- |
//! | `theme` | one of the [`ALL_THEMES`](crate::ALL_THEMES) slugs | `prangri-dark` |
//! | `cvd` | `on`, `off` | `off` |
//! | `resolution` | `auto`, `<width>x<height>` up to `1920x1080` | `1280x720` |
//! | `format` | `auto`, `c8`, `rgb565` | `auto` |
//!
//! An unknown key, a duplicate key, or an invalid value rejects the whole file.
//! Error text never repeats bytes from the file.

use core::fmt;
use std::fs::OpenOptions;
use std::io::{self, Read};
use std::path::Path;

use crate::abi::{SbcFormat, sbc_blitter_within_1080p_cap};
use crate::theme::SbcThemeId;

/// Maximum accepted size of one configuration file.
pub const MAX_CONFIG_BYTES: usize = 4_096;

/// Smallest width or height that [`SbcScene`](crate::SbcScene) accepts.
const MIN_DIMENSION: u32 = 32;
const MAX_DIMENSION_DIGITS: usize = 4;

/// Requested display mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SbcResolution {
    /// Use the first mode that the connector reports.
    Auto,
    /// Use this mode when the connector reports it.
    Fixed { width: u32, height: u32 },
}

impl SbcResolution {
    /// Returns the `(width, height)` request for the KMS leaf.
    ///
    /// `(0, 0)` matches no mode, so the leaf takes the first connector mode.
    #[must_use]
    pub const fn requested_mode(self) -> (u32, u32) {
        match self {
            Self::Auto => (0, 0),
            Self::Fixed { width, height } => (width, height),
        }
    }
}

/// Scanout pixel format preference.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SbcFormatPreference {
    /// `C8` when the plane and CRTC support it, else `RGB565`.
    #[default]
    Auto,
    /// `C8` only. Startup fails when the hardware cannot scan it out.
    C8,
    /// `RGB565` only. This skips the `C8` path.
    Rgb565,
}

impl SbcFormatPreference {
    /// Returns the format to force on the KMS leaf, or `None` to probe.
    #[must_use]
    pub const fn forced(self) -> Option<SbcFormat> {
        match self {
            Self::Auto => None,
            Self::C8 => Some(SbcFormat::C8),
            Self::Rgb565 => Some(SbcFormat::Rgb565),
        }
    }
}

/// Validated on-device kiosk settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SbcDeviceConfig {
    pub theme: SbcThemeId,
    pub cvd_safe: bool,
    pub resolution: SbcResolution,
    pub format: SbcFormatPreference,
}

impl Default for SbcDeviceConfig {
    fn default() -> Self {
        Self {
            theme: SbcThemeId::PrangriDark,
            cvd_safe: false,
            resolution: SbcResolution::Fixed {
                width: 1280,
                height: 720,
            },
            format: SbcFormatPreference::Auto,
        }
    }
}

/// Reason that a configuration file was rejected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfigError {
    /// The file is larger than [`MAX_CONFIG_BYTES`].
    TooLarge,
    /// A line holds a byte that is not printable ASCII or a tab.
    ForbiddenByte { line: usize },
    /// A line is not blank, a comment, or `key = value`.
    Syntax { line: usize },
    /// A line names a key that does not exist.
    UnknownKey { line: usize },
    /// A line repeats a key.
    DuplicateKey { line: usize, key: &'static str },
    /// A line holds a value that the key does not accept.
    InvalidValue { line: usize, key: &'static str },
    /// The path is a symlink, a directory, a FIFO, or a device node.
    NotRegularFile,
    /// The operating system cannot read the file.
    Io { kind: io::ErrorKind },
}

fn expected_values(key: &str) -> &'static str {
    match key {
        "theme" => "a theme slug",
        "cvd" => "on or off",
        "resolution" => "auto or WIDTHxHEIGHT from 32x32 to 1920x1080",
        _ => "auto, c8, or rgb565",
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge => write!(f, "config is larger than {MAX_CONFIG_BYTES} bytes"),
            Self::ForbiddenByte { line } => write!(
                f,
                "config line {line}: only printable ASCII and tabs are allowed"
            ),
            Self::Syntax { line } => write!(f, "config line {line}: expected 'key = value'"),
            Self::UnknownKey { line } => write!(
                f,
                "config line {line}: unknown key (expected theme, cvd, resolution, or format)"
            ),
            Self::DuplicateKey { line, key } => {
                write!(f, "config line {line}: duplicate key '{key}'")
            }
            Self::InvalidValue { line, key } => write!(
                f,
                "config line {line}: invalid value for '{key}' (expected {})",
                expected_values(key)
            ),
            Self::NotRegularFile => f.write_str("config path is not a regular file"),
            Self::Io { kind } => write!(f, "cannot read config: {kind}"),
        }
    }
}

impl core::error::Error for ConfigError {}

fn io_error(err: &io::Error) -> ConfigError {
    ConfigError::Io { kind: err.kind() }
}

#[cfg(unix)]
const fn unix_o_nofollow() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "ios"
    ))]
    {
        0x0100
    }
    #[cfg(all(
        target_os = "linux",
        any(
            target_arch = "aarch64",
            target_arch = "arm",
            target_arch = "powerpc",
            target_arch = "powerpc64"
        )
    ))]
    {
        0o100000
    }
    #[cfg(all(
        target_os = "linux",
        not(any(
            target_arch = "aarch64",
            target_arch = "arm",
            target_arch = "powerpc",
            target_arch = "powerpc64"
        ))
    ))]
    {
        0o400000
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "ios",
        target_os = "linux"
    )))]
    {
        0
    }
}

#[cfg(unix)]
const fn unix_o_nonblock() -> i32 {
    #[cfg(miri)]
    {
        0
    }
    #[cfg(all(
        not(miri),
        any(
            target_os = "macos",
            target_os = "freebsd",
            target_os = "openbsd",
            target_os = "netbsd",
            target_os = "dragonfly",
            target_os = "ios"
        )
    ))]
    {
        0x0004
    }
    #[cfg(all(
        not(miri),
        target_os = "linux",
        not(any(
            target_arch = "mips",
            target_arch = "mips64",
            target_arch = "sparc",
            target_arch = "sparc64"
        ))
    ))]
    {
        0o4000
    }
    #[cfg(all(
        not(miri),
        target_os = "linux",
        any(target_arch = "mips", target_arch = "mips64")
    ))]
    {
        0x0080
    }
    #[cfg(all(
        not(miri),
        target_os = "linux",
        any(target_arch = "sparc", target_arch = "sparc64")
    ))]
    {
        0x4000
    }
    #[cfg(all(
        not(miri),
        not(any(
            target_os = "macos",
            target_os = "freebsd",
            target_os = "openbsd",
            target_os = "netbsd",
            target_os = "dragonfly",
            target_os = "ios",
            target_os = "linux"
        ))
    ))]
    {
        0
    }
}

#[cfg(unix)]
const fn unix_eloop() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "ios",
        all(
            target_os = "linux",
            any(target_arch = "sparc", target_arch = "sparc64")
        )
    ))]
    {
        62
    }
    #[cfg(all(target_os = "linux", any(target_arch = "mips", target_arch = "mips64")))]
    {
        90
    }
    #[cfg(all(
        target_os = "linux",
        not(any(
            target_arch = "mips",
            target_arch = "mips64",
            target_arch = "sparc",
            target_arch = "sparc64"
        ))
    ))]
    {
        40
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "ios",
        target_os = "linux"
    )))]
    {
        0
    }
}

fn is_eloop(err: &io::Error) -> bool {
    #[cfg(unix)]
    {
        let code = unix_eloop();
        code != 0 && err.raw_os_error() == Some(code)
    }
    #[cfg(not(unix))]
    {
        let _ = err;
        false
    }
}

fn is_system_root_symlink(path: &Path) -> bool {
    #[cfg(target_os = "macos")]
    {
        matches!(path.to_str(), Some("/var" | "/tmp" | "/etc"))
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = path;
        false
    }
}

fn is_symlink_or_reparse(meta: &std::fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt as _;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        meta.file_type().is_symlink()
            || (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0
    }
    #[cfg(not(windows))]
    {
        meta.file_type().is_symlink()
    }
}

fn reject_symlink_ancestors(path: &Path) -> Result<(), ConfigError> {
    for ancestor in path.ancestors().skip(1) {
        if ancestor.as_os_str().is_empty() || is_system_root_symlink(ancestor) {
            continue;
        }
        match std::fs::symlink_metadata(ancestor) {
            Ok(meta) => {
                if is_symlink_or_reparse(&meta) || !meta.file_type().is_dir() {
                    return Err(ConfigError::NotRegularFile);
                }
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => continue,
            Err(err) => return Err(io_error(&err)),
        }
    }
    Ok(())
}

fn parse_dimension(text: &str, max: u32) -> Option<u32> {
    if text.is_empty()
        || text.len() > MAX_DIMENSION_DIGITS
        || text.starts_with('0')
        || !text.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let value = text.parse::<u32>().ok()?;
    (MIN_DIMENSION..=max).contains(&value).then_some(value)
}

fn parse_resolution(value: &str) -> Option<SbcResolution> {
    if value == "auto" {
        return Some(SbcResolution::Auto);
    }
    let (width, height) = value.split_once('x')?;
    let width = parse_dimension(width, 1920)?;
    let height = parse_dimension(height, 1080)?;
    sbc_blitter_within_1080p_cap(width, height).then_some(SbcResolution::Fixed { width, height })
}

/// Returns the text of one line when every byte is allowed.
fn line_text(raw: &[u8]) -> Option<&str> {
    let raw = raw.strip_suffix(b"\r").unwrap_or(raw);
    if !raw
        .iter()
        .all(|&b| b == b'\t' || (b' '..=b'~').contains(&b))
    {
        return None;
    }
    core::str::from_utf8(raw).ok()
}

impl SbcDeviceConfig {
    /// Parses one configuration file, starting from [`Self::default`].
    pub fn parse(bytes: &[u8]) -> Result<Self, ConfigError> {
        if bytes.len() > MAX_CONFIG_BYTES {
            return Err(ConfigError::TooLarge);
        }
        let mut config = Self::default();
        let mut seen: Vec<&'static str> = Vec::new();
        for (index, raw) in bytes.split(|&b| b == b'\n').enumerate() {
            let line = index + 1;
            let text = line_text(raw)
                .ok_or(ConfigError::ForbiddenByte { line })?
                .trim();
            if text.is_empty() || text.starts_with('#') {
                continue;
            }
            let (key, value) = text.split_once('=').ok_or(ConfigError::Syntax { line })?;
            let key = match key.trim() {
                "theme" => "theme",
                "cvd" => "cvd",
                "resolution" => "resolution",
                "format" => "format",
                _ => return Err(ConfigError::UnknownKey { line }),
            };
            if seen.contains(&key) {
                return Err(ConfigError::DuplicateKey { line, key });
            }
            seen.push(key);
            config
                .set(key, value.trim())
                .ok_or(ConfigError::InvalidValue { line, key })?;
        }
        Ok(config)
    }

    fn set(&mut self, key: &str, value: &str) -> Option<()> {
        match key {
            "theme" => self.theme = SbcThemeId::from_slug(value)?,
            "cvd" => {
                self.cvd_safe = match value {
                    "on" => true,
                    "off" => false,
                    _ => return None,
                };
            }
            "resolution" => self.resolution = parse_resolution(value)?,
            _ => {
                self.format = match value {
                    "auto" => SbcFormatPreference::Auto,
                    "c8" => SbcFormatPreference::C8,
                    "rgb565" => SbcFormatPreference::Rgb565,
                    _ => return None,
                };
            }
        }
        Some(())
    }

    /// Reads and parses the regular file at `path`.
    ///
    /// Symlinks (including symlink ancestors), directories, FIFOs, and device
    /// nodes are rejected before and after opening, and the read stops after
    /// [`MAX_CONFIG_BYTES`].
    pub fn load(path: &Path) -> Result<Self, ConfigError> {
        reject_symlink_ancestors(path)?;
        let lmeta = std::fs::symlink_metadata(path).map_err(|e| io_error(&e))?;
        if is_symlink_or_reparse(&lmeta) || !lmeta.file_type().is_file() {
            return Err(ConfigError::NotRegularFile);
        }
        let mut opts = OpenOptions::new();
        opts.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt as _;
            opts.custom_flags(unix_o_nofollow() | unix_o_nonblock());
        }
        let file = opts.open(path).map_err(|e| {
            if is_eloop(&e) {
                ConfigError::NotRegularFile
            } else {
                io_error(&e)
            }
        })?;
        reject_symlink_ancestors(path)?;
        let fmeta = file.metadata().map_err(|e| io_error(&e))?;
        if !fmeta.file_type().is_file() {
            return Err(ConfigError::NotRegularFile);
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt as _;
            if lmeta.dev() != fmeta.dev() || lmeta.ino() != fmeta.ino() {
                return Err(ConfigError::NotRegularFile);
            }
        }
        let mut bytes = Vec::new();
        file.take(MAX_CONFIG_BYTES as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| io_error(&e))?;
        Self::parse(&bytes)
    }
}
