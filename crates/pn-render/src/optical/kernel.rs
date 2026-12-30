//! CPU Dual Kawase sampling kernel and surface scissor clipping.

use pn_core::Rect;

pub(super) fn clip_rect_to_surface(rect: Rect, width: u32, height: u32) -> Option<Rect> {
    if rect.width == 0 || rect.height == 0 || width == 0 || height == 0 {
        return None;
    }
    let x0 = i64::from(rect.x).max(0);
    let y0 = i64::from(rect.y).max(0);
    let x1 = (i64::from(rect.x) + i64::from(rect.width)).min(i64::from(width));
    let y1 = (i64::from(rect.y) + i64::from(rect.height)).min(i64::from(height));
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    Some(Rect::new(
        x0 as i32,
        y0 as i32,
        (x1 - x0) as u32,
        (y1 - y0) as u32,
    ))
}

#[inline]
fn sample_rgb(buf: &[u8], w: u32, h: u32, x: i32, y: i32) -> [u32; 3] {
    let cx = x.clamp(0, w.saturating_sub(1) as i32) as usize;
    let cy = y.clamp(0, h.saturating_sub(1) as i32) as usize;
    let idx = (cy * (w as usize) + cx) * 4;
    if idx + 2 >= buf.len() {
        return [0, 0, 0];
    }
    [
        u32::from(buf[idx]),
        u32::from(buf[idx + 1]),
        u32::from(buf[idx + 2]),
    ]
}

#[inline]
fn sample_surface_scissor_rgb(
    surface: &[u8],
    surf_w: u32,
    scissor: Rect,
    local_x: i32,
    local_y: i32,
) -> [u32; 3] {
    let lx = local_x.clamp(0, scissor.width.saturating_sub(1) as i32);
    let ly = local_y.clamp(0, scissor.height.saturating_sub(1) as i32);
    let sx = (scissor.x + lx).max(0) as usize;
    let sy = (scissor.y + ly).max(0) as usize;
    let idx = (sy * (surf_w as usize) + sx) * 4;
    if idx + 2 >= surface.len() {
        return [0, 0, 0];
    }
    [
        u32::from(surface[idx]),
        u32::from(surface[idx + 1]),
        u32::from(surface[idx + 2]),
    ]
}

#[allow(clippy::too_many_arguments)]
pub(super) fn run_dual_kawase_rgba8(
    surface: &mut [u8],
    surf_w: u32,
    _surf_h: u32,
    scissor: Rect,
    half_buf: &mut [u8],
    half_dims: (u32, u32),
    quarter_buf: &mut [u8],
    quarter_dims: (u32, u32),
    theme_scrim_argb: u32,
) -> u64 {
    let (hw, hh) = half_dims;
    let (qw, qh) = quarter_dims;

    // Pass 1: 5-tap Dual Kawase downsample surface[scissor] -> half_res.
    for dy in 0..hh {
        let sy = (dy as i32) * 2;
        for dx in 0..hw {
            let sx = (dx as i32) * 2;
            let c = sample_surface_scissor_rgb(surface, surf_w, scissor, sx, sy);
            let tl = sample_surface_scissor_rgb(surface, surf_w, scissor, sx - 1, sy - 1);
            let tr = sample_surface_scissor_rgb(surface, surf_w, scissor, sx + 1, sy - 1);
            let bl = sample_surface_scissor_rgb(surface, surf_w, scissor, sx - 1, sy + 1);
            let br = sample_surface_scissor_rgb(surface, surf_w, scissor, sx + 1, sy + 1);
            let idx = ((dy as usize) * (hw as usize) + (dx as usize)) * 4;
            if idx + 3 < half_buf.len() {
                half_buf[idx] = ((c[0] * 4 + tl[0] + tr[0] + bl[0] + br[0] + 4) / 8) as u8;
                half_buf[idx + 1] = ((c[1] * 4 + tl[1] + tr[1] + bl[1] + br[1] + 4) / 8) as u8;
                half_buf[idx + 2] = ((c[2] * 4 + tl[2] + tr[2] + bl[2] + br[2] + 4) / 8) as u8;
                half_buf[idx + 3] = 255;
            }
        }
    }

    // Pass 2: 5-tap Dual Kawase downsample half_res -> quarter_res.
    for dy in 0..qh {
        let sy = (dy as i32) * 2;
        for dx in 0..qw {
            let sx = (dx as i32) * 2;
            let c = sample_rgb(half_buf, hw, hh, sx, sy);
            let tl = sample_rgb(half_buf, hw, hh, sx - 1, sy - 1);
            let tr = sample_rgb(half_buf, hw, hh, sx + 1, sy - 1);
            let bl = sample_rgb(half_buf, hw, hh, sx - 1, sy + 1);
            let br = sample_rgb(half_buf, hw, hh, sx + 1, sy + 1);
            let idx = ((dy as usize) * (qw as usize) + (dx as usize)) * 4;
            if idx + 3 < quarter_buf.len() {
                quarter_buf[idx] = ((c[0] * 4 + tl[0] + tr[0] + bl[0] + br[0] + 4) / 8) as u8;
                quarter_buf[idx + 1] = ((c[1] * 4 + tl[1] + tr[1] + bl[1] + br[1] + 4) / 8) as u8;
                quarter_buf[idx + 2] = ((c[2] * 4 + tl[2] + tr[2] + bl[2] + br[2] + 4) / 8) as u8;
                quarter_buf[idx + 3] = 255;
            }
        }
    }

    // Pass 3: 8-tap Dual Kawase upsample quarter_res -> half_res.
    for dy in 0..hh {
        let sy = (dy / 2) as i32;
        for dx in 0..hw {
            let sx = (dx / 2) as i32;
            let s1 = sample_rgb(quarter_buf, qw, qh, sx - 2, sy);
            let s2 = sample_rgb(quarter_buf, qw, qh, sx - 1, sy + 1);
            let s3 = sample_rgb(quarter_buf, qw, qh, sx, sy + 2);
            let s4 = sample_rgb(quarter_buf, qw, qh, sx + 1, sy + 1);
            let s5 = sample_rgb(quarter_buf, qw, qh, sx + 2, sy);
            let s6 = sample_rgb(quarter_buf, qw, qh, sx + 1, sy - 1);
            let s7 = sample_rgb(quarter_buf, qw, qh, sx, sy - 2);
            let s8 = sample_rgb(quarter_buf, qw, qh, sx - 1, sy - 1);
            let idx = ((dy as usize) * (hw as usize) + (dx as usize)) * 4;
            if idx + 3 < half_buf.len() {
                half_buf[idx] = ((s1[0]
                    + s2[0] * 2
                    + s3[0]
                    + s4[0] * 2
                    + s5[0]
                    + s6[0] * 2
                    + s7[0]
                    + s8[0] * 2
                    + 6)
                    / 12) as u8;
                half_buf[idx + 1] = ((s1[1]
                    + s2[1] * 2
                    + s3[1]
                    + s4[1] * 2
                    + s5[1]
                    + s6[1] * 2
                    + s7[1]
                    + s8[1] * 2
                    + 6)
                    / 12) as u8;
                half_buf[idx + 2] = ((s1[2]
                    + s2[2] * 2
                    + s3[2]
                    + s4[2] * 2
                    + s5[2]
                    + s6[2] * 2
                    + s7[2]
                    + s8[2] * 2
                    + 6)
                    / 12) as u8;
                half_buf[idx + 3] = 255;
            }
        }
    }

    // Pass 4: 8-tap Dual Kawase upsample half_res -> surface[scissor] + opaque scrim composite.
    let sa = (theme_scrim_argb >> 24) & 0xFF;
    let sr = (theme_scrim_argb >> 16) & 0xFF;
    let sg = (theme_scrim_argb >> 8) & 0xFF;
    let sb = theme_scrim_argb & 0xFF;
    let inv = 255 - sa;
    let mut composited = 0u64;

    for ly in 0..scissor.height {
        let sy = (ly / 2) as i32;
        let py = (scissor.y + ly as i32) as usize;
        for lx in 0..scissor.width {
            let sx = (lx / 2) as i32;
            let px = (scissor.x + lx as i32) as usize;
            let s1 = sample_rgb(half_buf, hw, hh, sx - 2, sy);
            let s2 = sample_rgb(half_buf, hw, hh, sx - 1, sy + 1);
            let s3 = sample_rgb(half_buf, hw, hh, sx, sy + 2);
            let s4 = sample_rgb(half_buf, hw, hh, sx + 1, sy + 1);
            let s5 = sample_rgb(half_buf, hw, hh, sx + 2, sy);
            let s6 = sample_rgb(half_buf, hw, hh, sx + 1, sy - 1);
            let s7 = sample_rgb(half_buf, hw, hh, sx, sy - 2);
            let s8 = sample_rgb(half_buf, hw, hh, sx - 1, sy - 1);
            let br =
                (s1[0] + s2[0] * 2 + s3[0] + s4[0] * 2 + s5[0] + s6[0] * 2 + s7[0] + s8[0] * 2 + 6)
                    / 12;
            let bg =
                (s1[1] + s2[1] * 2 + s3[1] + s4[1] * 2 + s5[1] + s6[1] * 2 + s7[1] + s8[1] * 2 + 6)
                    / 12;
            let bb =
                (s1[2] + s2[2] * 2 + s3[2] + s4[2] * 2 + s5[2] + s6[2] * 2 + s7[2] + s8[2] * 2 + 6)
                    / 12;
            let out_r = ((sr * sa + br * inv + 127) / 255) as u8;
            let out_g = ((sg * sa + bg * inv + 127) / 255) as u8;
            let out_b = ((sb * sa + bb * inv + 127) / 255) as u8;
            let idx = (py * (surf_w as usize) + px) * 4;
            if idx + 3 < surface.len() {
                surface[idx] = out_r;
                surface[idx + 1] = out_g;
                surface[idx + 2] = out_b;
                // Root swapchains remain opaque even during F5 modal blur (`ADR-0021`).
                surface[idx + 3] = 255;
                composited = composited.saturating_add(1);
            }
        }
    }

    composited
}
