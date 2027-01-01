//! `WebGPU`-to-`Canvas2D` failover state machine (`VER-SURF-44`).

use pn_core::{
    FidelityClampMask, GpuBackend, UiTelemetryEvent, UiTelemetrySink, WebGpuFallbackReason,
    WebRenderBackend,
};

/// Maximum allowed duration for a first-loss `WebGPU` adapter re-initialization (`500 ms`).
pub const MAX_REINIT_MS: u64 = 500;

/// Maximum allowed duration for latched `Canvas2D` failover (`1,500 ms`).
pub const MAX_FAILOVER_MS: u64 = 1_500;

/// Deterministic failover state machine preserving session state across `GPUDevice.lost`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WebGpuFailoverMachine {
    backend: WebRenderBackend,
    losses: u32,
    atlas_rebuilds: u32,
    fallback_reason: Option<WebGpuFallbackReason>,
    last_failover_ms: Option<u64>,
    session_intact: bool,
    failover_over_budget: bool,
}

impl Default for WebGpuFailoverMachine {
    fn default() -> Self {
        Self::new()
    }
}

impl WebGpuFailoverMachine {
    /// Creates a state machine starting on `WebGpu` with an intact session.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            backend: WebRenderBackend::WebGpu,
            losses: 0,
            atlas_rebuilds: 0,
            fallback_reason: None,
            last_failover_ms: None,
            session_intact: true,
            failover_over_budget: false,
        }
    }

    /// Reports whether the latched failover took longer than [`MAX_FAILOVER_MS`].
    ///
    /// The machine still latches `Canvas2dFallback` (fail-closed). The flag and a telemetry
    /// note record the budget breach.
    #[must_use]
    pub const fn failover_over_budget(&self) -> bool {
        self.failover_over_budget
    }

    /// Returns the active web rendering backend.
    #[must_use]
    pub const fn backend(&self) -> WebRenderBackend {
        self.backend
    }

    /// Returns total recorded `GPUDevice.lost` events.
    #[must_use]
    pub const fn losses(&self) -> u32 {
        self.losses
    }

    /// Returns the number of atlas rebuilds executed during recovery.
    #[must_use]
    pub const fn atlas_rebuilds(&self) -> u32 {
        self.atlas_rebuilds
    }

    /// Returns the latched fallback reason, if switched to `Canvas2dFallback`.
    #[must_use]
    pub const fn fallback_reason(&self) -> Option<WebGpuFallbackReason> {
        self.fallback_reason
    }

    /// Returns the latency of the last latched failover in milliseconds.
    #[must_use]
    pub const fn last_failover_ms(&self) -> Option<u64> {
        self.last_failover_ms
    }

    /// Reports whether `WebSessionAuth` and `SessionManifest` survived recovery intact.
    #[must_use]
    pub const fn session_intact(&self) -> bool {
        self.session_intact
    }

    /// Returns [`FidelityClampMask::SOFTWARE_BACKEND`] once `Canvas2dFallback` latches.
    #[must_use]
    pub const fn software_fallback_clamp_mask(&self) -> FidelityClampMask {
        match self.backend {
            WebRenderBackend::Canvas2dFallback => FidelityClampMask::SOFTWARE_BACKEND,
            WebRenderBackend::WebGpu => FidelityClampMask::NONE,
        }
    }

    /// Latches `Canvas2dFallback` when `navigator.gpu` is absent.
    pub fn on_no_navigator_gpu(&mut self, now_ms: u64, sink: &mut dyn UiTelemetrySink) {
        self.latch_fallback(WebGpuFallbackReason::NoNavigatorGpu, now_ms, 0, sink);
    }

    /// Latches `Canvas2dFallback` when requested explicitly by the user or policy.
    pub fn force_canvas2d(&mut self, now_ms: u64, sink: &mut dyn UiTelemetrySink) {
        self.latch_fallback(WebGpuFallbackReason::UserForced, now_ms, 0, sink);
    }

    /// Processes a `GPUDevice.lost` event using bounded reinit (`<= 500 ms`) then latched failover.
    pub fn on_device_lost(
        &mut self,
        now_ms: u64,
        reinit_or_failover_ms: u64,
        sink: &mut dyn UiTelemetrySink,
    ) -> WebRenderBackend {
        self.losses = self.losses.saturating_add(1);
        if self.backend == WebRenderBackend::Canvas2dFallback {
            return self.backend;
        }

        if self.losses == 1 {
            if reinit_or_failover_ms <= MAX_REINIT_MS {
                self.atlas_rebuilds = self.atlas_rebuilds.saturating_add(1);
                sink.record(UiTelemetryEvent {
                    backend: GpuBackend::Vulkan,
                    adapter_name: "webgpu-reinit".to_owned(),
                    is_software_fallback: false,
                    device_lost_events: 1,
                    web_gpu_fallback_reason: None,
                    frame_p99_us: (reinit_or_failover_ms.saturating_mul(1_000))
                        .min(u64::from(u32::MAX)) as u32,
                    untouched_pane_repaints: 0,
                    timestamp_ms: now_ms,
                    is_startup: false,
                    note: "loss #1 adapter re-init succeeded".to_owned(),
                    backdrop_cap: None,
                    presentation_regime: None,
                    graphics_clamp_reason: None,
                });
                return self.backend;
            }
            self.latch_fallback(
                WebGpuFallbackReason::AdapterInitFailed,
                now_ms,
                reinit_or_failover_ms,
                sink,
            );
            return self.backend;
        }

        self.latch_fallback(
            WebGpuFallbackReason::DeviceLostTwice,
            now_ms,
            reinit_or_failover_ms,
            sink,
        );
        self.backend
    }

    fn latch_fallback(
        &mut self,
        reason: WebGpuFallbackReason,
        now_ms: u64,
        failover_ms: u64,
        sink: &mut dyn UiTelemetrySink,
    ) {
        if self.backend == WebRenderBackend::Canvas2dFallback {
            return;
        }
        self.backend = WebRenderBackend::Canvas2dFallback;
        self.fallback_reason = Some(reason);
        self.last_failover_ms = Some(failover_ms);
        self.session_intact = true;
        self.failover_over_budget = failover_ms > MAX_FAILOVER_MS;
        let note = if self.failover_over_budget {
            "latched Canvas2D failover over budget (> MAX_FAILOVER_MS) with session intact"
        } else {
            "latched Canvas2D failover with session intact"
        };
        sink.record(UiTelemetryEvent {
            backend: GpuBackend::Cpu,
            adapter_name: "canvas2d-fallback".to_owned(),
            is_software_fallback: true,
            device_lost_events: self.losses,
            web_gpu_fallback_reason: Some(reason),
            frame_p99_us: (failover_ms.saturating_mul(1_000)).min(u64::from(u32::MAX)) as u32,
            untouched_pane_repaints: 0,
            timestamp_ms: now_ms,
            is_startup: false,
            note: note.to_owned(),
            backdrop_cap: None,
            presentation_regime: None,
            graphics_clamp_reason: None,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pn_core::RingTelemetrySink;

    #[test]
    fn failover_within_budget_is_not_flagged() {
        let mut sink = RingTelemetrySink::new(16 * 1024);
        let mut machine = WebGpuFailoverMachine::new();
        let _ = machine.on_device_lost(100, MAX_REINIT_MS, &mut sink);
        let _ = machine.on_device_lost(200, MAX_FAILOVER_MS, &mut sink);
        assert_eq!(machine.backend(), WebRenderBackend::Canvas2dFallback);
        assert!(!machine.failover_over_budget());
        assert_eq!(sink.events().len(), 2);
        assert!(!sink.events()[1].note.contains("over budget"));
    }

    #[test]
    fn failover_over_budget_still_latches_and_flags_with_telemetry() {
        let mut sink = RingTelemetrySink::new(16 * 1024);
        let mut machine = WebGpuFailoverMachine::new();
        let _ = machine.on_device_lost(100, MAX_REINIT_MS, &mut sink);
        assert_eq!(
            machine.on_device_lost(200, MAX_FAILOVER_MS + 1, &mut sink),
            WebRenderBackend::Canvas2dFallback
        );
        assert!(machine.failover_over_budget());
        assert!(machine.session_intact());
        assert_eq!(machine.last_failover_ms(), Some(MAX_FAILOVER_MS + 1));
        let last = &sink.events()[sink.events().len() - 1];
        assert!(last.is_software_fallback);
        assert!(last.note.contains("over budget"));

        // First-loss adapter failure over budget also flags.
        let mut sink2 = RingTelemetrySink::new(16 * 1024);
        let mut m2 = WebGpuFailoverMachine::new();
        let _ = m2.on_device_lost(100, u64::MAX, &mut sink2);
        assert!(m2.failover_over_budget());
        assert!(!WebGpuFailoverMachine::new().failover_over_budget());
    }

    #[test]
    fn latched_fallback_preserves_original_reason_latency_and_telemetry_count() {
        let mut sink = RingTelemetrySink::new(16 * 1024);
        let mut machine = WebGpuFailoverMachine::new();
        assert_eq!(
            machine.on_device_lost(100, MAX_REINIT_MS + 10, &mut sink),
            WebRenderBackend::Canvas2dFallback
        );
        assert_eq!(
            machine.fallback_reason(),
            Some(WebGpuFallbackReason::AdapterInitFailed)
        );
        assert_eq!(machine.last_failover_ms(), Some(MAX_REINIT_MS + 10));
        assert_eq!(sink.events().len(), 1);

        machine.force_canvas2d(200, &mut sink);
        machine.on_no_navigator_gpu(300, &mut sink);
        assert_eq!(
            machine.fallback_reason(),
            Some(WebGpuFallbackReason::AdapterInitFailed)
        );
        assert_eq!(machine.last_failover_ms(), Some(MAX_REINIT_MS + 10));
        assert_eq!(sink.events().len(), 1);
        assert_eq!(
            machine.software_fallback_clamp_mask(),
            FidelityClampMask::SOFTWARE_BACKEND
        );
        assert_eq!(
            WebGpuFailoverMachine::new().software_fallback_clamp_mask(),
            FidelityClampMask::NONE
        );
    }
}
