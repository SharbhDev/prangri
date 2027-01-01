//! Zero-dependency `SRX_CORE_BACKEND` runtime rollback switch and soak summary types.
//!
//! Enables one-restart fallback between the pure-Rust oracle crates, linked Wave 3
//! Shulni (`.sn`) packages, and dual-run verification mode (`ADR-0004`, `P-06`).

#![deny(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use core::fmt;

use crate::rollback_sanitize::sanitize_backend_value;

/// Environment variable selecting the active Wave 3 core oracle backend.
pub const ENV_CORE_BACKEND: &str = "SRX_CORE_BACKEND";

/// Environment variable selecting the active host GUI shell backend.
pub const ENV_GUI_BACKEND: &str = "SRX_GUI_BACKEND";

/// Maximum iteration count accepted by `pn-wave3-soak`.
pub const MAX_SOAK_ITERATIONS: u32 = 100_000;

/// Active backend mode for Wave 3 rollback and dual-run parity soak.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RuntimeBackend {
    /// Pure-Rust oracle crates (`pn-seam`, `pn-layout`, `pn-core`, `pn-widgets`).
    RustOracle,
    /// Linked Wave 3 Shulni C11 packages (`wave3/{pn_seam,pn_core,pn_layout,pn_widgets,pn_render,pn_platform,pn_web}`).
    ShulniWave3,
    /// Dual-run comparison verifying exact parity between Rust and Shulni.
    DualVerify,
}

impl RuntimeBackend {
    /// Canonical lowercase string label for logs and JSON output.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::RustOracle => "rust",
            Self::ShulniWave3 => "shulni",
            Self::DualVerify => "dual",
        }
    }

    /// Parses a `SRX_CORE_BACKEND` value, failing closed on empty or unknown strings.
    pub fn parse(raw: &str) -> Result<Self, BackendConfigError> {
        let normalized = raw.trim().to_ascii_lowercase();
        match normalized.as_str() {
            "rust" | "oracle" => Ok(Self::RustOracle),
            "shulni" | "wave3" => Ok(Self::ShulniWave3),
            "dual" | "dual-verify" => Ok(Self::DualVerify),
            _ => Err(BackendConfigError::UnknownBackend(sanitize_backend_value(
                raw,
            ))),
        }
    }

    /// Reads [`ENV_CORE_BACKEND`], returning `default` only when the variable is unset.
    pub fn from_env_or(default: Self) -> Result<Self, BackendConfigError> {
        match std::env::var(ENV_CORE_BACKEND) {
            Ok(val) => Self::parse(&val),
            Err(std::env::VarError::NotPresent) => Ok(default),
            Err(std::env::VarError::NotUnicode(_)) => {
                Err(BackendConfigError::UnknownBackend("<non-utf8>".to_owned()))
            }
        }
    }
}

/// Active host GUI shell backend (`SRX_GUI_BACKEND`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GuiBackend {
    /// Sharbh Track A desktop host on patched `gpui 0.3.x`.
    Gpui,
    /// Low-memory KMS/DRM SBC host (`srx-sbc`).
    SrxSbc,
    /// Opt-in Prangri native desktop host (`crates/pn-ffi --features desktop-host`).
    Prangri,
}

impl GuiBackend {
    /// Canonical lowercase string label for logs and telemetry provenance.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Gpui => "gpui",
            Self::SrxSbc => "srx-sbc",
            Self::Prangri => "prangri",
        }
    }

    /// Parses a `SRX_GUI_BACKEND` value, failing closed on empty or unknown strings.
    pub fn parse(raw: &str) -> Result<Self, BackendConfigError> {
        let normalized = raw.trim().to_ascii_lowercase();
        match normalized.as_str() {
            "gpui" => Ok(Self::Gpui),
            "srx-sbc" | "sbc" => Ok(Self::SrxSbc),
            "prangri" | "pn" => Ok(Self::Prangri),
            _ => Err(BackendConfigError::UnknownGuiBackend(
                sanitize_backend_value(raw),
            )),
        }
    }

    /// Reads [`ENV_GUI_BACKEND`], returning `default` only when the variable is unset.
    pub fn from_env_or(default: Self) -> Result<Self, BackendConfigError> {
        match std::env::var(ENV_GUI_BACKEND) {
            Ok(val) => Self::parse(&val),
            Err(std::env::VarError::NotPresent) => Ok(default),
            Err(std::env::VarError::NotUnicode(_)) => Err(BackendConfigError::UnknownGuiBackend(
                "<non-utf8>".to_owned(),
            )),
        }
    }
}

/// Records backend provenance into a `UiTelemetrySink` with `K-INV-12` scrubbing.
#[cfg(feature = "desktop-host")]
pub fn record_backend_provenance(
    sink: &mut dyn pn_core::UiTelemetrySink,
    gui: GuiBackend,
    core: RuntimeBackend,
    timestamp_ms: u64,
) {
    let raw_note = format!(
        "gui_backend={} core_backend={}",
        gui.as_str(),
        core.as_str()
    );
    let scrubbed = pn_core::scrub_k_inv_12(&raw_note);
    sink.record(pn_core::UiTelemetryEvent {
        backend: pn_core::GpuBackend::Cpu,
        adapter_name: format!("pn-ffi:{}", gui.as_str()),
        is_software_fallback: matches!(gui, GuiBackend::SrxSbc | GuiBackend::Prangri),
        device_lost_events: 0,
        web_gpu_fallback_reason: None,
        frame_p99_us: 0,
        untouched_pane_repaints: 0,
        timestamp_ms,
        is_startup: true,
        note: scrubbed,
        backdrop_cap: None,
        presentation_regime: None,
        graphics_clamp_reason: None,
    });
}

/// Fail-closed configuration error for invalid backend environment values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BackendConfigError {
    /// Environment value does not match `rust`, `shulni`, or `dual`.
    UnknownBackend(String),
    /// Environment value does not match `gpui`, `srx-sbc`, or `prangri`.
    UnknownGuiBackend(String),
}

impl fmt::Display for BackendConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownBackend(val) => {
                let safe = sanitize_backend_value(val);
                write!(
                    f,
                    "invalid {ENV_CORE_BACKEND} value '{safe}'; expected rust, shulni, or dual"
                )
            }
            Self::UnknownGuiBackend(val) => {
                let safe = sanitize_backend_value(val);
                write!(
                    f,
                    "invalid {ENV_GUI_BACKEND} value '{safe}'; expected gpui, srx-sbc, or prangri"
                )
            }
        }
    }
}

impl core::error::Error for BackendConfigError {}

/// Deterministic JSON summary emitted by `pn-wave3-soak`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RollbackSoakSummary {
    pub backend: RuntimeBackend,
    pub iterations: u32,
    pub seam_ops: u64,
    pub core_ops: u64,
    pub layout_ops: u64,
    pub widget_ops: u64,
    pub render_ops: u64,
    pub platform_ops: u64,
    pub diff_ops: u64,
    pub web_ops: u64,
    pub sbc_ops: u64,
    pub shell_ops: u64,
    pub mismatches: u64,
    pub p99_us: u64,
    pub budget_us: u64,
    pub passed: bool,
}

impl RollbackSoakSummary {
    /// Formats the soak summary as a single-line JSON document.
    #[must_use]
    pub fn to_json(&self) -> String {
        format!(
            "{{\"backend\":\"{}\",\"iterations\":{},\"seam_ops\":{},\"core_ops\":{},\"layout_ops\":{},\"widget_ops\":{},\"render_ops\":{},\"platform_ops\":{},\"diff_ops\":{},\"web_ops\":{},\"sbc_ops\":{},\"shell_ops\":{},\"mismatches\":{},\"p99_us\":{},\"budget_us\":{},\"passed\":{}}}",
            self.backend.as_str(),
            self.iterations,
            self.seam_ops,
            self.core_ops,
            self.layout_ops,
            self.widget_ops,
            self.render_ops,
            self.platform_ops,
            self.diff_ops,
            self.web_ops,
            self.sbc_ops,
            self.shell_ops,
            self.mismatches,
            self.p99_us,
            self.budget_us,
            self.passed
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_backend_error_strips_controls_bidi_and_bounds_length() {
        let evil = format!("\x1b[31m\u{202E}evil\r\n{}", "x".repeat(200));
        let Err(err) = RuntimeBackend::parse(&evil) else {
            panic!("expected unknown backend error");
        };
        let rendered = err.to_string();
        assert!(!rendered.contains('\x1b'));
        assert!(!rendered.contains('\r'));
        assert!(!rendered.contains('\n'));
        assert!(!rendered.contains('\u{202E}'));
        assert!(rendered.contains("..."));
        assert!(rendered.len() < 160);

        let direct = BackendConfigError::UnknownBackend("bad\x1b\u{200B}\u{E0001}val".to_owned());
        let direct_str = direct.to_string();
        assert!(!direct_str.contains('\x1b'));
        assert!(!direct_str.contains('\u{200B}'));
        assert!(!direct_str.contains('\u{E0001}'));
        assert!(direct_str.contains("'badval'"));

        let invisibles = "a\u{00AD}\u{2028}\u{2029}\u{3164}\u{FFA0}\u{180E}b";
        let Err(core_err) = RuntimeBackend::parse(invisibles) else {
            panic!("expected unknown core backend error");
        };
        let Err(gui_err) = GuiBackend::parse(invisibles) else {
            panic!("expected unknown gui backend error");
        };
        for rendered in [core_err.to_string(), gui_err.to_string()] {
            for bad in [
                '\u{00AD}', '\u{2028}', '\u{2029}', '\u{3164}', '\u{FFA0}', '\u{180E}',
            ] {
                assert!(
                    !rendered.contains(bad),
                    "expected U+{:04X} stripped from {rendered:?}",
                    bad as u32
                );
            }
            assert!(rendered.contains("'ab'"), "expected 'ab' in {rendered:?}");
        }

        let extended = format!(
            "{}a\u{206A}\u{FE00}\u{FE0F}\u{FFF9}\u{E0100}b",
            "\u{206A}".repeat(3_000)
        );
        for rendered in [
            RuntimeBackend::parse(&extended)
                .err()
                .map(|e| e.to_string())
                .unwrap_or_default(),
            GuiBackend::parse(&extended)
                .err()
                .map(|e| e.to_string())
                .unwrap_or_default(),
        ] {
            for bad in ['\u{206A}', '\u{FE00}', '\u{FE0F}', '\u{FFF9}', '\u{E0100}'] {
                assert!(
                    !rendered.contains(bad),
                    "expected U+{:04X} stripped from {rendered:?}",
                    bad as u32
                );
            }
            assert!(rendered.len() < 160);
        }
    }

    #[test]
    fn m39_unknown_backend_strips_csi_and_redacts_k_inv_12_bypasses() {
        for (case, raw, leaks) in [
            ("bare ESC ghp", "gh\x1bp_m39rbesc", &["m39rbesc"][..]),
            ("bare CSI ghp", "gh\x1b[p_m39rbcsi", &["m39rbcsi"][..]),
            ("C1 CSI ghp", "gh\u{009B}p_m39rbc1", &["m39rbc1"][..]),
            (
                "CSI hyphen sk-ant",
                "sk\x1b[-ant-m39rbant",
                &["m39rbant"][..],
            ),
            (
                "CSI colon SRX-SECRET",
                "SRX-SECRET\x1b[:m39rbcol",
                &["m39rbcol"][..],
            ),
            (
                "CSI PEM",
                "\x1b[-----BEGIN PRIVATE KEY-----\nMIIE_m39rbpem\n-----END PRIVATE KEY-----",
                &["MIIE_m39rbpem", "PRIVATE KEY"][..],
            ),
            (
                "inner semicolon CSI ghp",
                "ghp_abcd\x1b[31;1mm39rbsemi",
                &["m39rbsemi"][..],
            ),
            (
                "unterminated CSI prefix",
                "\x1b[31;ghp_m39rbtail",
                &["m39rbtail"][..],
            ),
            (
                "URL userinfo",
                "https://alice:m39rbpass@example.test/api",
                &["m39rbpass"][..],
            ),
        ] {
            for rendered in [
                RuntimeBackend::parse(raw)
                    .err()
                    .map(|e| e.to_string())
                    .unwrap_or_default(),
                GuiBackend::parse(raw)
                    .err()
                    .map(|e| e.to_string())
                    .unwrap_or_default(),
            ] {
                assert!(
                    !rendered.contains('\x1b'),
                    "{case}: leaked ESC in {rendered:?}"
                );
                assert!(
                    !rendered.contains("[31m"),
                    "{case}: leaked [31m in {rendered:?}"
                );
                for leak in leaks {
                    assert!(
                        !rendered.contains(leak),
                        "{case}: leaked {leak:?} in {rendered:?}"
                    );
                }
                assert!(
                    rendered.contains("[REDACTED:secret]"),
                    "{case}: missing redaction marker in {rendered:?}"
                );
            }
        }
    }
}
