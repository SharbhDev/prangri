//! Opt-in CPU-first `DesktopHost` facade delegating window ownership to `pn-desktop` (`ADR-0016`).

use pn_core::{
    A11yCoalescer, A11yRole, OverlayDispatcher, PointerButton, Rect, RingTelemetrySink,
    SrxDisplayList, WidgetId,
};
use pn_platform::{
    ClipboardPayload, GpuRecoveryController, HostCapabilities, KeybindingResolver, QuarantineError,
    RecoveryOutcome, SanitizedClipboard,
};
use pn_render::CompositorStats;

use crate::os_leaf::{
    EditableA11yThrottle, MacOsTextInputClient, WaylandTextInputV3, WindowsTsfComposition,
};
use crate::rollback::{GuiBackend, RuntimeBackend, record_backend_provenance};

pub use pn_desktop::{
    DesktopHostError, DormancyCounters, HitMap, MAX_A11Y_LABEL_BYTES, MAX_A11Y_NODES,
    MAX_SHAPED_CACHE_ENTRIES, MAX_SHAPED_RUN_BYTES, PointerClickDispatch, ROOT_NODE_ID,
    ShapedRunCache, ShapedRunMetrics, a11y_bridge, build_accesskit_tree, map_a11y_role, shaper,
    window,
};

/// Single concrete desktop host struct delegating window ownership to [`pn_desktop::DesktopHost`].
pub struct DesktopHost {
    inner: pn_desktop::DesktopHost,
    a11y_throttle: EditableA11yThrottle,
    ime_wayland: WaylandTextInputV3,
    ime_tsf: WindowsTsfComposition,
    ime_macos: MacOsTextInputClient,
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
        let mut inner = pn_desktop::DesktopHost::new(width, height, clear_argb, session_id)?;
        let gui_backend = GuiBackend::Prangri;
        let core_backend = RuntimeBackend::RustOracle;
        record_backend_provenance(inner.telemetry_mut(), gui_backend, core_backend, 0);
        Ok(Self {
            inner,
            a11y_throttle: EditableA11yThrottle::new(2, "Prangri Editor"),
            ime_wayland: WaylandTextInputV3::new(true, 1),
            ime_tsf: WindowsTsfComposition::new(true),
            ime_macos: MacOsTextInputClient::new(true),
            gui_backend,
            core_backend,
        })
    }

    /// Returns the current compositor dimensions `(width, height)` in pixels.
    #[must_use]
    pub fn dimensions(&self) -> (u32, u32) {
        self.inner.dimensions()
    }

    /// Atomically resizes the backing compositor to `width x height`.
    pub fn resize(&mut self, width: u32, height: u32) -> Result<(), DesktopHostError> {
        self.inner.resize(width, height)
    }

    /// Submits `list` through `SoftwareCompositor` and packs RGBA8 pixels into `0x00RRGGBB`.
    pub fn submit_and_blit(
        &mut self,
        list: &SrxDisplayList,
        damage: &[Rect],
        target_xrgb: &mut [u32],
    ) -> Result<CompositorStats, DesktopHostError> {
        self.inner.submit_and_blit(list, damage, target_xrgb)
    }

    /// Returns the currently focused widget identifier, if any.
    #[must_use]
    pub const fn focused_widget(&self) -> Option<WidgetId> {
        self.inner.focused_widget()
    }

    /// Hit-tests `(x, y)` respecting Band 2 seals, updates focus, and returns `PointerDown`.
    pub fn route_pointer_click(
        &mut self,
        x: i32,
        y: i32,
        button: PointerButton,
        now_ms: u64,
        hit_map: &HitMap,
        overlays: &OverlayDispatcher,
    ) -> PointerClickDispatch {
        self.inner
            .route_pointer_click(x, y, button, now_ms, hit_map, overlays)
    }

    /// Computes the next wake deadline (`None` when dormant at `0 Hz`) and updates counters.
    pub fn next_wait_deadline_us(&mut self, now_us: u64, dirty: bool) -> Option<u64> {
        self.inner.next_wait_deadline_us(now_us, dirty)
    }

    /// Records a completed presentation timestamp inside `FramePacer`.
    pub fn record_present(&mut self, now_us: u64) {
        self.inner.record_present(now_us);
    }

    /// Records a GPU reset event via `GpuRecoveryController` (`3`-in-`60 s` flap-breaker).
    pub fn record_gpu_device_loss(
        &mut self,
        now_ms: u64,
        caps: HostCapabilities,
    ) -> RecoveryOutcome {
        self.inner.record_gpu_device_loss(now_ms, caps)
    }

    /// Quarantines untrusted clipboard bytes before entering core state (`INV-GUI-02`).
    pub fn ingest_clipboard(
        &self,
        payload: ClipboardPayload,
    ) -> Result<SanitizedClipboard, QuarantineError> {
        self.inner.ingest_clipboard(payload)
    }

    /// Shapes `text` locally via `parley` (`harfrust`) + `swash` with content-addressed caching.
    pub fn shape_text_run(&mut self, text: &str, font_size_px: f32) -> ShapedRunMetrics {
        self.inner.shape_text_run(text, font_size_px)
    }

    /// Builds a scrubbed `accesskit::TreeUpdate` across all `17` [`A11yRole`] variants.
    #[must_use]
    pub fn build_accesskit_tree(
        &self,
        root_label: &str,
        safety_modal_active: bool,
        nodes: &[(u64, A11yRole, &str)],
    ) -> accesskit::TreeUpdate {
        self.inner
            .build_accesskit_tree(root_label, safety_modal_active, nodes)
    }

    /// Launches the live `winit` + `softbuffer` + `accesskit_winit` window loop.
    pub fn run_window_loop(self, title: &str) -> Result<(), DesktopHostError> {
        self.inner.run_window_loop(title)
    }

    /// Returns outer-loop dormancy counters (`0 Hz` verification).
    #[must_use]
    pub const fn dormancy(&self) -> DormancyCounters {
        self.inner.dormancy()
    }

    /// Borrows the `K-INV-12` scrubbed telemetry ring.
    #[must_use]
    pub const fn telemetry(&self) -> &RingTelemetrySink {
        self.inner.telemetry()
    }

    /// Borrows the `GpuRecoveryController`.
    #[must_use]
    pub const fn recovery(&self) -> &GpuRecoveryController {
        self.inner.recovery()
    }

    /// Borrows the shaping cache.
    #[must_use]
    pub const fn shaper(&self) -> &ShapedRunCache {
        self.inner.shaper()
    }

    /// Mutably borrows the `A11yCoalescer`.
    pub fn a11y_coalescer_mut(&mut self) -> &mut A11yCoalescer {
        self.inner.a11y_coalescer_mut()
    }

    /// Mutably borrows the `ADR-0006` editable `AccessKit` throttle.
    pub fn a11y_throttle_mut(&mut self) -> &mut EditableA11yThrottle {
        &mut self.a11y_throttle
    }

    /// Borrows the context-scoped [`KeybindingResolver`].
    #[must_use]
    pub const fn keymap(&self) -> &KeybindingResolver {
        self.inner.keymap()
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
