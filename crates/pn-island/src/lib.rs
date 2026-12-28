#![forbid(unsafe_code)]
//! Pure-Rust event-driven WASM studio engine wrapping `pn-sbc`.

pub mod boot;

use pn_core::{
    DisplayOp, OverlayClickOutcome, OverlayDispatcher, OverlayEntry, OverlayLayer, Rect,
    RenderBackend, RenderBand, SrxDisplayList,
    morph::FidelityProfile,
    theme::{PRANGRI_DARK, PRANGRI_LIGHT, PRANGRI_METRICS},
};
use pn_sbc::{
    ALL_THEMES, DisplaySurface, PlaneCaps, RiskTier, SbcHost, SbcHostError, SbcThemeId,
    SbcViewModel, THEME_COUNT, WorkspaceKind, argb_to_rgb, contrast_ratio,
    quantized_contrast_ratio, sanitize_paste_bytes, theme_swatches, unpack_rgb565,
};
use pn_web::{Canvas2dBackend, wire::encode_wire_v1};

pub const DEFAULT_WIDTH: u32 = 640;
pub const DEFAULT_HEIGHT: u32 = 360;
pub const WIRE_LOGICAL_WIDTH: u32 = 1280;
pub const WIRE_LOGICAL_HEIGHT: u32 = 720;

/// Event-driven studio renderer producing tight RGBA8 frames and a UTF-8 status line.
#[derive(Debug, Clone)]
pub struct StudioEngine {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
    cmd_buf: Vec<u8>,
    status: Vec<u8>,
    probe_x: u32,
    probe_y: u32,
    fidelity_tier: u8,
    surface_idx: u8,
}

impl StudioEngine {
    /// Creates a new studio engine clamped to `320..=640` x `180..=360`.
    #[must_use]
    pub fn new(width: u32, height: u32) -> Self {
        let w = width.clamp(320, DEFAULT_WIDTH);
        let h = height.clamp(180, DEFAULT_HEIGHT);
        Self {
            width: w,
            height: h,
            rgba: vec![0u8; (w as usize) * (h as usize) * 4],
            cmd_buf: Vec::new(),
            status: Vec::new(),
            probe_x: 90.min(w.saturating_sub(1)),
            probe_y: 120.min(h.saturating_sub(1)),
            fidelity_tier: 3,
            surface_idx: 0,
        }
    }

    /// Selects the active Phase-S1 studio surface (`0` SBC, `1` Desktop, `2` Web).
    /// Out-of-range values clamp safely to `0` (SBC).
    pub fn set_surface(&mut self, surface_idx: u8) -> u32 {
        self.surface_idx = if surface_idx <= 2 { surface_idx } else { 0 };
        1
    }

    /// Returns the active studio surface index (`0`, `1`, or `2`).
    #[must_use]
    pub const fn surface_idx(&self) -> u8 {
        self.surface_idx
    }

    /// Updates either the Band 2 pointer probe `(x, y)` or, when `x == 0xFFFF`, the
    /// adaptive fidelity tier (`0..=5`).
    pub fn set_probe(&mut self, x: u32, y: u32) -> u32 {
        if x == 0xFFFF {
            self.fidelity_tier = y.min(5) as u8;
            return 1;
        }
        self.probe_x = x.min(self.width.saturating_sub(1));
        self.probe_y = y.min(self.height.saturating_sub(1));
        1
    }

    fn set_error_status(&mut self, reason: &str) {
        self.cmd_buf.clear();
        self.status = format!("ERROR ({reason}) · 0 Hz idle").into_bytes();
    }

    /// Renders one frame on demand (`0 Hz` idle between user events).
    ///
    /// Returns `1` on success or `0` on failure.
    pub fn render_frame(
        &mut self,
        theme_idx: u32,
        cvd_safe: u32,
        format_mode: u32,
        risk_idx: u32,
        view_mode: u32,
    ) -> u32 {
        if (theme_idx as usize) >= THEME_COUNT {
            self.set_error_status("unsupported theme_idx");
            return 0;
        }
        let theme = ALL_THEMES[theme_idx as usize];
        if cvd_safe > 1 || format_mode > 1 || view_mode > 4 {
            self.set_error_status("unsupported render flag");
            return 0;
        }
        let cvd = cvd_safe == 1;
        let rgb565 = format_mode == 1;
        let (risk, risk_label) = match risk_idx {
            0 => (RiskTier::Low, "Low"),
            1 => (RiskTier::Medium, "Medium"),
            2 => (RiskTier::High, "High"),
            3 => (RiskTier::Blocked, "Blocked"),
            _ => {
                self.set_error_status("unsupported risk_idx");
                return 0;
            }
        };
        if self.surface_idx == 1 || self.surface_idx == 2 {
            return self.render_wire_surface(theme, cvd, risk, risk_label, view_mode);
        }
        self.cmd_buf.clear();
        let fmt_label = if rgb565 { "RGB565" } else { "C8-PLTE" };

        if view_mode == 3 {
            let mut stack = OverlayDispatcher::new();
            let _ = stack.push(OverlayEntry {
                id: 10,
                layer: OverlayLayer::EmbeddedWebView,
                title: "WebView".to_owned(),
                bounds: Rect::new(24, 56, 260, 236),
                traps_focus: false,
            });
            let _ = stack.push(OverlayEntry {
                id: 20,
                layer: OverlayLayer::SafetyModal,
                title: "SafetyModal".to_owned(),
                bounds: Rect::new(210, 88, 220, 152),
                traps_focus: true,
            });
            let _ = stack.push(OverlayEntry {
                id: 30,
                layer: OverlayLayer::Tooltip,
                title: "Tooltip".to_owned(),
                bounds: Rect::new(456, 72, 152, 84),
                traps_focus: false,
            });
            let outcome = stack.dispatch_pointer_click(self.probe_x as i32, self.probe_y as i32);
            let occluded = stack.is_webview_occluded();
            let mut buf =
                match render_sbc_rgba(self.width, self.height, theme, cvd, rgb565, risk, false) {
                    Ok(b) => b,
                    Err(_) => {
                        self.set_error_status("framebuffer render failed");
                        return 0;
                    }
                };
            paint_overlay_scene(
                &mut buf,
                self.width,
                self.height,
                self.probe_x,
                self.probe_y,
                outcome,
            );
            let outcome_lbl = match outcome {
                OverlayClickOutcome::CardClicked { id, layer } => {
                    format!("CardClicked({layer:?} id={id})")
                }
                OverlayClickOutcome::ScrimDismissed { id, layer } => {
                    format!("ScrimDismissed({layer:?} id={id})")
                }
                OverlayClickOutcome::ScrimBlockedSafetyModal { id } => {
                    format!("ScrimBlockedSafetyModal(id={id})")
                }
                OverlayClickOutcome::PassThrough => "PassThrough".to_owned(),
            };
            self.rgba = buf;
            self.status = format!(
                "OverlayDispatcher · {outcome_lbl} @ ({},{}) · WebViewOccluded:{occluded} · 0 Hz idle",
                self.probe_x, self.probe_y
            )
            .into_bytes();
            return 1;
        }
        if view_mode == 4 {
            let prof =
                FidelityProfile::from_u8(self.fidelity_tier).unwrap_or(FidelityProfile::Flat);
            let mut buf =
                match render_sbc_rgba(self.width, self.height, theme, cvd, rgb565, risk, false) {
                    Ok(b) => b,
                    Err(_) => {
                        self.set_error_status("framebuffer render failed");
                        return 0;
                    }
                };
            paint_fidelity_treatment(&mut buf, self.width, self.height, prof);
            self.rgba = buf;
            self.status = format!(
                "Fidelity F{} ({}) · shadows:{} · scrim:{} · vibrancy:{} · motion:{} · Simulated Framebuffer (GPU VRR runs locally) · 0 Hz idle",
                prof.as_u8(),
                prof.name(),
                prof.allows_shadows(),
                prof.allows_scrim(),
                prof.allows_vibrancy(),
                prof.allows_motion()
            )
            .into_bytes();
            return 1;
        }

        let (pixels, diff_count, bidi_blocked) = if view_mode == 0 {
            match render_sbc_rgba(self.width, self.height, theme, cvd, rgb565, risk, false) {
                Ok(buf) => (buf, None, false),
                Err(_) => {
                    self.set_error_status("framebuffer render failed");
                    return 0;
                }
            }
        } else if view_mode == 2 {
            let hostile = "/* \u{202E}ok\u{2066} */\u{001B}[31m\u{200B}allow()";
            let blocked = sanitize_paste_bytes(hostile.as_bytes()).is_err();
            match render_sbc_rgba(self.width, self.height, theme, cvd, rgb565, risk, true) {
                Ok(buf) => (buf, None, blocked),
                Err(_) => {
                    self.set_error_status("framebuffer render failed");
                    return 0;
                }
            }
        } else {
            let normal =
                match render_sbc_rgba(self.width, self.height, theme, false, rgb565, risk, false) {
                    Ok(buf) => buf,
                    Err(_) => {
                        self.set_error_status("framebuffer render failed");
                        return 0;
                    }
                };
            let safe =
                match render_sbc_rgba(self.width, self.height, theme, true, rgb565, risk, false) {
                    Ok(buf) => buf,
                    Err(_) => {
                        self.set_error_status("framebuffer render failed");
                        return 0;
                    }
                };
            let mut out = vec![0u8; normal.len()];
            let mut changed = 0usize;
            for ((dst, a), b) in out
                .as_chunks_mut::<4>()
                .0
                .iter_mut()
                .zip(normal.as_chunks::<4>().0.iter())
                .zip(safe.as_chunks::<4>().0.iter())
            {
                if a[0] != b[0] || a[1] != b[1] || a[2] != b[2] {
                    *dst = [0xED, 0x9C, 0x0A, 0xFF];
                    changed += 1;
                } else {
                    *dst = [a[0] / 4, a[1] / 4, a[2] / 4, 255];
                }
            }
            (out, Some(changed), false)
        };

        self.rgba = pixels;
        let sw = theme_swatches(theme);
        let fg_ratio = if rgb565 {
            quantized_contrast_ratio(sw.fg_primary, sw.bg_canvas)
        } else {
            contrast_ratio(argb_to_rgb(sw.fg_primary), argb_to_rgb(sw.bg_canvas))
        };
        let cvd_label = if cvd { "ON" } else { "OFF" };
        let mode_str = if view_mode == 2 {
            if bidi_blocked {
                "BiDi/C0 Quarantined".to_owned()
            } else {
                "BiDi/C0 Check".to_owned()
            }
        } else {
            match diff_count {
                Some(px) => format!("Heatmap diff:{px}px"),
                None => "Live".to_owned(),
            }
        };
        let msg = format!(
            "{} · {fmt_label} · CVD:{cvd_label} · Risk:{risk_label} · {mode_str} · fg:{fg_ratio:.1}:1 · {}x{} · 0 Hz idle",
            theme.slug(),
            self.width,
            self.height
        );
        self.status = msg.into_bytes();
        1
    }

    fn render_wire_surface(
        &mut self,
        theme: SbcThemeId,
        cvd: bool,
        risk: RiskTier,
        risk_label: &str,
        view_mode: u32,
    ) -> u32 {
        let surf_label = if self.surface_idx == 2 {
            "Web"
        } else {
            "Desktop"
        };
        let sw = theme_swatches(theme);
        let (
            bg_canvas,
            bg_recessed,
            bg_elevated,
            fg_primary,
            fg_secondary,
            border_default,
            border_strong,
            accent,
            bg_hover,
            bg_active,
        ) = match theme {
            SbcThemeId::PrangriDark => {
                let t = PRANGRI_DARK;
                (
                    t.bg_canvas,
                    t.bg_recessed,
                    t.bg_elevated,
                    t.fg_primary,
                    t.fg_secondary,
                    t.border_default,
                    t.border_strong,
                    t.accent_primary,
                    with_alpha_bps(t.bg_hover, t.bg_hover_alpha_bps),
                    with_alpha_bps(t.bg_active, t.bg_active_alpha_bps),
                )
            }
            SbcThemeId::PrangriLight => {
                let t = PRANGRI_LIGHT;
                (
                    t.bg_canvas,
                    t.bg_recessed,
                    t.bg_elevated,
                    t.fg_primary,
                    t.fg_secondary,
                    t.border_default,
                    t.border_strong,
                    t.accent_primary,
                    with_alpha_bps(t.bg_hover, t.bg_hover_alpha_bps),
                    with_alpha_bps(t.bg_active, t.bg_active_alpha_bps),
                )
            }
            _ => (
                sw.bg_canvas,
                sw.bg_recessed,
                sw.bg_recessed,
                sw.fg_primary,
                sw.fg_muted,
                sw.border,
                sw.accent,
                sw.accent,
                with_alpha_bps(sw.accent, 3_500),
                with_alpha_bps(sw.accent, 5_000),
            ),
        };
        let (pass_col, warn_col, fail_col, info_col) = if cvd {
            (
                PRANGRI_DARK.cvd_status_pass,
                PRANGRI_DARK.cvd_status_warn,
                PRANGRI_DARK.cvd_status_fail,
                PRANGRI_DARK.cvd_status_info,
            )
        } else if theme == SbcThemeId::PrangriLight {
            (
                PRANGRI_LIGHT.status_pass,
                PRANGRI_LIGHT.status_warn,
                PRANGRI_LIGHT.status_fail,
                PRANGRI_LIGHT.status_info,
            )
        } else {
            (
                PRANGRI_DARK.status_pass,
                PRANGRI_DARK.status_warn,
                PRANGRI_DARK.status_fail,
                PRANGRI_DARK.status_info,
            )
        };
        let risk_col = match risk {
            RiskTier::Low => pass_col,
            RiskTier::Medium => info_col,
            RiskTier::High => warn_col,
            RiskTier::Blocked => fail_col,
        };
        let prof =
            FidelityProfile::from_u8(self.fidelity_tier).unwrap_or(FidelityProfile::Balanced);
        let allow_shadows = view_mode != 4 || prof.allows_shadows();
        let m = PRANGRI_METRICS;

        let mut list = SrxDisplayList::new();
        let mut glyph_buf = String::with_capacity(256);
        let mut backend = match Canvas2dBackend::new(WIRE_LOGICAL_WIDTH, WIRE_LOGICAL_HEIGHT) {
            Ok(b) => b,
            Err(_) => {
                self.set_error_status("canvas2d init failed");
                return 0;
            }
        };

        let _ = list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: Rect::new(0, 0, WIRE_LOGICAL_WIDTH, WIRE_LOGICAL_HEIGHT),
                color_argb: bg_canvas,
                radius_px: 0,
                border_width_px: 0,
                border_argb: 0,
            },
        );
        let _ = list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: Rect::new(0, 0, WIRE_LOGICAL_WIDTH, 80),
                color_argb: bg_recessed,
                radius_px: 0,
                border_width_px: 0,
                border_argb: 0,
            },
        );
        let _ = list.push(
            RenderBand::Chrome,
            DisplayOp::HairlineRule {
                x0: 0,
                y0: 80,
                x1: WIRE_LOGICAL_WIDTH as i32,
                y1: 80,
                color_argb: border_default,
            },
        );
        let card = Rect::new(64, 128, 1152, 520);
        if allow_shadows {
            let elev = m.elevation[2];
            let sa = ((u32::from(elev.alpha_bps) * 255 + 5_000) / 10_000).min(255);
            let _ = list.push(
                RenderBand::Chrome,
                DisplayOp::ShadowRect {
                    rect: Rect::new(
                        card.x,
                        card.y + i32::from(elev.offset_y_px) * 2,
                        card.width,
                        card.height,
                    ),
                    spread_px: elev.spread_px.saturating_mul(2),
                    blur_px: elev.blur_px.saturating_mul(2),
                    radius_px: m.radius_md_px.saturating_mul(2),
                    color_argb: sa << 24,
                },
            );
        }
        let _ = list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: card,
                color_argb: bg_elevated,
                radius_px: m.radius_md_px.saturating_mul(2),
                border_width_px: m.border_default_px.saturating_mul(2),
                border_argb: border_default,
            },
        );
        let _ = list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: Rect::new(112, 316, 496, 88),
                color_argb: bg_hover,
                radius_px: m.radius_sm_px.saturating_mul(2),
                border_width_px: m.border_default_px.saturating_mul(2),
                border_argb: border_strong,
            },
        );
        let _ = list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: Rect::new(656, 316, 496, 88),
                color_argb: bg_active,
                radius_px: m.radius_sm_px.saturating_mul(2),
                border_width_px: m.border_focus_px.saturating_mul(2),
                border_argb: accent,
            },
        );
        let clip_rect = Rect::new(112, 448, 1040, 132);
        let _ = list.push(
            RenderBand::Chrome,
            DisplayOp::ClipPush {
                rect: clip_rect,
                radius_px: m.radius_sm_px.saturating_mul(2),
            },
        );
        for (idx, col) in [pass_col, warn_col, info_col, fail_col].iter().enumerate() {
            let _ = list.push(
                RenderBand::Chrome,
                DisplayOp::FillRect {
                    rect: Rect::new(
                        clip_rect.x + (idx as i32) * 260,
                        clip_rect.y,
                        252,
                        clip_rect.height,
                    ),
                    color_argb: *col,
                    radius_px: 0,
                    border_width_px: 0,
                    border_argb: 0,
                },
            );
        }
        let _ = list.push(RenderBand::Chrome, DisplayOp::ClipPop);

        let header = format!(
            "PRANGRI · {} DPR · {} · 0 HZ IDLE",
            surf_label.to_ascii_uppercase(),
            theme.slug()
        );
        let off = glyph_buf.len() as u32;
        glyph_buf.push_str(&header);
        let _ = list.push(
            RenderBand::GlyphGrid,
            DisplayOp::GlyphSlab {
                rect: Rect::new(48, 24, 960, 32),
                cols: header.chars().count() as u16,
                rows: 1,
                cell_w: 16,
                cell_h: 32,
                fg_argb: fg_primary,
                bg_argb: 0,
                glyph_offset: off,
                glyph_len: header.len() as u32,
            },
        );
        let run_text = format!(
            "View {} · Risk {risk_label} · CVD {}",
            view_mode,
            if cvd { "ON" } else { "OFF" }
        );
        backend.register_shaped_run(1, &run_text);
        let _ = list.push(
            RenderBand::GlyphGrid,
            DisplayOp::ShapedRun {
                rect: Rect::new(112, 186, 860, 36),
                fg_argb: fg_secondary,
                run_id: 1,
            },
        );
        let _ = list.push(
            RenderBand::GlyphGrid,
            DisplayOp::ImeUnderline {
                x: 112,
                y: 232,
                width: 240,
                color_argb: accent,
                dashed: view_mode == 2,
            },
        );
        let _ = list.push(
            RenderBand::Overlay,
            DisplayOp::FillRect {
                rect: Rect::new(920, 176, 232, 48),
                color_argb: risk_col,
                radius_px: m.radius_sm_px.saturating_mul(2),
                border_width_px: 0,
                border_argb: 0,
            },
        );
        backend.set_glyph_buffer(&glyph_buf);
        if backend
            .submit_frame(
                &list,
                &[Rect::new(0, 0, WIRE_LOGICAL_WIDTH, WIRE_LOGICAL_HEIGHT)],
            )
            .is_err()
        {
            self.set_error_status("wire frame submit failed");
            return 0;
        }
        if encode_wire_v1(&backend, &mut self.cmd_buf).is_err() {
            self.set_error_status("wire encode failed");
            return 0;
        }
        let cvd_label = if cvd { "ON" } else { "OFF" };
        self.status = format!(
            "{} · {surf_label} 1280x720 · CVD:{cvd_label} · Risk:{risk_label} · {} B wire · 0 Hz idle",
            theme.slug(),
            self.cmd_buf.len()
        )
        .into_bytes();
        1
    }

    #[must_use]
    pub fn rgba_ptr(&self) -> *const u8 {
        self.rgba.as_ptr()
    }

    #[must_use]
    pub fn rgba_len(&self) -> usize {
        self.rgba.len()
    }

    #[must_use]
    pub fn cmd_ptr(&self) -> *const u8 {
        self.cmd_buf.as_ptr()
    }

    #[must_use]
    pub fn cmd_len(&self) -> usize {
        self.cmd_buf.len()
    }

    #[must_use]
    pub fn status_ptr(&self) -> *const u8 {
        self.status.as_ptr()
    }

    #[must_use]
    pub fn status_len(&self) -> usize {
        self.status.len()
    }

    #[must_use]
    pub fn width(&self) -> u32 {
        self.width
    }

    #[must_use]
    pub fn height(&self) -> u32 {
        self.height
    }
}

fn with_alpha_bps(rgb_argb: u32, alpha_bps: u16) -> u32 {
    let alpha = ((u32::from(alpha_bps) * 255 + 5_000) / 10_000).min(255);
    (alpha << 24) | (rgb_argb & 0x00FF_FFFF)
}

fn rgba_pixel_offset(x: u32, y: u32, w: u32) -> Option<usize> {
    let idx = usize::try_from(y)
        .ok()?
        .checked_mul(usize::try_from(w).ok()?)?
        .checked_add(usize::try_from(x).ok()?)?;
    idx.checked_mul(4)
}

fn put_rgba_pixel(buf: &mut [u8], w: u32, x: u32, y: u32, color: [u8; 4]) {
    if let Some(off) = rgba_pixel_offset(x, y, w)
        && let Some(end) = off.checked_add(4)
        && let Some(slot) = buf.get_mut(off..end)
    {
        slot.copy_from_slice(&color);
    }
}

fn stroke_rect_rgba(
    buf: &mut [u8],
    w: u32,
    h: u32,
    rect: (u32, u32, u32, u32),
    thick: u32,
    color: [u8; 4],
) {
    let (rx, ry, rw, rh) = rect;
    if w == 0 || h == 0 || rw == 0 || rh == 0 || thick == 0 || rx >= w || ry >= h {
        return;
    }
    let x1 = rx.saturating_add(rw).min(w);
    let y1 = ry.saturating_add(rh).min(h);
    for y in ry..y1 {
        for x in rx..x1 {
            let edge = x < rx.saturating_add(thick)
                || x.saturating_add(thick) >= x1
                || y < ry.saturating_add(thick)
                || y.saturating_add(thick) >= y1;
            if edge {
                put_rgba_pixel(buf, w, x, y, color);
            }
        }
    }
}

fn paint_overlay_scene(
    buf: &mut [u8],
    w: u32,
    h: u32,
    px: u32,
    py: u32,
    outcome: OverlayClickOutcome,
) {
    for p in buf.as_chunks_mut::<4>().0.iter_mut() {
        p[0] /= 2;
        p[1] /= 2;
        p[2] /= 2;
    }
    stroke_rect_rgba(buf, w, h, (24, 56, 260, 236), 2, [0xE0, 0x52, 0x52, 0xFF]);
    stroke_rect_rgba(buf, w, h, (456, 72, 152, 84), 2, [0x8E, 0x99, 0xAA, 0xFF]);
    let modal_color = match outcome {
        OverlayClickOutcome::CardClicked { .. } => [0x34, 0xC7, 0x7B, 0xFF],
        _ => [0xED, 0x9C, 0x0A, 0xFF],
    };
    stroke_rect_rgba(buf, w, h, (210, 88, 220, 152), 3, modal_color);
    if px < w && py < h {
        let mark = match outcome {
            OverlayClickOutcome::CardClicked { .. } => [0x34, 0xC7, 0x7B, 0xFF],
            OverlayClickOutcome::ScrimBlockedSafetyModal { .. } => [0xED, 0x9C, 0x0A, 0xFF],
            _ => [0x38, 0xBD, 0xF8, 0xFF],
        };
        let x0 = px.saturating_sub(9);
        let x1 = px.saturating_add(10).min(w);
        let y0 = py.saturating_sub(9);
        let y1 = py.saturating_add(10).min(h);
        for x in x0..x1 {
            put_rgba_pixel(buf, w, x, py, mark);
        }
        for y in y0..y1 {
            put_rgba_pixel(buf, w, px, y, mark);
        }
    }
}

fn paint_fidelity_treatment(buf: &mut [u8], w: u32, h: u32, prof: FidelityProfile) {
    match prof {
        FidelityProfile::Plain => {
            for p in buf.as_chunks_mut::<4>().0.iter_mut() {
                let lum = ((u16::from(p[0]) + u16::from(p[1]) + u16::from(p[2])) / 3) as u8;
                let v = if lum > 110 { 225 } else { 20 };
                *p = [v, v, v, 255];
            }
            stroke_rect_rgba(buf, w, h, (0, 0, w, h), 3, [0xE5, 0xE7, 0xEB, 0xFF]);
        }
        FidelityProfile::Solid => {
            for p in buf.as_chunks_mut::<4>().0.iter_mut() {
                p[0] &= 0xE0;
                p[1] &= 0xE0;
                p[2] &= 0xE0;
            }
            stroke_rect_rgba(buf, w, h, (0, 0, w, h), 3, [0x94, 0xA3, 0xB8, 0xFF]);
        }
        FidelityProfile::Flat => {
            stroke_rect_rgba(buf, w, h, (0, 0, w, h), 3, [0x38, 0xBD, 0xF8, 0xFF]);
        }
        FidelityProfile::Balanced => {
            for y in 280..h.min(340) {
                for x in 120..w.min(520) {
                    if let Some(off) = rgba_pixel_offset(x, y, w)
                        && let Some(end) = off.checked_add(4)
                        && let Some(p) = buf.get_mut(off..end)
                    {
                        p[0] = (p[0] / 3).saturating_add(14);
                        p[1] = (p[1] / 3).saturating_add(18);
                        p[2] = (p[2] / 3).saturating_add(24);
                    }
                }
            }
            stroke_rect_rgba(buf, w, h, (0, 0, w, h), 4, [0x34, 0xC7, 0x7B, 0xFF]);
        }
        FidelityProfile::Layered => {
            stroke_rect_rgba(buf, w, h, (0, 0, w, h), 6, [0xED, 0x9C, 0x0A, 0xFF]);
            stroke_rect_rgba(
                buf,
                w,
                h,
                (6, 6, w.saturating_sub(12), h.saturating_sub(12)),
                2,
                [0x38, 0xBD, 0xF8, 0xFF],
            );
        }
        FidelityProfile::Optical => {
            stroke_rect_rgba(buf, w, h, (0, 0, w, h), 6, [0xFF, 0xB3, 0x2C, 0xFF]);
            stroke_rect_rgba(
                buf,
                w,
                h,
                (6, 6, w.saturating_sub(12), h.saturating_sub(12)),
                2,
                [0x7D, 0xD3, 0xFC, 0xFF],
            );
            stroke_rect_rgba(
                buf,
                w,
                h,
                (8, 8, w.saturating_sub(16), h.saturating_sub(16)),
                1,
                [0xFF, 0xFF, 0xFF, 0xFF],
            );
        }
    }
}

fn render_sbc_rgba(
    width: u32,
    height: u32,
    theme: SbcThemeId,
    cvd_safe: bool,
    rgb565: bool,
    risk_tier: RiskTier,
    hostile_bidi: bool,
) -> Result<Vec<u8>, SbcHostError> {
    let caps = if rgb565 {
        PlaneCaps {
            has_c8: 0,
            has_gamma_lut: 0,
            reserved: 0,
        }
    } else {
        PlaneCaps {
            has_c8: 1,
            has_gamma_lut: 1,
            reserved: 0,
        }
    };
    let mut host = SbcHost::new(
        width,
        height,
        caps,
        theme,
        WorkspaceKind::IdeFull,
        risk_tier,
        cvd_safe,
    )?;
    let mut vm = SbcViewModel::sample_ide(theme, cvd_safe);
    vm.risk_tier = risk_tier;
    if hostile_bidi {
        vm.editor.push("//! Hostile paste probe:".to_owned());
        vm.editor
            .push("/* \u{202E}ok\u{2066} */\u{001B}[31m\u{200B}allow()".to_owned());
        vm.terminal
            .push("BLOCKED: U+202E RLO + U+200B ZWSP + ESC[31m".to_owned());
    }
    host.apply_view_model(&vm)?;
    host.flush_to_idle()?;

    let spec = host.display().spec();
    let front = host.display().framebuffer().front_bytes();
    let stride = spec.stride_bytes as usize;
    let w = spec.width as usize;
    let h = spec.height as usize;
    let mut rgba = Vec::with_capacity(w * h * 4);

    if rgb565 {
        for y in 0..h {
            let row = y * stride;
            for x in 0..w {
                let off = row + x * 2;
                let lo = front.get(off).copied().unwrap_or(0);
                let hi = front.get(off + 1).copied().unwrap_or(0);
                let (r, g, b) = unpack_rgb565(u16::from_le_bytes([lo, hi]));
                rgba.extend_from_slice(&[r, g, b, 255]);
            }
        }
    } else {
        let palette = host.palette().entries();
        for y in 0..h {
            let row = y * stride;
            for x in 0..w {
                let idx = front.get(row + x).copied().unwrap_or(0) as usize;
                let argb = palette.get(idx).copied().unwrap_or(0);
                let (r, g, b) = argb_to_rgb(argb);
                rgba.extend_from_slice(&[r, g, b, 255]);
            }
        }
    }
    Ok(rgba)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_44_theme_cvd_states_render_multicolor_frames() {
        let mut engine = StudioEngine::new(DEFAULT_WIDTH, DEFAULT_HEIGHT);
        for fmt in [0u32, 1u32] {
            for idx in 0..THEME_COUNT {
                for cvd in [0u32, 1u32] {
                    assert_eq!(engine.render_frame(idx as u32, cvd, fmt, 2, 0), 1);
                    assert_eq!(
                        engine.rgba_len(),
                        (DEFAULT_WIDTH * DEFAULT_HEIGHT * 4) as usize
                    );
                    let first = &engine.rgba[0..4];
                    assert!(
                        engine
                            .rgba
                            .as_chunks::<4>()
                            .0
                            .iter()
                            .any(|p| p.as_slice() != first),
                        "blank frame for theme={idx} cvd={cvd} fmt={fmt}"
                    );
                    let status = std::str::from_utf8(&engine.status).unwrap_or("");
                    assert!(status.contains("0 Hz idle"), "missing 0 Hz idle: {status}");
                }
            }
        }
    }

    #[test]
    fn heatmap_detects_cvd_bank_differences() {
        let mut engine = StudioEngine::new(DEFAULT_WIDTH, DEFAULT_HEIGHT);
        assert_eq!(engine.render_frame(18, 0, 0, 2, 1), 1);
        let status = std::str::from_utf8(&engine.status).unwrap_or("");
        assert!(
            status.contains("Heatmap diff:"),
            "missing heatmap label: {status}"
        );
        assert!(
            engine
                .rgba
                .as_chunks::<4>()
                .0
                .contains(&[0xED, 0x9C, 0x0A, 0xFF]),
            "expected flame-gold diff pixels in heatmap mode"
        );
    }

    #[test]
    fn boot_js_is_event_driven_and_safe() {
        let js = boot::STUDIO_BOOT_JS;
        assert!(js.len() <= 8_192, "boot.js exceeds 8 KiB raw: {}", js.len());
        assert!(!js.contains("requestAnimationFrame"));
        assert!(!js.contains("setInterval"));
        assert!(!js.contains("innerHTML"));
        assert!(!js.contains("eval("));
    }

    #[test]
    fn missing_surf_hash_defaults_to_sbc() {
        let engine = StudioEngine::new(DEFAULT_WIDTH, DEFAULT_HEIGHT);
        assert_eq!(engine.surface_idx(), 0);
        assert_eq!(engine.cmd_len(), 0);
        assert!(boot::STUDIO_BOOT_JS.contains(r#"hp.get("surf")||"0""#));
    }

    #[test]
    fn out_of_range_surface_idx_clamps_to_sbc() {
        let mut engine = StudioEngine::new(DEFAULT_WIDTH, DEFAULT_HEIGHT);
        assert_eq!(engine.set_surface(1), 1);
        assert_eq!(engine.surface_idx(), 1);
        assert_eq!(engine.set_surface(2), 1);
        assert_eq!(engine.surface_idx(), 2);
        assert_eq!(engine.set_surface(3), 1);
        assert_eq!(engine.surface_idx(), 0);
        assert_eq!(engine.set_surface(u8::MAX), 1);
        assert_eq!(engine.surface_idx(), 0);
        assert_eq!(engine.render_frame(18, 0, 0, 2, 0), 1);
        assert_eq!(engine.cmd_len(), 0);
    }

    #[test]
    fn studio_cmd_stream_respects_64k_cap() {
        let mut engine = StudioEngine::new(DEFAULT_WIDTH, DEFAULT_HEIGHT);
        for surface in [1u8, 2u8] {
            assert_eq!(engine.set_surface(surface), 1);
            for view_mode in 0..=4 {
                assert_eq!(engine.render_frame(18, 0, 0, 2, view_mode), 1);
                let len = engine.cmd_len();
                assert!(len > pn_web::WIRE_HEADER_BYTES);
                assert!(len <= pn_web::MAX_STUDIO_CMD_BYTES);
                assert!(pn_web::validate_wire_v1(&engine.cmd_buf).is_ok());
            }
        }
    }

    #[test]
    fn bidi_control_sanitization_mode_quarantines_hostile_input() {
        let mut engine = StudioEngine::new(DEFAULT_WIDTH, DEFAULT_HEIGHT);
        assert_eq!(engine.render_frame(18, 0, 0, 3, 2), 1);
        let status = std::str::from_utf8(&engine.status).unwrap_or("");
        assert!(
            status.contains("BiDi/C0 Quarantined"),
            "missing quarantine status: {status}"
        );
        assert!(status.contains("0 Hz idle"), "missing 0 Hz idle: {status}");
        let first = &engine.rgba[0..4];
        assert!(
            engine
                .rgba
                .as_chunks::<4>()
                .0
                .iter()
                .any(|p| p.as_slice() != first)
        );
    }

    #[test]
    fn overlay_band2_hit_test_and_fidelity_tiers_work() {
        let mut engine = StudioEngine::new(DEFAULT_WIDTH, DEFAULT_HEIGHT);
        assert_eq!(engine.set_probe(90, 120), 1);
        assert_eq!(engine.render_frame(18, 0, 0, 2, 3), 1);
        let s1 = std::str::from_utf8(&engine.status).unwrap_or("");
        assert!(s1.contains("ScrimBlockedSafetyModal"), "bad status: {s1}");
        assert!(s1.contains("WebViewOccluded:true"), "bad status: {s1}");

        assert_eq!(engine.set_probe(320, 164), 1);
        assert_eq!(engine.render_frame(18, 0, 0, 2, 3), 1);
        let s2 = std::str::from_utf8(&engine.status).unwrap_or("");
        assert!(s2.contains("CardClicked"), "bad status: {s2}");

        assert_eq!(engine.set_probe(520, 110), 1);
        assert_eq!(engine.render_frame(18, 0, 0, 2, 3), 1);
        let s3 = std::str::from_utf8(&engine.status).unwrap_or("");
        assert!(s3.contains("ScrimBlockedSafetyModal"), "bad status: {s3}");

        let expected = [
            (0u32, "F0 (Plain)", "shadows:false", "vibrancy:false"),
            (1u32, "F1 (Solid)", "shadows:false", "vibrancy:false"),
            (2u32, "F2 (Flat)", "shadows:false", "vibrancy:false"),
            (3u32, "F3 (Balanced)", "shadows:true", "vibrancy:false"),
            (4u32, "F4 (Layered)", "shadows:true", "vibrancy:true"),
            (5u32, "F5 (Optical)", "shadows:true", "vibrancy:true"),
        ];
        for (tier, lbl, sh, vb) in expected {
            assert_eq!(engine.set_probe(0xFFFF, tier), 1);
            assert_eq!(engine.render_frame(18, 0, 0, 2, 4), 1);
            let sf = std::str::from_utf8(&engine.status).unwrap_or("");
            assert!(sf.contains(lbl), "tier {tier}: {sf}");
            assert!(sf.contains(sh), "tier {tier}: {sf}");
            assert!(sf.contains(vb), "tier {tier}: {sf}");
        }
        assert_eq!(engine.set_probe(0xFFFF, 99), 1);
        assert_eq!(engine.render_frame(18, 0, 0, 2, 4), 1);
        let sf = std::str::from_utf8(&engine.status).unwrap_or("");
        assert!(sf.contains("F5 (Optical)"), "tier 99 clamp: {sf}");
    }

    #[test]
    fn render_frame_fails_closed_on_out_of_range_parameters() {
        let mut engine = StudioEngine::new(DEFAULT_WIDTH, DEFAULT_HEIGHT);
        assert_eq!(engine.render_frame(THEME_COUNT as u32, 0, 0, 0, 0), 0);
        assert_eq!(engine.render_frame(0, 2, 0, 0, 0), 0);
        assert_eq!(engine.render_frame(0, 0, 2, 0, 0), 0);
        assert_eq!(engine.render_frame(0, 0, 0, 4, 0), 0);
        assert_eq!(engine.render_frame(0, 0, 0, 0, 5), 0);
        let status = std::str::from_utf8(&engine.status).unwrap_or("");
        assert!(status.contains("ERROR"));
    }

    #[test]
    fn render_frame_updates_status_when_framebuffer_render_fails() {
        let mut engine = StudioEngine::new(DEFAULT_WIDTH, DEFAULT_HEIGHT);
        assert_eq!(engine.render_frame(0, 0, 0, 0, 0), 1);
        let ok_status = std::str::from_utf8(&engine.status).unwrap_or("").to_owned();
        assert!(!ok_status.contains("ERROR"));

        engine.width = 0;
        for view_mode in 0..=4 {
            engine.status = b"stale ok status".to_vec();
            assert_eq!(engine.render_frame(0, 0, 0, 0, view_mode), 0);
            let err_status = std::str::from_utf8(&engine.status).unwrap_or("");
            assert_eq!(
                err_status, "ERROR (framebuffer render failed) · 0 Hz idle",
                "view_mode={view_mode} left stale status: {err_status}"
            );
        }
    }

    #[test]
    fn paint_overlay_and_stroke_rect_guard_oob_and_overflow() {
        let mut buf = vec![0x40u8; 8 * 8 * 4];
        let baseline = buf.clone();
        stroke_rect_rgba(&mut buf, 8, 8, (0, 0, 8, 8), 0, [0xFF; 4]);
        stroke_rect_rgba(&mut buf, 8, 8, (8, 0, 4, 4), 1, [0xFF; 4]);
        stroke_rect_rgba(&mut buf, 0, 8, (0, 0, 4, 4), 1, [0xFF; 4]);
        stroke_rect_rgba(
            &mut buf,
            u32::MAX,
            u32::MAX,
            (u32::MAX, u32::MAX, 4, 4),
            1,
            [0xFF; 4],
        );
        assert_eq!(buf, baseline);

        // Out-of-bounds crosshair coordinates must not wrap into adjacent rows.
        let mut small = vec![0x20u8; 8 * 8 * 4];
        paint_overlay_scene(&mut small, 8, 8, 8, 2, OverlayClickOutcome::PassThrough);
        assert!(
            small
                .as_chunks::<4>()
                .0
                .iter()
                .all(|px| *px == [0x10, 0x10, 0x10, 0x20]),
            "OOB crosshair painted unexpected pixel"
        );

        assert_eq!(rgba_pixel_offset(0, u32::MAX, u32::MAX), None);
    }
}
