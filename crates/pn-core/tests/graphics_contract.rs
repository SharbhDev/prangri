//! Tier-1 CPU `two-halves` contract tests for `Gfx-M1` graphics policy and fault pinning.

use pn_core::graphics::{
    BackdropLeaf, BackdropLeafError, CONTENT_OPACITY_HARD_FLOOR_BPS, CONTENT_OPACITY_SNAP_BPS,
    ClampReason, GraphicsConfig, HdrPolicyMode, OPAQUE_BPS, PresentationRegime, SurfaceBackdropCap,
    resolve_effective_graphics,
};
use pn_core::{Bps, GpuBackend, RingTelemetrySink, UiTelemetryEvent, UiTelemetrySink};

#[test]
fn unopted_content_below_9200_snaps_opaque() {
    let req = GraphicsConfig {
        chrome_opacity: Bps::new(8_500),
        content_opacity: Bps::new(8_000),
        low_contrast_opt_in: false,
        hdr_policy: HdrPolicyMode::Off,
        animated_shaders_opt_in: false,
    };
    let state = resolve_effective_graphics(
        req,
        SurfaceBackdropCap::MacVibrancy,
        60,
        false,
        false,
        false,
        None,
    );
    assert_eq!(state.content_opacity, Bps::new(OPAQUE_BPS));
    assert_eq!(state.clamp_reason, ClampReason::LinearLightContrastFloor);
    assert!(!state.contrast_warning);
    assert_eq!(state.regime, PresentationRegime::WindowedBackdrop);
    assert_eq!(state.chrome_opacity, Bps::new(8_500));

    // Boundary check: 9_200 bps stays intact without a warning.
    let boundary = resolve_effective_graphics(
        GraphicsConfig {
            content_opacity: Bps::new(CONTENT_OPACITY_SNAP_BPS),
            ..req
        },
        SurfaceBackdropCap::MacVibrancy,
        60,
        false,
        false,
        false,
        None,
    );
    assert_eq!(boundary.content_opacity, Bps::new(CONTENT_OPACITY_SNAP_BPS));
    assert_eq!(boundary.clamp_reason, ClampReason::None);
    assert!(!boundary.contrast_warning);
}

#[test]
fn opt_in_clamps_to_5000_hard_floor() {
    let req = GraphicsConfig {
        chrome_opacity: Bps::new(8_500),
        content_opacity: Bps::new(3_000),
        low_contrast_opt_in: true,
        hdr_policy: HdrPolicyMode::Off,
        animated_shaders_opt_in: false,
    };
    let clamped = resolve_effective_graphics(
        req,
        SurfaceBackdropCap::WinMica,
        60,
        false,
        false,
        false,
        None,
    );
    assert_eq!(
        clamped.content_opacity,
        Bps::new(CONTENT_OPACITY_HARD_FLOOR_BPS)
    );
    assert_eq!(clamped.clamp_reason, ClampReason::OptInHardFloor);
    assert!(clamped.contrast_warning);
    assert_eq!(clamped.regime, PresentationRegime::WindowedBackdrop);

    // Valid opted-in translucency between 5_000 and 9_199 stays warned without clamping.
    let warned = resolve_effective_graphics(
        GraphicsConfig {
            content_opacity: Bps::new(8_000),
            ..req
        },
        SurfaceBackdropCap::WinAcrylic,
        120,
        false,
        false,
        false,
        None,
    );
    assert_eq!(warned.content_opacity, Bps::new(8_000));
    assert_eq!(warned.clamp_reason, ClampReason::None);
    assert!(warned.contrast_warning);

    // Threshold boundaries: 4_999 clamps, 5_000 passes warned, 9_199 snaps unopted / warns opted.
    let at_4999 = resolve_effective_graphics(
        GraphicsConfig {
            content_opacity: Bps::new(4_999),
            ..req
        },
        SurfaceBackdropCap::MacVibrancy,
        60,
        false,
        false,
        false,
        None,
    );
    assert_eq!(
        at_4999.content_opacity,
        Bps::new(CONTENT_OPACITY_HARD_FLOOR_BPS)
    );
    assert_eq!(at_4999.clamp_reason, ClampReason::OptInHardFloor);
    assert!(at_4999.contrast_warning);

    let at_5000 = resolve_effective_graphics(
        GraphicsConfig {
            content_opacity: Bps::new(5_000),
            ..req
        },
        SurfaceBackdropCap::MacVibrancy,
        60,
        false,
        false,
        false,
        None,
    );
    assert_eq!(at_5000.content_opacity, Bps::new(5_000));
    assert_eq!(at_5000.clamp_reason, ClampReason::None);
    assert!(at_5000.contrast_warning);

    let at_9199_unopted = resolve_effective_graphics(
        GraphicsConfig {
            content_opacity: Bps::new(9_199),
            low_contrast_opt_in: false,
            ..req
        },
        SurfaceBackdropCap::MacVibrancy,
        60,
        false,
        false,
        false,
        None,
    );
    assert_eq!(at_9199_unopted.content_opacity, Bps::OPAQUE);
    assert_eq!(
        at_9199_unopted.clamp_reason,
        ClampReason::LinearLightContrastFloor
    );
    assert!(!at_9199_unopted.contrast_warning);

    let at_9199_opted = resolve_effective_graphics(
        GraphicsConfig {
            content_opacity: Bps::new(9_199),
            low_contrast_opt_in: true,
            ..req
        },
        SurfaceBackdropCap::MacVibrancy,
        60,
        false,
        false,
        false,
        None,
    );
    assert_eq!(at_9199_opted.content_opacity, Bps::new(9_199));
    assert_eq!(at_9199_opted.clamp_reason, ClampReason::None);
    assert!(at_9199_opted.contrast_warning);
}

#[test]
fn locks_override_opt_in() {
    let req = GraphicsConfig {
        chrome_opacity: Bps::new(7_000),
        content_opacity: Bps::new(6_000),
        low_contrast_opt_in: true,
        hdr_policy: HdrPolicyMode::Auto,
        animated_shaders_opt_in: true,
    };

    let hc = resolve_effective_graphics(
        req,
        SurfaceBackdropCap::MacVibrancy,
        60,
        false,
        true,
        false,
        None,
    );
    assert_eq!(hc.chrome_opacity, Bps::OPAQUE);
    assert_eq!(hc.content_opacity, Bps::OPAQUE);
    assert_eq!(hc.clamp_reason, ClampReason::HighContrastTheme);
    assert_eq!(hc.regime, PresentationRegime::DirectScanout);
    assert!(!hc.contrast_warning);

    let oled = resolve_effective_graphics(
        req,
        SurfaceBackdropCap::MacVibrancy,
        60,
        false,
        false,
        true,
        None,
    );
    assert_eq!(oled.chrome_opacity, Bps::OPAQUE);
    assert_eq!(oled.content_opacity, Bps::OPAQUE);
    assert_eq!(oled.clamp_reason, ClampReason::TrueBlackOled);
    assert_eq!(oled.regime, PresentationRegime::DirectScanout);
    assert!(!oled.contrast_warning);

    let host_opaque = resolve_effective_graphics(
        req,
        SurfaceBackdropCap::WaylandVerifiedBlur,
        60,
        false,
        false,
        false,
        Some(Bps::OPAQUE),
    );
    assert_eq!(host_opaque.chrome_opacity, Bps::OPAQUE);
    assert_eq!(host_opaque.content_opacity, Bps::OPAQUE);
    assert_eq!(host_opaque.clamp_reason, ClampReason::HostPolicyCeiling);
    assert_eq!(host_opaque.regime, PresentationRegime::DirectScanout);
    assert!(!host_opaque.contrast_warning);

    // Partial host ceiling clamps chrome up and still disables low-contrast opt-in.
    let host_partial = resolve_effective_graphics(
        req,
        SurfaceBackdropCap::WaylandVerifiedBlur,
        60,
        false,
        false,
        false,
        Some(Bps::new(8_000)),
    );
    assert_eq!(host_partial.chrome_opacity, Bps::new(8_000));
    assert_eq!(host_partial.content_opacity, Bps::OPAQUE);
    assert_eq!(host_partial.clamp_reason, ClampReason::HostPolicyCeiling);
    assert!(!host_partial.contrast_warning);

    // Host ceiling above both requested values still reports HostPolicyCeiling when opt-in snaps.
    let host_disables_opt_in = resolve_effective_graphics(
        GraphicsConfig {
            chrome_opacity: Bps::new(8_500),
            content_opacity: Bps::new(8_500),
            low_contrast_opt_in: true,
            ..req
        },
        SurfaceBackdropCap::WaylandVerifiedBlur,
        60,
        false,
        false,
        false,
        Some(Bps::new(8_000)),
    );
    assert_eq!(host_disables_opt_in.chrome_opacity, Bps::new(8_500));
    assert_eq!(host_disables_opt_in.content_opacity, Bps::OPAQUE);
    assert_eq!(
        host_disables_opt_in.clamp_reason,
        ClampReason::HostPolicyCeiling
    );
    assert!(!host_disables_opt_in.contrast_warning);
}

#[test]
fn high_refresh_and_x11_force_direct_scanout() {
    let req = GraphicsConfig {
        chrome_opacity: Bps::new(8_500),
        content_opacity: Bps::OPAQUE,
        low_contrast_opt_in: false,
        hdr_policy: HdrPolicyMode::Off,
        animated_shaders_opt_in: false,
    };

    let high_hz = resolve_effective_graphics(
        req,
        SurfaceBackdropCap::MacVibrancy,
        240,
        false,
        false,
        false,
        None,
    );
    assert_eq!(high_hz.regime, PresentationRegime::DirectScanout);
    assert_eq!(high_hz.chrome_opacity, Bps::OPAQUE);
    assert_eq!(high_hz.content_opacity, Bps::OPAQUE);
    assert_eq!(high_hz.clamp_reason, ClampReason::HighRefreshDirectScanout);

    let x11 = resolve_effective_graphics(
        req,
        SurfaceBackdropCap::OpaqueOnly,
        60,
        false,
        false,
        false,
        None,
    );
    assert_eq!(x11.regime, PresentationRegime::DirectScanout);
    assert_eq!(x11.chrome_opacity, Bps::OPAQUE);
    assert_eq!(x11.content_opacity, Bps::OPAQUE);
    assert_eq!(x11.clamp_reason, ClampReason::UnsupportedCompositor);

    let fullscreen = resolve_effective_graphics(
        GraphicsConfig {
            content_opacity: Bps::new(8_000),
            low_contrast_opt_in: true,
            ..req
        },
        SurfaceBackdropCap::MacVibrancy,
        144,
        true,
        false,
        false,
        None,
    );
    assert_eq!(fullscreen.regime, PresentationRegime::DirectScanout);
    assert_eq!(fullscreen.chrome_opacity, Bps::OPAQUE);
    assert_eq!(fullscreen.content_opacity, Bps::OPAQUE);
    assert_eq!(
        fullscreen.clamp_reason,
        ClampReason::HighRefreshDirectScanout
    );
    assert!(!fullscreen.contrast_warning);

    let refresh_145 = resolve_effective_graphics(
        req,
        SurfaceBackdropCap::MacVibrancy,
        145,
        false,
        false,
        false,
        None,
    );
    assert_eq!(refresh_145.regime, PresentationRegime::DirectScanout);
    assert_eq!(refresh_145.chrome_opacity, Bps::OPAQUE);
    assert_eq!(refresh_145.content_opacity, Bps::OPAQUE);
    assert_eq!(
        refresh_145.clamp_reason,
        ClampReason::HighRefreshDirectScanout
    );

    // Opaque chrome enters DirectScanout and forces content opaque too.
    let opaque_chrome = resolve_effective_graphics(
        GraphicsConfig {
            chrome_opacity: Bps::OPAQUE,
            content_opacity: Bps::new(8_000),
            low_contrast_opt_in: true,
            ..req
        },
        SurfaceBackdropCap::MacVibrancy,
        60,
        false,
        false,
        false,
        None,
    );
    assert_eq!(opaque_chrome.regime, PresentationRegime::DirectScanout);
    assert_eq!(opaque_chrome.content_opacity, Bps::OPAQUE);
    assert_eq!(
        opaque_chrome.clamp_reason,
        ClampReason::HighRefreshDirectScanout
    );
    assert!(!opaque_chrome.contrast_warning);

    let windowed = resolve_effective_graphics(
        req,
        SurfaceBackdropCap::MacVibrancy,
        144,
        false,
        false,
        false,
        None,
    );
    assert_eq!(windowed.regime, PresentationRegime::WindowedBackdrop);
    assert_eq!(windowed.clamp_reason, ClampReason::None);

    let opaque_default = resolve_effective_graphics(
        GraphicsConfig::default(),
        SurfaceBackdropCap::MacVibrancy,
        60,
        false,
        false,
        false,
        None,
    );
    assert_eq!(opaque_default.regime, PresentationRegime::DirectScanout);
    assert_eq!(opaque_default.clamp_reason, ClampReason::None);
}

#[test]
fn ring_sink_preserves_pinned_fault() {
    let mut sink = RingTelemetrySink::new(512);
    // Emit non-fault ClampReason::None and benign LinearLightContrastFloor clamps first;
    // neither may occupy pinned_fault ahead of a real fault.
    sink.record(UiTelemetryEvent {
        backend: GpuBackend::Vulkan,
        adapter_name: "ok".to_owned(),
        is_software_fallback: false,
        device_lost_events: 0,
        web_gpu_fallback_reason: None,
        frame_p99_us: 1_000,
        untouched_pane_repaints: 0,
        timestamp_ms: 1,
        is_startup: false,
        note: "nominal".to_owned(),
        backdrop_cap: Some(SurfaceBackdropCap::MacVibrancy),
        presentation_regime: Some(PresentationRegime::WindowedBackdrop),
        graphics_clamp_reason: Some(ClampReason::None),
    });
    sink.record(UiTelemetryEvent {
        backend: GpuBackend::Metal,
        adapter_name: "contrast-clamp".to_owned(),
        is_software_fallback: false,
        device_lost_events: 0,
        web_gpu_fallback_reason: None,
        frame_p99_us: 500,
        untouched_pane_repaints: 0,
        timestamp_ms: 2,
        is_startup: false,
        note: "snapped content opacity".to_owned(),
        backdrop_cap: Some(SurfaceBackdropCap::MacVibrancy),
        presentation_regime: Some(PresentationRegime::WindowedBackdrop),
        graphics_clamp_reason: Some(ClampReason::LinearLightContrastFloor),
    });
    assert!(sink.pinned_fault().is_none());

    // First real fault event must stay pinned even after 128 rotating events.
    sink.record(UiTelemetryEvent {
        backend: GpuBackend::Cpu,
        adapter_name: "x11-probe".to_owned(),
        is_software_fallback: false,
        device_lost_events: 0,
        web_gpu_fallback_reason: None,
        frame_p99_us: 0,
        untouched_pane_repaints: 0,
        timestamp_ms: 10,
        is_startup: false,
        note: "backdrop probe failed".to_owned(),
        backdrop_cap: Some(SurfaceBackdropCap::OpaqueOnly),
        presentation_regime: Some(PresentationRegime::DirectScanout),
        graphics_clamp_reason: Some(ClampReason::UnsupportedCompositor),
    });
    for i in 0u64..128 {
        sink.record(UiTelemetryEvent {
            backend: GpuBackend::Metal,
            adapter_name: format!("adapter-{i}"),
            is_software_fallback: false,
            device_lost_events: 0,
            web_gpu_fallback_reason: None,
            frame_p99_us: 500,
            untouched_pane_repaints: 0,
            timestamp_ms: 20 + i,
            is_startup: false,
            note: "rotating telemetry entry".to_owned(),
            backdrop_cap: None,
            presentation_regime: None,
            graphics_clamp_reason: None,
        });
    }
    let Some(fault) = sink.pinned_fault() else {
        panic!("expected pinned fault event");
    };
    assert_eq!(fault.timestamp_ms, 10);
    assert_eq!(
        fault.graphics_clamp_reason,
        Some(ClampReason::UnsupportedCompositor)
    );
    assert_eq!(fault.backdrop_cap, Some(SurfaceBackdropCap::OpaqueOnly));
    assert_eq!(
        fault.presentation_regime,
        Some(PresentationRegime::DirectScanout)
    );

    // Benign contrast clamp does not block a later device_lost_events > 0 fault.
    let mut dev_lost_sink = RingTelemetrySink::new(512);
    dev_lost_sink.record(UiTelemetryEvent {
        backend: GpuBackend::Metal,
        adapter_name: "contrast-clamp".to_owned(),
        is_software_fallback: false,
        device_lost_events: 0,
        web_gpu_fallback_reason: None,
        frame_p99_us: 500,
        untouched_pane_repaints: 0,
        timestamp_ms: 5,
        is_startup: false,
        note: "snapped content opacity".to_owned(),
        backdrop_cap: Some(SurfaceBackdropCap::MacVibrancy),
        presentation_regime: Some(PresentationRegime::WindowedBackdrop),
        graphics_clamp_reason: Some(ClampReason::LinearLightContrastFloor),
    });
    dev_lost_sink.record(UiTelemetryEvent {
        backend: GpuBackend::Vulkan,
        adapter_name: "vk".to_owned(),
        is_software_fallback: false,
        device_lost_events: 1,
        web_gpu_fallback_reason: None,
        frame_p99_us: 0,
        untouched_pane_repaints: 0,
        timestamp_ms: 42,
        is_startup: false,
        note: "device reset".to_owned(),
        backdrop_cap: None,
        presentation_regime: None,
        graphics_clamp_reason: None,
    });
    assert_eq!(
        dev_lost_sink.pinned_fault().map(|e| e.timestamp_ms),
        Some(42)
    );

    // Software fallback containing mixed-case "FAULT" also pins when no prior fault exists.
    let mut sw_sink = RingTelemetrySink::new(512);
    sw_sink.record(UiTelemetryEvent {
        backend: GpuBackend::VulkanLavapipe,
        adapter_name: "llvmpipe".to_owned(),
        is_software_fallback: true,
        device_lost_events: 0,
        web_gpu_fallback_reason: None,
        frame_p99_us: 0,
        untouched_pane_repaints: 0,
        timestamp_ms: 99,
        is_startup: false,
        note: "shader FAULT fallback".to_owned(),
        backdrop_cap: None,
        presentation_regime: None,
        graphics_clamp_reason: None,
    });
    assert_eq!(sw_sink.pinned_fault().map(|e| e.timestamp_ms), Some(99));

    // Confirm BackdropLeaf trait object safety and error formatting.
    struct FailingLeaf;
    impl BackdropLeaf for FailingLeaf {
        fn probe_capability(&self) -> Result<SurfaceBackdropCap, BackdropLeafError> {
            Err(BackdropLeafError::ProbeFailed(7))
        }
        fn apply_regime(
            &mut self,
            _regime: PresentationRegime,
            _cap: SurfaceBackdropCap,
        ) -> Result<(), BackdropLeafError> {
            Err(BackdropLeafError::UnsupportedPlatform)
        }
    }
    let mut leaf = FailingLeaf;
    assert!(
        leaf.probe_capability()
            .is_err_and(|e| e.to_string().contains("7"))
    );
    assert_eq!(
        leaf.apply_regime(
            PresentationRegime::DirectScanout,
            SurfaceBackdropCap::OpaqueOnly
        ),
        Err(BackdropLeafError::UnsupportedPlatform)
    );
}
