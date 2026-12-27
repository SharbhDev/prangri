//! Headless `WebSurfaceHost` uniting `WebGpuFailoverMachine`, `Canvas2dBackend`, DOM, and security.

use core::fmt;

use pn_core::{
    EffectiveBackdropPresentation, FidelityAdapterKind, FidelityBackdropMode, FidelityControlState,
    FidelityEffectIntent, FidelityHostSnapshot, FidelityMode, FidelityPolicyKernel,
    FidelityPressureEvent, Rect, RenderBackend, RenderError, RingTelemetrySink, SrxDisplayList,
    TierRange, WebRenderBackend,
};
use pn_render::WebGpuFailoverMachine;

use crate::canvas2d::Canvas2dBackend;
use crate::dom::WebDomBridge;
use crate::security::{BrowserCapabilities, CameraGuard, WebErrorCode, validate_origin_isolation};
use crate::wgsl::{encode_instance_bytes, pack_glyph_instances};

const DEFAULT_ATLAS_COLS: u32 = 16;
const DEFAULT_ATLAS_ROWS: u32 = 16;

/// Session identity preserved across `GPUDevice.lost` recovery and `Canvas2D` failover.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WebSessionState {
    pub auth_token_hash: u64,
    pub manifest_id: u64,
    pub tv_mode: bool,
}

/// Frame output produced by [`WebSurfaceHost::submit_display_list`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebFrameOutput {
    pub backend: WebRenderBackend,
    pub instance_bytes: Vec<u8>,
    pub canvas_ops_emitted: usize,
}

/// Error returned by [`WebSurfaceHost::init`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WebHostError {
    Security(WebErrorCode),
    Render(RenderError),
}

impl From<WebErrorCode> for WebHostError {
    fn from(err: WebErrorCode) -> Self {
        Self::Security(err)
    }
}

impl From<RenderError> for WebHostError {
    fn from(err: RenderError) -> Self {
        Self::Render(err)
    }
}

impl fmt::Display for WebHostError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Security(err) => err.fmt(f),
            Self::Render(err) => err.fmt(f),
        }
    }
}

impl core::error::Error for WebHostError {}

/// Integrated zero-`wgpu` web surface host.
#[derive(Clone, Debug)]
pub struct WebSurfaceHost {
    failover: WebGpuFailoverMachine,
    fidelity: FidelityPolicyKernel,
    canvas: Canvas2dBackend,
    dom: WebDomBridge,
    camera: CameraGuard,
    telemetry: RingTelemetrySink,
    session: WebSessionState,
    atlas_cols: u32,
    atlas_rows: u32,
}

impl WebSurfaceHost {
    /// Initializes a web surface host after checking `COOP`/`COEP` and `WebCrypto` isolation.
    pub fn init(
        caps: &BrowserCapabilities,
        width: u32,
        height: u32,
        session: WebSessionState,
        now_ms: u64,
    ) -> Result<Self, WebHostError> {
        validate_origin_isolation(caps)?;
        let canvas = Canvas2dBackend::new(width, height)?;
        let mut failover = WebGpuFailoverMachine::new();
        let mut telemetry = RingTelemetrySink::default();
        let surface_range = if session.tv_mode {
            TierRange::TV
        } else {
            TierRange::WEB_GPU
        };
        let snap = FidelityHostSnapshot {
            surface_range,
            backdrop_mode: FidelityBackdropMode::ScrimOnly,
            adapter_kind: FidelityAdapterKind::HardwareIntegrated,
            software_fallback: !caps.has_navigator_gpu,
            ..FidelityHostSnapshot::default()
        };
        let mut fidelity = FidelityPolicyKernel::new(snap, now_ms);
        if !caps.has_navigator_gpu {
            failover.on_no_navigator_gpu(now_ms, &mut telemetry);
            if !failover.software_fallback_clamp_mask().is_empty() {
                let _ = fidelity.apply_external_pressure(
                    FidelityPressureEvent {
                        software_fallback: true,
                        pressure_active: true,
                        ..FidelityPressureEvent::default()
                    },
                    now_ms,
                );
            }
        }
        Ok(Self {
            failover,
            fidelity,
            canvas,
            dom: WebDomBridge::new(),
            camera: CameraGuard::new(),
            telemetry,
            session,
            atlas_cols: DEFAULT_ATLAS_COLS,
            atlas_rows: DEFAULT_ATLAS_ROWS,
        })
    }

    /// Injects a `GPUDevice.lost` event (`window.__srxInjectGpuLoss`) while preserving session state.
    pub fn inject_gpu_loss(&mut self, now_ms: u64, recovery_ms: u64) -> WebRenderBackend {
        let backend = self
            .failover
            .on_device_lost(now_ms, recovery_ms, &mut self.telemetry);
        if !self.failover.software_fallback_clamp_mask().is_empty() {
            let _ = self.fidelity.apply_external_pressure(
                FidelityPressureEvent {
                    software_fallback: true,
                    pressure_active: true,
                    ..FidelityPressureEvent::default()
                },
                now_ms,
            );
        }
        backend
    }

    /// Returns the active [`FidelityControlState`] for this web host.
    #[must_use]
    pub fn fidelity_state(&self) -> FidelityControlState {
        self.fidelity.state()
    }

    /// Returns the resolved [`FidelityEffectIntent`] for this web host.
    #[must_use]
    pub fn effect_intent(&self) -> FidelityEffectIntent {
        self.fidelity.effect_intent()
    }

    /// Updates user-requested [`FidelityMode`] clamped to `WEB_GPU` (`F2..=F3`) or `Canvas2d` (`F0..=F1`).
    pub fn set_fidelity_mode(&mut self, mode: FidelityMode, now_ms: u64) -> FidelityControlState {
        self.fidelity.set_mode(mode, now_ms)
    }

    /// Reports whether the web host backdrop is clamped to opaque occlusion.
    #[must_use]
    pub fn is_backdrop_opaque(&self) -> bool {
        self.fidelity.state().backdrop == EffectiveBackdropPresentation::OpaqueOccluded
    }

    /// Stores the shared UTF-8 glyph buffer on the retained `Canvas2dBackend`.
    pub fn set_glyph_buffer(&mut self, text: &str) {
        self.canvas.set_glyph_buffer(text);
    }

    /// Submits a finalized display list to WGSL `GlyphGrid` and routes non-glyph ops per frame to
    /// `Canvas2dBackend` without latching [`WebRenderBackend::Canvas2dFallback`].
    pub fn submit_display_list(
        &mut self,
        list: &SrxDisplayList,
        damage: &[Rect],
    ) -> Result<WebFrameOutput, RenderError> {
        if damage.len() > crate::canvas2d::MAX_DAMAGE_RECTS {
            return Err(RenderError::InvalidDisplayList(
                pn_core::DisplayListError::CapacityExceeded {
                    max: crate::canvas2d::MAX_DAMAGE_RECTS,
                },
            ));
        }
        list.finalize()?;
        match self.failover.backend() {
            WebRenderBackend::WebGpu => {
                let instances = pack_glyph_instances(list, self.atlas_cols, self.atlas_rows);
                let has_non_glyph = list.ops().iter().any(|t| {
                    !matches!(
                        t.op,
                        pn_core::DisplayOp::GlyphSlab { .. }
                            | pn_core::DisplayOp::ClipPush { .. }
                            | pn_core::DisplayOp::ClipPop
                    )
                });
                let canvas_ops_emitted = if has_non_glyph {
                    self.canvas.submit_frame(list, damage)?;
                    self.canvas.ops().len()
                } else {
                    self.canvas.clear_frame_ops(damage);
                    0
                };
                Ok(WebFrameOutput {
                    backend: WebRenderBackend::WebGpu,
                    instance_bytes: encode_instance_bytes(&instances),
                    canvas_ops_emitted,
                })
            }
            WebRenderBackend::Canvas2dFallback => {
                self.canvas.submit_frame(list, damage)?;
                Ok(WebFrameOutput {
                    backend: WebRenderBackend::Canvas2dFallback,
                    instance_bytes: Vec::new(),
                    canvas_ops_emitted: self.canvas.ops().len(),
                })
            }
        }
    }

    /// Borrows the preserved web session state.
    #[must_use]
    pub const fn session(&self) -> &WebSessionState {
        &self.session
    }

    /// Borrows the `WebGPU`-to-`Canvas2D` failover state machine.
    #[must_use]
    pub const fn failover(&self) -> &WebGpuFailoverMachine {
        &self.failover
    }

    /// Borrows the `Canvas2D` fallback command backend.
    #[must_use]
    pub const fn canvas(&self) -> &Canvas2dBackend {
        &self.canvas
    }

    /// Mutably borrows the `Canvas2D` fallback command backend.
    pub fn canvas_mut(&mut self) -> &mut Canvas2dBackend {
        &mut self.canvas
    }

    /// Borrows the DOM IME/ARIA bridge.
    #[must_use]
    pub const fn dom(&self) -> &WebDomBridge {
        &self.dom
    }

    /// Mutably borrows the DOM IME/ARIA bridge.
    pub fn dom_mut(&mut self) -> &mut WebDomBridge {
        &mut self.dom
    }

    /// Borrows the QR camera teardown guard.
    #[must_use]
    pub const fn camera(&self) -> &CameraGuard {
        &self.camera
    }

    /// Mutably borrows the QR camera teardown guard.
    pub fn camera_mut(&mut self) -> &mut CameraGuard {
        &mut self.camera
    }

    /// Borrows the scrubbed telemetry sink.
    #[must_use]
    pub const fn telemetry(&self) -> &RingTelemetrySink {
        &self.telemetry
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wgsl::{GLYPH_GRID_WGSL, MAX_WGSL_BYTES};
    use pn_core::{FidelityClampMask, FidelityProfile};

    fn isolated_caps(has_navigator_gpu: bool) -> BrowserCapabilities {
        BrowserCapabilities {
            cross_origin_isolated: true,
            web_crypto: true,
            has_navigator_gpu,
            airgap_local: false,
        }
    }

    #[test]
    fn webgpu_clamps_to_f2_f3_scrim_only_and_failover_latches_f1_opaque() -> Result<(), WebHostError>
    {
        assert!(GLYPH_GRID_WGSL.len() <= MAX_WGSL_BYTES);
        assert!(!GLYPH_GRID_WGSL.contains("@compute"));

        let session = WebSessionState {
            auth_token_hash: 7,
            manifest_id: 9,
            tv_mode: false,
        };
        let mut host = WebSurfaceHost::init(&isolated_caps(true), 640, 360, session, 0)?;
        let st = host.set_fidelity_mode(FidelityMode::Pinned(FidelityProfile::F5), 10);
        assert_eq!(st.effective, FidelityProfile::F3);
        assert!(!host.is_backdrop_opaque());

        assert_eq!(host.inject_gpu_loss(20, 100), WebRenderBackend::WebGpu);
        assert_eq!(host.fidelity_state().effective, FidelityProfile::F3);

        assert_eq!(
            host.inject_gpu_loss(30, 100),
            WebRenderBackend::Canvas2dFallback
        );
        let fb = host.fidelity_state();
        assert!(fb.effective <= FidelityProfile::F1);
        assert!(fb.clamp_mask.contains(FidelityClampMask::SOFTWARE_BACKEND));
        assert!(host.is_backdrop_opaque());
        assert_eq!(host.effect_intent().tier, fb.effective);

        let pinned = host.set_fidelity_mode(FidelityMode::Pinned(FidelityProfile::F5), 500);
        assert!(pinned.effective <= FidelityProfile::F1);
        assert!(host.is_backdrop_opaque());

        let no_gpu = WebSurfaceHost::init(&isolated_caps(false), 320, 240, session, 0)?;
        assert!(no_gpu.fidelity_state().effective <= FidelityProfile::F1);
        assert!(
            no_gpu
                .fidelity_state()
                .clamp_mask
                .contains(FidelityClampMask::SOFTWARE_BACKEND)
        );
        assert!(no_gpu.is_backdrop_opaque());
        Ok(())
    }

    #[test]
    fn submit_display_list_rejects_oversized_damage_on_webgpu_and_canvas2d()
    -> Result<(), WebHostError> {
        let session = WebSessionState {
            auth_token_hash: 1,
            manifest_id: 2,
            tv_mode: false,
        };
        let list = SrxDisplayList::new();
        let too_many = vec![Rect::new(0, 0, 1, 1); crate::canvas2d::MAX_DAMAGE_RECTS + 1];
        let expected = Err(RenderError::InvalidDisplayList(
            pn_core::DisplayListError::CapacityExceeded {
                max: crate::canvas2d::MAX_DAMAGE_RECTS,
            },
        ));

        let mut webgpu_host = WebSurfaceHost::init(&isolated_caps(true), 320, 180, session, 0)?;
        assert_eq!(webgpu_host.submit_display_list(&list, &too_many), expected);

        let mut canvas_host = WebSurfaceHost::init(&isolated_caps(false), 320, 180, session, 0)?;
        assert_eq!(canvas_host.submit_display_list(&list, &too_many), expected);
        Ok(())
    }

    #[test]
    fn glyph_only_webgpu_frame_clears_stale_canvas_ops_and_tv_mode_clamps_to_f2()
    -> Result<(), WebHostError> {
        let tv_session = WebSessionState {
            auth_token_hash: 11,
            manifest_id: 22,
            tv_mode: true,
        };
        let mut tv_host = WebSurfaceHost::init(&isolated_caps(true), 640, 360, tv_session, 0)?;
        let tv_pinned = tv_host.set_fidelity_mode(FidelityMode::Pinned(FidelityProfile::F5), 10);
        assert_eq!(tv_pinned.effective, FidelityProfile::F2);

        let mut overlay_list = SrxDisplayList::new();
        overlay_list
            .push(
                pn_core::RenderBand::Overlay,
                pn_core::DisplayOp::FillRect {
                    rect: Rect::new(0, 0, 64, 32),
                    color_argb: 0xFFFF_FFFF,
                    radius_px: 0,
                    border_width_px: 0,
                    border_argb: 0,
                },
            )
            .map_err(RenderError::from)?;
        let r1 = tv_host.submit_display_list(&overlay_list, &[Rect::new(0, 0, 64, 32)])?;
        assert_eq!(r1.canvas_ops_emitted, 1);
        assert_eq!(tv_host.canvas().ops().len(), 1);

        let mut glyph_only = SrxDisplayList::new();
        glyph_only
            .push(
                pn_core::RenderBand::GlyphGrid,
                pn_core::DisplayOp::GlyphSlab {
                    rect: Rect::new(0, 0, 32, 16),
                    cols: 4,
                    rows: 1,
                    cell_w: 8,
                    cell_h: 16,
                    fg_argb: 0xFFFF_FFFF,
                    bg_argb: 0xFF00_0000,
                    glyph_offset: 0,
                    glyph_len: 4,
                },
            )
            .map_err(RenderError::from)?;
        let r2 = tv_host.submit_display_list(&glyph_only, &[Rect::new(0, 0, 32, 16)])?;
        assert_eq!(r2.canvas_ops_emitted, 0);
        assert!(tv_host.canvas().ops().is_empty());
        assert_eq!(tv_host.canvas().last_damage(), &[Rect::new(0, 0, 32, 16)]);
        Ok(())
    }
}
