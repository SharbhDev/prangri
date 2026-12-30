//! Hairline rules, IME underlines, and the clipped Bresenham walk.

use pn_core::Rect;

use super::SoftwareCompositor;

impl SoftwareCompositor {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_line(
        &mut self,
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        argb: u32,
        clip: Rect,
        rounded_clips: &[(Rect, u16)],
        damage: &[Rect],
    ) {
        if (argb >> 24) == 0 {
            return;
        }
        let x0 = i64::from(x0);
        let y0 = i64::from(y0);
        let tx = i64::from(x1);
        let ty = i64::from(y1);
        let dx = (tx - x0).abs();
        let sx = if x0 < tx { 1i64 } else { -1i64 };
        let dy = -(ty - y0).abs();
        let sy = if y0 < ty { 1i64 } else { -1i64 };
        // Skip the steps before the clip span, so a start far off-screen still
        // reaches the visible pixels. The step cap stays as a DoS backstop.
        let Some(span) = clip_line_span(x0, y0, tx, ty, clip) else {
            return;
        };
        let LineSpan {
            mut cx,
            mut cy,
            mut err,
            steps,
        } = span;
        let max_steps = steps.min(16_384);
        for _ in 0..max_steps {
            if let (Ok(px), Ok(py)) = (i32::try_from(cx), i32::try_from(cy)) {
                self.write_pixel(px, py, argb, clip, rounded_clips, damage);
            }
            if cx == tx && cy == ty {
                break;
            }
            let e2 = err.saturating_mul(2);
            if e2 >= dy {
                err += dy;
                cx += sx;
            }
            if e2 <= dx {
                err += dx;
                cy += sy;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_ime_underline(
        &mut self,
        x: i32,
        y: i32,
        width: u32,
        argb: u32,
        dashed: bool,
        clip: Rect,
        rounded_clips: &[(Rect, u16)],
        damage: &[Rect],
    ) {
        if width == 0 || clip.width == 0 || clip.height == 0 || (argb >> 24) == 0 {
            return;
        }
        let y_i64 = i64::from(y);
        let clip_y0 = i64::from(clip.y);
        let clip_y1 = clip_y0 + i64::from(clip.height);
        if y_i64 + 1 < clip_y0 || y_i64 >= clip_y1 {
            return;
        }
        let x_i64 = i64::from(x);
        let start_x = x_i64.max(i64::from(clip.x));
        let end_x = (x_i64 + i64::from(width)).min(i64::from(clip.x) + i64::from(clip.width));
        if start_x >= end_x {
            return;
        }
        let y_next = y.checked_add(1);
        for px_i64 in start_x..end_x {
            let dx = (px_i64 - x_i64) as u64;
            if dashed && (dx / 4) % 2 == 1 {
                continue;
            }
            let Ok(px) = i32::try_from(px_i64) else {
                continue;
            };
            self.write_pixel(px, y, argb, clip, rounded_clips, damage);
            if let Some(y1) = y_next {
                self.write_pixel(px, y1, argb, clip, rounded_clips, damage);
            }
        }
    }
}

/// Bresenham walk state at the first step inside the clip span.
struct LineSpan {
    cx: i64,
    cy: i64,
    err: i64,
    /// Number of steps whose major-axis coordinate lies inside the clip span.
    steps: i64,
}

/// Returns the walk state of `draw_line` at the first step whose major-axis
/// coordinate lies inside `clip`. The walk runs from `(x0, y0)` to `(x1, y1)`.
/// The result also holds the number of steps that stay inside that span.
/// Returns `None` when no step reaches the span.
///
/// The closed form reproduces the walk exactly, so a clipped start paints the
/// same pixels as the unclipped walk would paint on the visible part.
fn clip_line_span(x0: i64, y0: i64, x1: i64, y1: i64, clip: Rect) -> Option<LineSpan> {
    let dx = (x1 - x0).abs();
    let ady = (y1 - y0).abs();
    let x_major = dx >= ady;
    let (amajor, aminor) = if x_major { (dx, ady) } else { (ady, dx) };
    let (m0, m1, span_lo, span_len) = if x_major {
        (x0, x1, i64::from(clip.x), i64::from(clip.width))
    } else {
        (y0, y1, i64::from(clip.y), i64::from(clip.height))
    };
    if span_len == 0 {
        return None;
    }
    let span_hi = span_lo + span_len - 1;
    let (k_lo, k_hi) = if m0 <= m1 {
        (span_lo - m0, span_hi - m0)
    } else {
        (m0 - span_hi, m0 - span_lo)
    };
    let k_lo = k_lo.max(0);
    let k_hi = k_hi.min(amajor);
    if k_lo > k_hi {
        return None;
    }
    let steps = k_hi - k_lo + 1;
    if k_lo == 0 {
        // The start already lies inside the span. This return also keeps an
        // `amajor == 0` point away from the division below.
        return Some(LineSpan {
            cx: x0,
            cy: y0,
            err: dx - ady,
            steps,
        });
    }
    let sx = if x0 < x1 { 1i64 } else { -1i64 };
    let sy = if y0 < y1 { 1i64 } else { -1i64 };
    let k = i128::from(k_lo);
    let dx_w = i128::from(dx);
    let ady_w = i128::from(ady);
    // Minor-axis steps after `k_lo` major-axis steps; ties round toward the end.
    let minor_steps = (2 * i128::from(aminor) * k + i128::from(amajor)) / (2 * i128::from(amajor));
    let err = if x_major {
        dx_w - ady_w * (k + 1) + dx_w * minor_steps
    } else {
        dx_w - ady_w + dx_w * k - ady_w * minor_steps
    };
    let minor_steps = i64::try_from(minor_steps).ok()?;
    let err = i64::try_from(err).ok()?;
    let (cx, cy) = if x_major {
        (x0 + k_lo * sx, y0 + minor_steps * sy)
    } else {
        (x0 + minor_steps * sx, y0 + k_lo * sy)
    };
    Some(LineSpan { cx, cy, err, steps })
}
