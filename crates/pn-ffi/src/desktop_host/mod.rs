//! Opt-in CPU-first concrete `DesktopHost` spike for `pn-ffi --features desktop-host` (`ADR-0013`).
//!
//! Reuses `os_leaf.rs`, `pn-render::SoftwareCompositor`, `FramePacer::next_deadline_us`,
//! `GpuRecoveryController`, `A11yCoalescer`, `RingTelemetrySink`, `KeybindingResolver`,
//! `UiStateStore`, and `SRX_GUI_BACKEND=gpui|srx-sbc|prangri` with zero `unsafe` code.

use core::fmt;

use pn_core::{
    A11yCoalescer, A11yRole, DEFAULT_RING_MAX_BYTES, GpuBackend, Rect, RenderBackend, RenderError,
    RingTelemetrySink, SrxDisplayList,
};
use pn_platform::{
    ClipboardPayload, GpuRecoveryController, HostCapabilities, KeybindingResolver, QuarantineError,
    RecoveryOutcome, SanitizedClipboard, quarantine_clipboard,
};
use pn_render::{CompositorStats, FramePacer, PacingMode, SoftwareCompositor};

use crate::os_leaf::{
    EditableA11yThrottle, MacOsTextInputClient, WaylandTextInputV3, WindowsTsfComposition,
};
use crate::rollback::{GuiBackend, RuntimeBackend, record_backend_provenance};

pub mod a11y_bridge;
pub mod shaper;
pub mod window;

pub use a11y_bridge::{
    MAX_A11Y_LABEL_BYTES, MAX_A11Y_NODES, ROOT_NODE_ID, build_accesskit_tree, map_a11y_role,
};
pub use shaper::{
    MAX_SHAPED_CACHE_ENTRIES, MAX_SHAPED_RUN_BYTES, ShapedRunCache, ShapedRunMetrics,
};

/// Outer-loop `0 Hz` dormancy counters recorded without heap allocations.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DormancyCounters {
    pub sleep_enter_us: u64,
    pub event_loop_wakes: u64,
    pub noop_wakes: u64,
    pub dormant_duration_us: u64,
}

/// Fail-closed error returned by [`DesktopHost`] operations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DesktopHostError {
    /// Target `softbuffer` pixel slice is smaller than `width * height`.
    BufferTooSmall { expected: usize, actual: usize },
    /// Underlying `SoftwareCompositor` rejected the frame.
    Render(RenderError),
    /// Windowing event loop or window creation error.
    Window(String),
    /// `softbuffer` surface creation, resize, or presentation error.
    Surface(String),
}

impl fmt::Display for DesktopHostError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BufferTooSmall { expected, actual } => {
                write!(
                    f,
                    "target buffer length {actual} is smaller than {expected}"
                )
            }
            Self::Render(err) => write!(f, "desktop compositor error: {err}"),
            Self::Window(msg) => write!(f, "desktop window error: {msg}"),
            Self::Surface(msg) => write!(f, "desktop surface error: {msg}"),
        }
    }
}

impl core::error::Error for DesktopHostError {}

/// Single concrete desktop host struct wrapping existing Prangri contracts (`ADR-0013`).
pub struct DesktopHost {
    compositor: SoftwareCompositor,
    clear_argb: u32,
    pacer: FramePacer,
    recovery: GpuRecoveryController,
    a11y_coalescer: A11yCoalescer,
    a11y_throttle: EditableA11yThrottle,
    telemetry: RingTelemetrySink,
    keymap: KeybindingResolver,
    ime_wayland: WaylandTextInputV3,
    ime_tsf: WindowsTsfComposition,
    ime_macos: MacOsTextInputClient,
    shaper: ShapedRunCache,
    dormancy: DormancyCounters,
    in_dormant_sleep: bool,
    gui_backend: GuiBackend,
    core_backend: RuntimeBackend,
}

impl DesktopHost {
    /// Constructs a CPU-first `DesktopHost` bounded to `width x height`.
    pub fn new(
        width: u32,
        height: u32,
        clear_argb: u32,
        session_id: &str,
    ) -> Result<Self, DesktopHostError> {
        let compositor =
            SoftwareCompositor::new(width, height, clear_argb).map_err(DesktopHostError::Render)?;
        let mut telemetry = RingTelemetrySink::new(DEFAULT_RING_MAX_BYTES);
        let gui_backend = GuiBackend::Prangri;
        let core_backend = RuntimeBackend::RustOracle;
        record_backend_provenance(&mut telemetry, gui_backend, core_backend, 0);
        Ok(Self {
            compositor,
            clear_argb,
            pacer: FramePacer::new(PacingMode::Interactive120Hz),
            recovery: GpuRecoveryController::new(session_id, GpuBackend::Cpu),
            a11y_coalescer: A11yCoalescer::new(),
            a11y_throttle: EditableA11yThrottle::new(2, "Prangri Editor"),
            telemetry,
            keymap: KeybindingResolver::new(),
            ime_wayland: WaylandTextInputV3::new(true, 1),
            ime_tsf: WindowsTsfComposition::new(true),
            ime_macos: MacOsTextInputClient::new(true),
            shaper: ShapedRunCache::new(),
            dormancy: DormancyCounters::default(),
            in_dormant_sleep: false,
            gui_backend,
            core_backend,
        })
    }

    /// Returns the current compositor dimensions `(width, height)` in pixels.
    #[must_use]
    pub fn dimensions(&self) -> (u32, u32) {
        (
            self.compositor.surface().width(),
            self.compositor.surface().height(),
        )
    }

    /// Atomically resizes the backing [`SoftwareCompositor`] to `width x height`.
    ///
    /// Returns `Ok(())` without allocating if dimensions are unchanged. Leaves
    /// the existing compositor untouched when `width` or `height` fails validation.
    pub fn resize(&mut self, width: u32, height: u32) -> Result<(), DesktopHostError> {
        if self.dimensions() == (width, height) {
            return Ok(());
        }
        let next = SoftwareCompositor::new(width, height, self.clear_argb)
            .map_err(DesktopHostError::Render)?;
        self.compositor = next;
        Ok(())
    }

    /// Submits `list` through [`SoftwareCompositor`] and packs RGBA8 pixels into `0x00RRGGBB`.
    pub fn submit_and_blit(
        &mut self,
        list: &SrxDisplayList,
        damage: &[Rect],
        target_xrgb: &mut [u32],
    ) -> Result<CompositorStats, DesktopHostError> {
        let expected = (self.compositor.surface().width() as usize)
            .saturating_mul(self.compositor.surface().height() as usize);
        if target_xrgb.len() < expected {
            return Err(DesktopHostError::BufferTooSmall {
                expected,
                actual: target_xrgb.len(),
            });
        }
        self.compositor
            .submit_frame(list, damage)
            .map_err(DesktopHostError::Render)?;
        let pixels = self.compositor.surface().pixels();
        for (dst, rgba) in target_xrgb.iter_mut().zip(pixels.as_chunks::<4>().0) {
            let r = u32::from(rgba[0]);
            let g = u32::from(rgba[1]);
            let b = u32::from(rgba[2]);
            *dst = (r << 16) | (g << 8) | b;
        }
        Ok(self.compositor.stats())
    }

    /// Computes the next wake deadline (`None` when dormant at `0 Hz`) and updates counters.
    pub fn next_wait_deadline_us(&mut self, now_us: u64, dirty: bool) -> Option<u64> {
        let deadline = self.pacer.next_deadline_us(now_us, dirty);
        match deadline {
            None => {
                if self.in_dormant_sleep {
                    self.dormancy.noop_wakes = self.dormancy.noop_wakes.saturating_add(1);
                    self.dormancy.dormant_duration_us = self
                        .dormancy
                        .dormant_duration_us
                        .saturating_add(now_us.saturating_sub(self.dormancy.sleep_enter_us));
                }
                self.dormancy.sleep_enter_us = now_us;
                self.in_dormant_sleep = true;
            }
            Some(_) => {
                if self.in_dormant_sleep {
                    self.dormancy.event_loop_wakes =
                        self.dormancy.event_loop_wakes.saturating_add(1);
                    self.dormancy.dormant_duration_us = self
                        .dormancy
                        .dormant_duration_us
                        .saturating_add(now_us.saturating_sub(self.dormancy.sleep_enter_us));
                    self.in_dormant_sleep = false;
                }
            }
        }
        deadline
    }

    /// Records a completed presentation timestamp inside [`FramePacer`].
    pub fn record_present(&mut self, now_us: u64) {
        self.pacer.record_present(now_us);
    }

    /// Records a GPU reset event via [`GpuRecoveryController`] (`3`-in-`60 s` flap-breaker).
    pub fn record_gpu_device_loss(
        &mut self,
        now_ms: u64,
        caps: HostCapabilities,
    ) -> RecoveryOutcome {
        self.recovery
            .on_device_lost(now_ms, caps, &mut self.telemetry)
    }

    /// Quarantines untrusted clipboard bytes before entering core state (`INV-GUI-02`).
    pub fn ingest_clipboard(
        &self,
        payload: ClipboardPayload,
    ) -> Result<SanitizedClipboard, QuarantineError> {
        quarantine_clipboard(payload)
    }

    /// Shapes `text` locally via `parley` (`harfrust`) + `swash` with content-addressed caching.
    pub fn shape_text_run(&mut self, text: &str, font_size_px: f32) -> ShapedRunMetrics {
        self.shaper.shape_run(text, font_size_px)
    }

    /// Builds a scrubbed `accesskit::TreeUpdate` across all `9` [`A11yRole`] variants.
    #[must_use]
    pub fn build_accesskit_tree(
        &self,
        root_label: &str,
        safety_modal_active: bool,
        nodes: &[(u64, A11yRole, &str)],
    ) -> accesskit::TreeUpdate {
        build_accesskit_tree(root_label, safety_modal_active, nodes)
    }

    /// Launches the live `winit` + `softbuffer` + `accesskit_winit` window loop.
    pub fn run_window_loop(self, title: &str) -> Result<(), DesktopHostError> {
        window::run_window_loop(self, title)
    }

    /// Returns outer-loop dormancy counters (`0 Hz` verification).
    #[must_use]
    pub const fn dormancy(&self) -> DormancyCounters {
        self.dormancy
    }

    /// Borrows the `K-INV-12` scrubbed telemetry ring.
    #[must_use]
    pub const fn telemetry(&self) -> &RingTelemetrySink {
        &self.telemetry
    }

    /// Borrows the `GpuRecoveryController`.
    #[must_use]
    pub const fn recovery(&self) -> &GpuRecoveryController {
        &self.recovery
    }

    /// Borrows the shaping cache.
    #[must_use]
    pub const fn shaper(&self) -> &ShapedRunCache {
        &self.shaper
    }

    /// Mutably borrows the `A11yCoalescer`.
    pub fn a11y_coalescer_mut(&mut self) -> &mut A11yCoalescer {
        &mut self.a11y_coalescer
    }

    /// Mutably borrows the `ADR-0006` editable `AccessKit` throttle.
    pub fn a11y_throttle_mut(&mut self) -> &mut EditableA11yThrottle {
        &mut self.a11y_throttle
    }

    /// Borrows the context-scoped [`KeybindingResolver`].
    #[must_use]
    pub const fn keymap(&self) -> &KeybindingResolver {
        &self.keymap
    }

    /// Mutably borrows the Wayland `zwp_text_input_v3` contract guard.
    pub fn ime_wayland_mut(&mut self) -> &mut WaylandTextInputV3 {
        &mut self.ime_wayland
    }

    /// Mutably borrows the Windows TSF UTF-16 composition guard.
    pub fn ime_tsf_mut(&mut self) -> &mut WindowsTsfComposition {
        &mut self.ime_tsf
    }

    /// Mutably borrows the macOS `NSTextInputClient` guard.
    pub fn ime_macos_mut(&mut self) -> &mut MacOsTextInputClient {
        &mut self.ime_macos
    }

    /// Returns active [`GuiBackend`].
    #[must_use]
    pub const fn gui_backend(&self) -> GuiBackend {
        self.gui_backend
    }

    /// Returns active [`RuntimeBackend`].
    #[must_use]
    pub const fn core_backend(&self) -> RuntimeBackend {
        self.core_backend
    }
}
