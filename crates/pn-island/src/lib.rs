#![forbid(unsafe_code)]
//! Pure-Rust event-driven WASM studio engine wrapping `pn-sbc`.

pub mod boot;

use pn_sbc::{
    ALL_THEMES, DisplaySurface, PlaneCaps, RiskTier, SbcHost, SbcHostError, SbcThemeId,
    SbcViewModel, THEME_COUNT, WorkspaceKind, argb_to_rgb, contrast_ratio,
    quantized_contrast_ratio, sanitize_paste_bytes, theme_swatches, unpack_rgb565,
};

pub const DEFAULT_WIDTH: u32 = 640;
pub const DEFAULT_HEIGHT: u32 = 360;

/// Event-driven studio renderer producing tight RGBA8 frames and a UTF-8 status line.
#[derive(Debug, Clone)]
pub struct StudioEngine {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
    status: Vec<u8>,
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
            status: Vec::new(),
        }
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
            self.status = "ERROR (unsupported theme_idx) · 0 Hz idle"
                .as_bytes()
                .to_vec();
            return 0;
        }
        let theme = ALL_THEMES[theme_idx as usize];
        if cvd_safe > 1 || format_mode > 1 || view_mode > 2 {
            self.status = "ERROR (unsupported render flag) · 0 Hz idle"
                .as_bytes()
                .to_vec();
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
                self.status = "ERROR (unsupported risk_idx) · 0 Hz idle"
                    .as_bytes()
                    .to_vec();
                return 0;
            }
        };
        let fmt_label = if rgb565 { "RGB565" } else { "C8-PLTE" };

        let (pixels, diff_count, bidi_blocked) = if view_mode == 0 {
            match render_sbc_rgba(self.width, self.height, theme, cvd, rgb565, risk, false) {
                Ok(buf) => (buf, None, false),
                Err(_) => return 0,
            }
        } else if view_mode == 2 {
            let hostile = "/* \u{202E}ok\u{2066} */\u{001B}[31m\u{200B}allow()";
            let blocked = sanitize_paste_bytes(hostile.as_bytes()).is_err();
            match render_sbc_rgba(self.width, self.height, theme, cvd, rgb565, risk, true) {
                Ok(buf) => (buf, None, blocked),
                Err(_) => return 0,
            }
        } else {
            let normal =
                match render_sbc_rgba(self.width, self.height, theme, false, rgb565, risk, false) {
                    Ok(buf) => buf,
                    Err(_) => return 0,
                };
            let safe =
                match render_sbc_rgba(self.width, self.height, theme, true, rgb565, risk, false) {
                    Ok(buf) => buf,
                    Err(_) => return 0,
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

    #[must_use]
    pub fn rgba_ptr(&self) -> *const u8 {
        self.rgba.as_ptr()
    }

    #[must_use]
    pub fn rgba_len(&self) -> usize {
        self.rgba.len()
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
        assert!(js.len() < 4096, "boot.js exceeds 4 KiB raw: {}", js.len());
        assert!(!js.contains("requestAnimationFrame"));
        assert!(!js.contains("setInterval"));
        assert!(!js.contains("innerHTML"));
        assert!(!js.contains("eval("));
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
    fn render_frame_fails_closed_on_out_of_range_parameters() {
        let mut engine = StudioEngine::new(DEFAULT_WIDTH, DEFAULT_HEIGHT);
        assert_eq!(engine.render_frame(THEME_COUNT as u32, 0, 0, 0, 0), 0);
        assert_eq!(engine.render_frame(0, 2, 0, 0, 0), 0);
        assert_eq!(engine.render_frame(0, 0, 2, 0, 0), 0);
        assert_eq!(engine.render_frame(0, 0, 0, 4, 0), 0);
        assert_eq!(engine.render_frame(0, 0, 0, 0, 3), 0);
        let status = std::str::from_utf8(&engine.status).unwrap_or("");
        assert!(status.contains("ERROR"));
    }
}
