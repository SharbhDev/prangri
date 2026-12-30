//! Pixel, overlay, and framebuffer paint helpers.

use super::*;

pub(super) fn with_alpha_bps(rgb_argb: u32, alpha_bps: u16) -> u32 {
    let alpha = ((u32::from(alpha_bps) * 255 + 5_000) / 10_000).min(255);
    (alpha << 24) | (rgb_argb & 0x00FF_FFFF)
}

pub(super) fn rgba_pixel_offset(x: u32, y: u32, w: u32) -> Option<usize> {
    let idx = usize::try_from(y)
        .ok()?
        .checked_mul(usize::try_from(w).ok()?)?
        .checked_add(usize::try_from(x).ok()?)?;
    idx.checked_mul(4)
}

pub(super) fn put_rgba_pixel(buf: &mut [u8], w: u32, x: u32, y: u32, color: [u8; 4]) {
    if let Some(off) = rgba_pixel_offset(x, y, w)
        && let Some(end) = off.checked_add(4)
        && let Some(slot) = buf.get_mut(off..end)
    {
        slot.copy_from_slice(&color);
    }
}

pub(super) fn stroke_rect_rgba(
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

pub(super) fn paint_overlay_scene(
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

pub(super) fn paint_fidelity_treatment(buf: &mut [u8], w: u32, h: u32, prof: FidelityProfile) {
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

pub(super) fn render_sbc_rgba(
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
