//! `wasm32`-clean web shell session binding M2 widgets to [`WebSurfaceHost`] (`ADR-0010`).

use pn_core::{AriaMirrorBuilder, OverlayDispatcher, Rect, RenderError, SrxDisplayList, WidgetId};
use pn_layout::FlexDirection;
use pn_sbc::SbcThemeId;
use pn_web::{
    AriaShadowPatch, BrowserCapabilities, WebFrameOutput, WebHostError, WebSessionState,
    WebSurfaceHost,
};
use pn_widgets::{
    ActionItem, ActionListOrientation, ButtonBar, HitMap, PaintContext, RenderContext,
    SplitTabStrip, SurfaceProfile, TabItem, TextField,
};

const QUERY_FIELD_ID: WidgetId = WidgetId(1_001);
const ACTION_BAR_ID: WidgetId = WidgetId(1_002);
const SPLIT_TAB_STRIP_ID: WidgetId = WidgetId(1_003);

/// Output emitted by one [`WebShellSession::render_frame`] pass.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebShellFrame {
    pub frame: WebFrameOutput,
    pub aria_patches: Vec<AriaShadowPatch>,
    pub aria_html: String,
    pub hit_count: usize,
    pub glyph_bytes: usize,
}

/// Integrated zero-`pn-diff` web shell host uniting M2 controls, `HitMap`, `OverlayDispatcher`,
/// and `pn-web::WebSurfaceHost`.
#[derive(Clone, Debug)]
pub struct WebShellSession {
    host: WebSurfaceHost,
    render: RenderContext,
    overlays: OverlayDispatcher,
    hit_map: HitMap,
    query_field: TextField,
    action_bar: ButtonBar,
    tab_strip: SplitTabStrip,
    glyph_buf: String,
    shaped_runs: Vec<(u64, String)>,
}

impl WebShellSession {
    /// Initializes a `wasm32`-clean web shell session after origin-isolation validation.
    pub fn init(
        caps: &BrowserCapabilities,
        width: u32,
        height: u32,
        session: WebSessionState,
        theme: SbcThemeId,
        now_ms: u64,
    ) -> Result<Self, WebHostError> {
        let host = WebSurfaceHost::init(caps, width, height, session, now_ms)?;
        let render = RenderContext::new(theme, SurfaceProfile::WebCanvas, false, now_ms);
        let query_field = TextField::new(QUERY_FIELD_ID, "Filter", "Type filter text", 128);
        let action_bar = ButtonBar::new(
            ACTION_BAR_ID,
            "Actions",
            vec![
                ActionItem::new(2_001, "Apply"),
                ActionItem::new(2_002, "Clear"),
            ],
            ActionListOrientation::Horizontal,
        );
        let tab_strip = SplitTabStrip::new(
            SPLIT_TAB_STRIP_ID,
            "Workspace",
            vec![TabItem::new(3_001, "Editor"), TabItem::new(3_002, "Diff")],
            FlexDirection::Row,
            5_000,
            6,
        );
        Ok(Self {
            host,
            render,
            overlays: OverlayDispatcher::new(),
            hit_map: HitMap::new(),
            query_field,
            action_bar,
            tab_strip,
            glyph_buf: String::new(),
            shaped_runs: Vec::new(),
        })
    }

    /// Paints M2 widgets into one finalized display list, syncs the `sr-only` ARIA mirror,
    /// updates `Canvas2dBackend::set_glyph_buffer`, and submits via [`WebSurfaceHost`].
    pub fn render_frame(
        &mut self,
        viewport: Rect,
        now_ms: u64,
    ) -> Result<WebShellFrame, RenderError> {
        if viewport.width == 0
            || viewport.height == 0
            || viewport.width > pn_web::MAX_CANVAS_WIDTH
            || viewport.height > pn_web::MAX_CANVAS_HEIGHT
        {
            return Err(RenderError::BackendUnavailable);
        }
        self.render.now_ms = now_ms;
        self.glyph_buf.clear();
        self.shaped_runs.clear();
        self.hit_map.clear();

        let top_h = u32::from(self.render.metrics.min_target_pt.max(28)).min(viewport.height);
        let half_w = viewport.width / 2;
        let query_rect = Rect::new(viewport.x, viewport.y, half_w, top_h);
        let bar_rect = Rect::new(
            viewport
                .x
                .saturating_add(i32::try_from(half_w).unwrap_or(i32::MAX)),
            viewport.y,
            viewport.width.saturating_sub(half_w),
            top_h,
        );
        let body_rect = Rect::new(
            viewport.x,
            viewport
                .y
                .saturating_add(i32::try_from(top_h).unwrap_or(i32::MAX)),
            viewport.width,
            viewport.height.saturating_sub(top_h),
        );

        let mut list = SrxDisplayList::new();
        let mut aria = AriaMirrorBuilder::new();
        aria.set_safety_modal_active(self.overlays.has_active_unminimized_safety_modal());
        {
            let mut ctx = PaintContext::new(
                &mut list,
                &mut self.glyph_buf,
                &mut self.shaped_runs,
                &mut self.hit_map,
                Some(&mut aria),
                &self.render,
            );
            self.query_field
                .paint(&mut ctx, query_rect)
                .map_err(RenderError::InvalidDisplayList)?;
            self.action_bar
                .paint(&mut ctx, bar_rect)
                .map_err(RenderError::InvalidDisplayList)?;
            self.tab_strip
                .paint(&mut ctx, body_rect)
                .map_err(RenderError::InvalidDisplayList)?;
            ctx.finalize().map_err(RenderError::InvalidDisplayList)?;
        }

        let aria_snap = aria.finish();
        self.host.set_glyph_buffer(&self.glyph_buf);
        let frame = self.host.submit_display_list(&list, &[viewport])?;
        let aria_patches = self
            .host
            .dom_mut()
            .sync_aria_mirror(&aria_snap, &self.overlays);
        let aria_html = self.host.dom().render_aria_mirror_html();
        Ok(WebShellFrame {
            frame,
            aria_patches,
            aria_html,
            hit_count: self.hit_map.len(),
            glyph_bytes: self.glyph_buf.len(),
        })
    }

    /// Borrows the underlying [`WebSurfaceHost`].
    #[must_use]
    pub const fn host(&self) -> &WebSurfaceHost {
        &self.host
    }

    /// Mutably borrows the underlying [`WebSurfaceHost`].
    pub fn host_mut(&mut self) -> &mut WebSurfaceHost {
        &mut self.host
    }

    /// Borrows the overlay stack gating `inert`.
    #[must_use]
    pub const fn overlays(&self) -> &OverlayDispatcher {
        &self.overlays
    }

    /// Mutably borrows the overlay stack gating `inert`.
    pub fn overlays_mut(&mut self) -> &mut OverlayDispatcher {
        &mut self.overlays
    }

    /// Borrows the retained frame [`HitMap`].
    #[must_use]
    pub const fn hit_map(&self) -> &HitMap {
        &self.hit_map
    }

    /// Borrows the filter [`TextField`].
    #[must_use]
    pub const fn query_field(&self) -> &TextField {
        &self.query_field
    }

    /// Mutably borrows the filter [`TextField`].
    pub fn query_field_mut(&mut self) -> &mut TextField {
        &mut self.query_field
    }

    /// Borrows the top [`ButtonBar`].
    #[must_use]
    pub const fn action_bar(&self) -> &ButtonBar {
        &self.action_bar
    }

    /// Mutably borrows the top [`ButtonBar`].
    pub fn action_bar_mut(&mut self) -> &mut ButtonBar {
        &mut self.action_bar
    }

    /// Borrows the workspace [`SplitTabStrip`].
    #[must_use]
    pub const fn tab_strip(&self) -> &SplitTabStrip {
        &self.tab_strip
    }

    /// Mutably borrows the workspace [`SplitTabStrip`].
    pub fn tab_strip_mut(&mut self) -> &mut SplitTabStrip {
        &mut self.tab_strip
    }

    /// Borrows the latest shared UTF-8 glyph buffer.
    #[must_use]
    pub fn glyph_buf(&self) -> &str {
        &self.glyph_buf
    }
}

#[cfg(test)]
mod tests {
    use core::error::Error;

    use pn_core::{OverlayEntry, OverlayLayer, SafetyModalMeta, WebRenderBackend};
    use pn_web::validate_no_inline_style_attr;

    use super::*;

    #[test]
    fn web_shell_session_renders_m2_widgets_csp_safe_and_inert_gated() -> Result<(), Box<dyn Error>>
    {
        let caps = BrowserCapabilities {
            cross_origin_isolated: true,
            web_crypto: true,
            has_navigator_gpu: true,
            airgap_local: false,
        };
        let session = WebSessionState {
            auth_token_hash: 1,
            manifest_id: 2,
            tv_mode: false,
        };
        #[cfg(miri)]
        let (vw, vh) = (128, 80);
        #[cfg(not(miri))]
        let (vw, vh) = (640, 360);
        let mut shell = WebShellSession::init(&caps, vw, vh, session, SbcThemeId::PrangriDark, 0)?;
        shell.query_field_mut().set_text("alpha");

        let out = shell.render_frame(Rect::new(0, 0, vw, vh), 16)?;
        assert_eq!(out.frame.backend, WebRenderBackend::WebGpu);
        assert!(out.frame.canvas_ops_emitted > 0);
        assert!(out.glyph_bytes > 0);
        assert_eq!(shell.host().canvas().glyph_text(), shell.glyph_buf());
        assert!(out.hit_count >= 3);
        assert!(validate_no_inline_style_attr(&out.aria_html));
        assert!(!shell.host().dom().mirror_safety_inert());

        shell.overlays_mut().push_safety_modal(
            OverlayEntry {
                id: 90,
                layer: OverlayLayer::SafetyModal,
                title: "Confirm action".to_owned(),
                bounds: Rect::new(40, 40, 300, 140),
                traps_focus: true,
            },
            SafetyModalMeta {
                summary: "Approval required".to_owned(),
                risk_tier_code: 2,
                cvd_safe: false,
            },
        )?;
        let gated = shell.render_frame(Rect::new(0, 0, vw, vh), 32)?;
        assert!(shell.host().dom().mirror_safety_inert());
        assert!(gated.aria_html.contains(" inert"));
        assert!(validate_no_inline_style_attr(&gated.aria_html));
        Ok(())
    }

    #[test]
    fn web_shell_session_rejects_zero_and_oversized_viewports() -> Result<(), Box<dyn Error>> {
        let caps = BrowserCapabilities {
            cross_origin_isolated: true,
            web_crypto: true,
            has_navigator_gpu: true,
            airgap_local: false,
        };
        let session = WebSessionState {
            auth_token_hash: 1,
            manifest_id: 2,
            tv_mode: false,
        };
        #[cfg(miri)]
        let (vw, vh) = (128, 80);
        #[cfg(not(miri))]
        let (vw, vh) = (640, 360);
        let mut shell = WebShellSession::init(&caps, vw, vh, session, SbcThemeId::PrangriDark, 0)?;
        for bad in [
            Rect::new(0, 0, 0, 100),
            Rect::new(0, 0, 100, 0),
            Rect::new(0, 0, pn_web::MAX_CANVAS_WIDTH + 1, 100),
            Rect::new(0, 0, 100, pn_web::MAX_CANVAS_HEIGHT + 1),
        ] {
            assert_eq!(
                shell.render_frame(bad, 16),
                Err(RenderError::BackendUnavailable)
            );
        }
        Ok(())
    }
}
