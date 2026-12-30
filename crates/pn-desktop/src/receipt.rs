//! Pure-Rust local `pn.first-hour.v1` receipt writer (`ADR-0016`, `design/usability.md`).

use core::fmt::Write as _;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use pn_core::{PointerButton, WidgetEvent, WidgetKey, is_unsafe_ui_char, scrub_k_inv_12};

use crate::DesktopHostError;

/// Canonical first-hour receipt schema identifier.
pub const FIRST_HOUR_SCHEMA: &str = "pn.first-hour.v1";

/// Maximum UTF-8 byte length retained for receipt string tokens (`version`, `error_code`).
pub const MAX_RECEIPT_TOKEN_BYTES: usize = 128;

const MAX_RAW_TOKEN_BYTES: usize = 1_024;
static RECEIPT_TMP_SEQ: AtomicU64 = AtomicU64::new(0);

#[cfg(unix)]
const fn unix_o_nofollow() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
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
        0x2_0000
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios",
        target_os = "linux"
    )))]
    {
        0
    }
}

#[cfg(unix)]
const fn unix_o_nonblock() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios"
    ))]
    {
        0x0004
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
        0x0800
    }
    #[cfg(all(target_os = "linux", any(target_arch = "mips", target_arch = "mips64")))]
    {
        0x0080
    }
    #[cfg(all(
        target_os = "linux",
        any(target_arch = "sparc", target_arch = "sparc64")
    ))]
    {
        0x4000
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios",
        target_os = "linux"
    )))]
    {
        0
    }
}

fn truncate_utf8(text: &str, max_bytes: usize) -> &str {
    if text.len() <= max_bytes {
        return text;
    }
    let mut end = max_bytes;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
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

fn reject_symlink_ancestors(dir: &Path) -> Result<(), DesktopHostError> {
    for ancestor in dir.ancestors() {
        if ancestor.as_os_str().is_empty()
            || ancestor.parent().is_none()
            || is_system_root_symlink(ancestor)
        {
            continue;
        }
        match fs::symlink_metadata(ancestor) {
            Ok(meta) => {
                if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
                    return Err(DesktopHostError::Surface(
                        "receipt ancestor must be a real non-symlink directory".to_owned(),
                    ));
                }
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => {}
            Err(err) => return Err(DesktopHostError::Surface(err.to_string())),
        }
    }
    Ok(())
}

fn reject_symlink_or_nonfile(path: &Path) -> Result<(), DesktopHostError> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if meta.file_type().is_symlink() || !meta.file_type().is_file() {
                return Err(DesktopHostError::Surface(
                    "refusing to write receipt to symlink or non-regular file".to_owned(),
                ));
            }
            Ok(())
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(DesktopHostError::Surface(err.to_string())),
    }
}

/// Artifact that produced a [`FirstHourReceipt`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FirstHourArtifact {
    PnKit,
    PnGui,
}

impl FirstHourArtifact {
    /// Returns the canonical receipt artifact string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PnKit => "pn-kit",
            Self::PnGui => "pn-gui",
        }
    }
}

/// Highest input milestone observed during the first-hour session.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FirstHourInput {
    None,
    Pointer,
    Ascii,
}

impl FirstHourInput {
    /// Returns the canonical receipt input string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Pointer => "pointer",
            Self::Ascii => "ascii",
        }
    }
}

/// Maximum input events retained inside one [`FirstHourReceipt`].
pub const MAX_RECEIPT_INPUT_EVENTS: usize = 32;

/// Origin of one recorded first-hour input event.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FirstHourInputSource {
    /// The OS windowing backend delivered the event to the live window.
    Os,
    /// The caller queued the event in process without the OS.
    Synthetic,
}

impl FirstHourInputSource {
    /// Returns the canonical receipt source string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Os => "os",
            Self::Synthetic => "synthetic",
        }
    }
}

/// One pointer click or ASCII key press recorded in a first-hour receipt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FirstHourInputEvent {
    /// Pointer press at window pixel `(x, y)`.
    Pointer {
        source: FirstHourInputSource,
        button: PointerButton,
        x: i32,
        y: i32,
    },
    /// Printable ASCII key press.
    Key {
        source: FirstHourInputSource,
        ch: char,
    },
}

impl FirstHourInputEvent {
    /// Maps a `PointerDown` or printable ASCII `Key` event onto a receipt input event.
    #[must_use]
    pub fn from_widget_event(event: &WidgetEvent, source: FirstHourInputSource) -> Option<Self> {
        match *event {
            WidgetEvent::PointerDown { x, y, button, .. } => Some(Self::Pointer {
                source,
                button,
                x,
                y,
            }),
            WidgetEvent::Key {
                key: WidgetKey::Char(ch),
                ..
            } if ch.is_ascii() && !ch.is_ascii_control() => Some(Self::Key { source, ch }),
            _ => None,
        }
    }

    fn to_json(self) -> String {
        match self {
            Self::Pointer {
                source,
                button,
                x,
                y,
            } => {
                let button = match button {
                    PointerButton::Primary => "primary",
                    PointerButton::Secondary => "secondary",
                    PointerButton::Middle => "middle",
                };
                format!(
                    "{{\"kind\": \"pointer\", \"source\": \"{}\", \"button\": \"{button}\", \"x\": {x}, \"y\": {y}}}",
                    source.as_str()
                )
            }
            Self::Key { source, ch } => format!(
                "{{\"kind\": \"key\", \"source\": \"{}\", \"key\": \"{}\"}}",
                source.as_str(),
                json_escape(ch.encode_utf8(&mut [0u8; 4]))
            ),
        }
    }
}

/// Serializes at most [`MAX_RECEIPT_INPUT_EVENTS`] input events as a JSON array.
#[must_use]
pub fn input_events_json(events: &[FirstHourInputEvent]) -> String {
    let bounded = &events[..events.len().min(MAX_RECEIPT_INPUT_EVENTS)];
    if bounded.is_empty() {
        return "[]".to_owned();
    }
    let body: Vec<String> = bounded
        .iter()
        .map(|ev| format!("    {}", ev.to_json()))
        .collect();
    format!("[\n{}\n  ]", body.join(",\n"))
}

/// Fail-closed error classifications defined by `design/usability.md`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FirstHourErrorClass {
    MissingToolchain,
    CrateResolve,
    MissingDisplay,
    WindowInit,
    InputUnhandled,
}

impl FirstHourErrorClass {
    /// Returns the canonical receipt error class string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MissingToolchain => "missing_toolchain",
            Self::CrateResolve => "crate_resolve",
            Self::MissingDisplay => "missing_display",
            Self::WindowInit => "window_init",
            Self::InputUnhandled => "input_unhandled",
        }
    }
}

/// Local zero-telemetry first-hour receipt (`schema = "pn.first-hour.v1"`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FirstHourReceipt {
    version: String,
    artifact: FirstHourArtifact,
    input: FirstHourInput,
    live_window: bool,
    frame_digest: Option<u64>,
    error_class: Option<FirstHourErrorClass>,
    error_code: Option<String>,
    input_events: Vec<FirstHourInputEvent>,
}

fn sanitize_token(raw: &str, fallback: &str) -> String {
    let bounded = truncate_utf8(raw, MAX_RAW_TOKEN_BYTES);
    let scrubbed_pre = scrub_k_inv_12(bounded);
    let cleaned: String = scrubbed_pre
        .chars()
        .filter(|&c| !is_unsafe_ui_char(c))
        .collect();
    let scrubbed_post = scrub_k_inv_12(&cleaned);
    let trimmed = truncate_utf8(scrubbed_post.trim(), MAX_RECEIPT_TOKEN_BYTES);
    if trimmed.is_empty() {
        fallback.to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn json_escape(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out
}

impl FirstHourReceipt {
    /// Creates an `ok` receipt for a live window that presented at least one frame.
    #[must_use]
    pub fn live_ok(
        version: impl Into<String>,
        artifact: FirstHourArtifact,
        input: FirstHourInput,
        frame_digest: u64,
    ) -> Self {
        Self {
            version: sanitize_token(&version.into(), "unknown"),
            artifact,
            input,
            live_window: true,
            frame_digest: Some(frame_digest),
            error_class: None,
            error_code: None,
            input_events: Vec::new(),
        }
    }

    /// Creates a fail-closed receipt with a classified error and local code.
    #[must_use]
    pub fn fail(
        version: impl Into<String>,
        artifact: FirstHourArtifact,
        input: FirstHourInput,
        frame_digest: Option<u64>,
        error_class: FirstHourErrorClass,
        error_code: impl Into<String>,
    ) -> Self {
        Self {
            version: sanitize_token(&version.into(), "unknown"),
            artifact,
            input,
            live_window: false,
            frame_digest,
            error_class: Some(error_class),
            error_code: Some(sanitize_token(&error_code.into(), "PN-FH-UNKNOWN")),
            input_events: Vec::new(),
        }
    }

    /// Creates a headless-smoke receipt. Headless runs can never report `status = "ok"`.
    #[must_use]
    pub fn headless_smoke(
        version: impl Into<String>,
        artifact: FirstHourArtifact,
        frame_digest: Option<u64>,
    ) -> Self {
        Self::fail(
            version,
            artifact,
            FirstHourInput::None,
            frame_digest,
            FirstHourErrorClass::MissingDisplay,
            "PN-FH-HEADLESS",
        )
    }

    /// Returns a copy that records at most [`MAX_RECEIPT_INPUT_EVENTS`] input events.
    #[must_use]
    pub fn with_input_events(mut self, events: &[FirstHourInputEvent]) -> Self {
        let bounded = &events[..events.len().min(MAX_RECEIPT_INPUT_EVENTS)];
        self.input_events = bounded.to_vec();
        self
    }

    /// Returns the recorded input events.
    #[must_use]
    pub fn input_events(&self) -> &[FirstHourInputEvent] {
        &self.input_events
    }

    /// Returns `true` only when a live window presented a frame without error.
    #[must_use]
    pub const fn is_ok(&self) -> bool {
        self.live_window && self.frame_digest.is_some() && self.error_class.is_none()
    }

    /// Returns `"ok"` or `"fail"` following the live-window rule.
    #[must_use]
    pub const fn status_str(&self) -> &'static str {
        if self.is_ok() { "ok" } else { "fail" }
    }

    /// Returns the host OS label matching `design/usability.md`.
    #[must_use]
    pub const fn host_os() -> &'static str {
        if cfg!(target_os = "macos") {
            "macOS"
        } else if cfg!(target_os = "linux") {
            "Linux"
        } else if cfg!(target_os = "windows") {
            "Windows"
        } else {
            std::env::consts::OS
        }
    }

    /// Returns the host CPU architecture string.
    #[must_use]
    pub const fn host_arch() -> &'static str {
        std::env::consts::ARCH
    }

    /// Serializes all `13` canonical fields of `pn.first-hour.v1` as JSON.
    #[must_use]
    pub fn to_json(&self) -> String {
        let digest = match self.frame_digest {
            Some(val) => format!("\"0x{val:016x}\""),
            None => "null".to_owned(),
        };
        let err_class = match self.error_class {
            Some(cls) => format!("\"{}\"", cls.as_str()),
            None => "null".to_owned(),
        };
        let err_code = match &self.error_code {
            Some(code) => format!("\"{}\"", json_escape(code)),
            None => "null".to_owned(),
        };
        format!(
            "{{\n  \"schema\": \"{}\",\n  \"status\": \"{}\",\n  \"version\": \"{}\",\n  \"os\": \"{}\",\n  \"arch\": \"{}\",\n  \"artifact\": \"{}\",\n  \"surface\": \"desktop\",\n  \"backend\": \"pn-desktop\",\n  \"input\": \"{}\",\n  \"frame_digest\": {digest},\n  \"error_class\": {err_class},\n  \"error_code\": {err_code},\n  \"input_events\": {}\n}}\n",
            FIRST_HOUR_SCHEMA,
            self.status_str(),
            json_escape(&self.version),
            Self::host_os(),
            Self::host_arch(),
            self.artifact.as_str(),
            self.input.as_str(),
            input_events_json(&self.input_events),
        )
    }

    /// Writes the JSON receipt atomically to `path`, rejecting symlinks and non-regular targets.
    pub fn write_to_path(&self, path: &Path) -> Result<(), DesktopHostError> {
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        reject_symlink_ancestors(parent)?;
        reject_symlink_or_nonfile(path)?;
        let fname = path
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| DesktopHostError::Surface("invalid receipt file name".to_owned()))?;
        let pid = std::process::id();
        let payload = self.to_json();
        let mut opened = None;
        for _ in 0..64u32 {
            let seq = RECEIPT_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
            let tmp = parent.join(format!(".{fname}.tmp.{pid}.{seq}"));
            let mut opts = OpenOptions::new();
            opts.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                opts.mode(0o600)
                    .custom_flags(unix_o_nofollow() | unix_o_nonblock());
            }
            match opts.open(&tmp) {
                Ok(file) => {
                    opened = Some((tmp, file));
                    break;
                }
                Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(err) => return Err(DesktopHostError::Surface(err.to_string())),
            }
        }
        let Some((tmp, mut file)) = opened else {
            return Err(DesktopHostError::Surface(
                "failed allocating unique receipt temp file".to_owned(),
            ));
        };
        let write_res = (|| -> io::Result<()> {
            if !file.metadata()?.file_type().is_file() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "receipt temp file is not regular",
                ));
            }
            file.write_all(payload.as_bytes())?;
            file.sync_all()
        })();
        drop(file);
        if let Err(err) = write_res {
            let _ = fs::remove_file(&tmp);
            return Err(DesktopHostError::Surface(err.to_string()));
        }
        if let Err(err) = reject_symlink_ancestors(parent) {
            let _ = fs::remove_file(&tmp);
            return Err(err);
        }
        if let Err(err) = reject_symlink_or_nonfile(path) {
            let _ = fs::remove_file(&tmp);
            return Err(err);
        }
        if let Err(err) = fs::rename(&tmp, path) {
            let _ = fs::remove_file(&tmp);
            return Err(DesktopHostError::Surface(err.to_string()));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::json_escape;

    #[test]
    fn json_escape_encodes_controls_and_line_separators() {
        assert_eq!(
            json_escape("a\u{0085}\u{2028}\u{2029}b"),
            "a\\u0085\\u2028\\u2029b"
        );
    }
}
