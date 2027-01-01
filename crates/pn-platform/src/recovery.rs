//! CUJ 2 GPU reset recovery controller (`3`-in-`60 s` threshold and safe fallbacks).

use pn_core::{FidelityClampMask, GpuBackend, UiTelemetryEvent, UiTelemetrySink};

/// Reset count inside [`GPU_RESET_WINDOW_MS`] that triggers fallback.
pub const GPU_RESET_LIMIT: usize = 3;

/// Sliding window for repeated GPU `device_lost_events` (`60 s`).
pub const GPU_RESET_WINDOW_MS: u64 = 60_000;

/// Hard upper bound on retained reset timestamps in one sliding window.
pub const MAX_TRACKED_GPU_RESETS: usize = 1_024;

const MAX_SESSION_ID_LEN: usize = 128;

fn is_windows_reserved_stem(raw: &str) -> bool {
    let stem = raw.split('.').next().unwrap_or(raw);
    let lower = stem.to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "con"
            | "prn"
            | "aux"
            | "nul"
            | "conin$"
            | "conout$"
            | "com0"
            | "com1"
            | "com2"
            | "com3"
            | "com4"
            | "com5"
            | "com6"
            | "com7"
            | "com8"
            | "com9"
            | "lpt0"
            | "lpt1"
            | "lpt2"
            | "lpt3"
            | "lpt4"
            | "lpt5"
            | "lpt6"
            | "lpt7"
            | "lpt8"
            | "lpt9"
    )
}

fn sanitize_session_id(raw: &str) -> String {
    let valid = !raw.is_empty()
        && raw.len() <= MAX_SESSION_ID_LEN
        && !raw.starts_with('-')
        && !raw.starts_with('.')
        && !raw.ends_with('.')
        && !raw.contains("..")
        && !is_windows_reserved_stem(raw)
        && raw
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
    if valid {
        raw.to_owned()
    } else {
        "unknown".to_owned()
    }
}

/// Observed host capabilities when handling repeated GPU resets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HostCapabilities {
    pub has_display: bool,
    pub has_tty: bool,
    pub software_fallback_ok: bool,
    pub is_windows: bool,
}

/// Safe recovery outcome selected without dropping `srxd`/`srx-pty` sessions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecoveryOutcome {
    ContinueHardware,
    SwitchSoftware(GpuBackend),
    LaunchTui { attach_cmd: String },
    ExitNonZeroWithAttachLog { exit_code: i32, attach_cmd: String },
    ShowCrashSafeDialog { attach_cmd: String },
}

/// Tracks sliding-window GPU resets, WAL draft flushes, and fallback outcomes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GpuRecoveryController {
    session_id: String,
    reset_timestamps_ms: Vec<u64>,
    wal_flushes: u64,
    active_backend: GpuBackend,
}

impl GpuRecoveryController {
    /// Creates a recovery controller bound to `session_id` and `initial_backend`.
    #[must_use]
    pub fn new(session_id: impl Into<String>, initial_backend: GpuBackend) -> Self {
        let raw_id = session_id.into();
        Self {
            session_id: sanitize_session_id(&raw_id),
            reset_timestamps_ms: Vec::new(),
            wal_flushes: 0,
            active_backend: initial_backend,
        }
    }

    /// Returns total WAL flushes performed before recovery transitions.
    #[must_use]
    pub const fn wal_flushes(&self) -> u64 {
        self.wal_flushes
    }

    /// Returns the currently active graphics backend.
    #[must_use]
    pub const fn active_backend(&self) -> GpuBackend {
        self.active_backend
    }

    /// Returns [`FidelityClampMask::SOFTWARE_BACKEND`] when recovery selects a software backend.
    #[must_use]
    pub const fn software_fallback_clamp_mask(&self) -> FidelityClampMask {
        match self.active_backend {
            GpuBackend::VulkanLavapipe | GpuBackend::Warp | GpuBackend::Cpu => {
                FidelityClampMask::SOFTWARE_BACKEND
            }
            GpuBackend::Metal | GpuBackend::Vulkan | GpuBackend::DirectX => FidelityClampMask::NONE,
        }
    }

    /// Returns reset count retained in the active `60 s` window.
    #[must_use]
    pub fn recent_reset_count(&self) -> usize {
        self.reset_timestamps_ms.len()
    }

    /// Handles a GPU `device_lost` event, flushes drafts to WAL, and selects a CUJ 2 outcome.
    pub fn on_device_lost(
        &mut self,
        now_ms: u64,
        caps: HostCapabilities,
        sink: &mut dyn UiTelemetrySink,
    ) -> RecoveryOutcome {
        self.wal_flushes = self.wal_flushes.saturating_add(1);
        let cutoff = now_ms.saturating_sub(GPU_RESET_WINDOW_MS);
        self.reset_timestamps_ms
            .retain(|&ts| ts >= cutoff && ts <= now_ms);
        if self.reset_timestamps_ms.len() >= MAX_TRACKED_GPU_RESETS {
            let overflow = self
                .reset_timestamps_ms
                .len()
                .saturating_sub(MAX_TRACKED_GPU_RESETS - 1);
            self.reset_timestamps_ms.drain(..overflow);
        }
        self.reset_timestamps_ms.push(now_ms);

        let attach_cmd = format!("srx tui --attach {}", self.session_id);
        let outcome = if self.reset_timestamps_ms.len() < GPU_RESET_LIMIT {
            RecoveryOutcome::ContinueHardware
        } else if caps.has_display && caps.software_fallback_ok {
            let sw = if caps.is_windows {
                GpuBackend::Warp
            } else {
                GpuBackend::VulkanLavapipe
            };
            self.active_backend = sw;
            RecoveryOutcome::SwitchSoftware(sw)
        } else if !caps.has_display && caps.has_tty {
            RecoveryOutcome::LaunchTui { attach_cmd }
        } else if !caps.has_display && !caps.has_tty {
            RecoveryOutcome::ExitNonZeroWithAttachLog {
                exit_code: 75,
                attach_cmd,
            }
        } else {
            RecoveryOutcome::ShowCrashSafeDialog { attach_cmd }
        };

        let is_sw = matches!(
            self.active_backend,
            GpuBackend::VulkanLavapipe | GpuBackend::Warp | GpuBackend::Cpu
        );
        sink.record(UiTelemetryEvent {
            backend: self.active_backend,
            adapter_name: format!("{:?}", self.active_backend),
            is_software_fallback: is_sw,
            device_lost_events: 1,
            web_gpu_fallback_reason: None,
            frame_p99_us: 0,
            untouched_pane_repaints: 0,
            timestamp_ms: now_ms,
            is_startup: false,
            note: format!(
                "gpu_reset window_count={} wal_flushes={}",
                self.reset_timestamps_ms.len(),
                self.wal_flushes
            ),
            backdrop_cap: None,
            presentation_regime: None,
            graphics_clamp_reason: None,
        });

        outcome
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct TestSink(Vec<UiTelemetryEvent>);

    impl UiTelemetrySink for TestSink {
        fn record(&mut self, event: UiTelemetryEvent) {
            self.0.push(event);
        }
    }

    #[test]
    fn session_id_sanitization_blocks_shell_flag_and_bidi_injection() {
        let mut sink = TestSink::default();
        let caps = HostCapabilities {
            has_display: false,
            has_tty: true,
            software_fallback_ok: false,
            is_windows: false,
        };
        let mut ctrl = GpuRecoveryController::new("sess-1; rm -rf /\n\u{202E}", GpuBackend::Vulkan);
        let _ = ctrl.on_device_lost(1_000, caps, &mut sink);
        let _ = ctrl.on_device_lost(2_000, caps, &mut sink);
        assert_eq!(
            ctrl.on_device_lost(3_000, caps, &mut sink),
            RecoveryOutcome::LaunchTui {
                attach_cmd: "srx tui --attach unknown".to_owned()
            }
        );

        let mut flag_ctrl = GpuRecoveryController::new("--exec=evil", GpuBackend::Vulkan);
        let _ = flag_ctrl.on_device_lost(1_000, caps, &mut sink);
        let _ = flag_ctrl.on_device_lost(2_000, caps, &mut sink);
        assert_eq!(
            flag_ctrl.on_device_lost(3_000, caps, &mut sink),
            RecoveryOutcome::LaunchTui {
                attach_cmd: "srx tui --attach unknown".to_owned()
            }
        );
    }

    #[test]
    fn reset_history_stays_bounded_under_storm() {
        let mut sink = TestSink::default();
        let caps = HostCapabilities {
            has_display: true,
            has_tty: true,
            software_fallback_ok: true,
            is_windows: false,
        };
        let mut ctrl = GpuRecoveryController::new("sess-storm", GpuBackend::Vulkan);
        for i in 0..2_000u64 {
            let _ = ctrl.on_device_lost(10_000 + i, caps, &mut sink);
        }
        assert_eq!(ctrl.recent_reset_count(), MAX_TRACKED_GPU_RESETS);
        assert_eq!(
            ctrl.software_fallback_clamp_mask(),
            FidelityClampMask::SOFTWARE_BACKEND
        );
        assert_eq!(
            GpuRecoveryController::new("hw", GpuBackend::Vulkan).software_fallback_clamp_mask(),
            FidelityClampMask::NONE
        );
    }

    #[test]
    fn prunes_future_skewed_timestamps_and_rejects_dot_edge_session_ids() {
        let mut sink = TestSink::default();
        let caps = HostCapabilities {
            has_display: false,
            has_tty: true,
            software_fallback_ok: false,
            is_windows: false,
        };

        let mut skewed = GpuRecoveryController::new(".hidden", GpuBackend::Vulkan);
        assert_eq!(
            skewed.on_device_lost(500_000, caps, &mut sink),
            RecoveryOutcome::ContinueHardware
        );
        // Backward clock jump must prune the future-skewed timestamp rather than keeping it forever.
        assert_eq!(
            skewed.on_device_lost(10_000, caps, &mut sink),
            RecoveryOutcome::ContinueHardware
        );
        assert_eq!(skewed.recent_reset_count(), 1);
        assert_eq!(
            skewed.on_device_lost(20_000, caps, &mut sink),
            RecoveryOutcome::ContinueHardware
        );
        assert_eq!(
            skewed.on_device_lost(30_000, caps, &mut sink),
            RecoveryOutcome::LaunchTui {
                attach_cmd: "srx tui --attach unknown".to_owned()
            }
        );

        let mut trailing_dot = GpuRecoveryController::new("sess.", GpuBackend::Vulkan);
        let _ = trailing_dot.on_device_lost(1_000, caps, &mut sink);
        let _ = trailing_dot.on_device_lost(2_000, caps, &mut sink);
        assert_eq!(
            trailing_dot.on_device_lost(3_000, caps, &mut sink),
            RecoveryOutcome::LaunchTui {
                attach_cmd: "srx tui --attach unknown".to_owned()
            }
        );

        for reserved in ["CON", "nul.log", "COM1", "lpt0.bak", "Aux"] {
            let mut r = GpuRecoveryController::new(reserved, GpuBackend::Vulkan);
            let _ = r.on_device_lost(1_000, caps, &mut sink);
            let _ = r.on_device_lost(2_000, caps, &mut sink);
            assert_eq!(
                r.on_device_lost(3_000, caps, &mut sink),
                RecoveryOutcome::LaunchTui {
                    attach_cmd: "srx tui --attach unknown".to_owned()
                },
                "expected Windows reserved session_id {reserved:?} to fall back to unknown"
            );
        }
    }
}
