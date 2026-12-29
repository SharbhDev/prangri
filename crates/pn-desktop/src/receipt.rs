//! Pure-Rust local `pn.first-hour.v1` receipt writer (`ADR-0016`, `design/usability.md`).

use core::fmt::Write as _;
use std::fs;
use std::path::Path;

use crate::DesktopHostError;

/// Canonical first-hour receipt schema identifier.
pub const FIRST_HOUR_SCHEMA: &str = "pn.first-hour.v1";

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
}

fn sanitize_token(raw: &str) -> String {
    raw.chars().filter(|c| !c.is_control()).take(128).collect()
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
            c if (c as u32) < 0x20 || c == '\u{7F}' => {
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
            version: sanitize_token(&version.into()),
            artifact,
            input,
            live_window: true,
            frame_digest: Some(frame_digest),
            error_class: None,
            error_code: None,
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
            version: sanitize_token(&version.into()),
            artifact,
            input,
            live_window: false,
            frame_digest,
            error_class: Some(error_class),
            error_code: Some(sanitize_token(&error_code.into())),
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

    /// Serializes all `12` canonical fields of `pn.first-hour.v1` as JSON.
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
            "{{\n  \"schema\": \"{}\",\n  \"status\": \"{}\",\n  \"version\": \"{}\",\n  \"os\": \"{}\",\n  \"arch\": \"{}\",\n  \"artifact\": \"{}\",\n  \"surface\": \"desktop\",\n  \"backend\": \"pn-desktop\",\n  \"input\": \"{}\",\n  \"frame_digest\": {digest},\n  \"error_class\": {err_class},\n  \"error_code\": {err_code}\n}}\n",
            FIRST_HOUR_SCHEMA,
            self.status_str(),
            json_escape(&self.version),
            Self::host_os(),
            Self::host_arch(),
            self.artifact.as_str(),
            self.input.as_str(),
        )
    }

    /// Writes the JSON receipt to `path`, rejecting symlink targets.
    pub fn write_to_path(&self, path: &Path) -> Result<(), DesktopHostError> {
        if let Ok(meta) = fs::symlink_metadata(path)
            && meta.file_type().is_symlink()
        {
            return Err(DesktopHostError::Surface(
                "refusing to write receipt to symlink".to_owned(),
            ));
        }
        fs::write(path, self.to_json()).map_err(|err| DesktopHostError::Surface(err.to_string()))
    }
}
