//! Clip coverage and rectangle math shared by the rasterizers.

use pn_core::Rect;

use crate::sdf::{self, mul_cov};

pub(super) fn rounded_clip_coverage(x: i32, y: i32, clips: &[(Rect, u16)], sdf_aa: bool) -> u8 {
    let mut cov = 255u8;
    for &(rect, radius_px) in clips {
        let c = sdf::rounded_rect_coverage(x, y, rect, radius_px, sdf_aa);
        cov = mul_cov(cov, c);
        if cov == 0 {
            return 0;
        }
    }
    cov
}

pub(super) fn point_in_rect(x: i32, y: i32, rect: Rect) -> bool {
    rect.contains(x, y)
}

pub(super) fn rect_covers(outer: Rect, inner: Rect) -> bool {
    if inner.width == 0 || inner.height == 0 {
        return true;
    }
    if outer.width == 0 || outer.height == 0 {
        return false;
    }
    let ox0 = i64::from(outer.x);
    let oy0 = i64::from(outer.y);
    let ox1 = ox0 + i64::from(outer.width);
    let oy1 = oy0 + i64::from(outer.height);
    let ix0 = i64::from(inner.x);
    let iy0 = i64::from(inner.y);
    let ix1 = ix0 + i64::from(inner.width);
    let iy1 = iy0 + i64::from(inner.height);
    ox0 <= ix0 && oy0 <= iy0 && ox1 >= ix1 && oy1 >= iy1
}

pub(super) fn rects_pairwise_disjoint(rects: &[Rect]) -> bool {
    for (i, &a) in rects.iter().enumerate() {
        for &b in &rects[i + 1..] {
            let inter = intersect_rect(a, b);
            if inter.width > 0 && inter.height > 0 {
                return false;
            }
        }
    }
    true
}

pub(super) fn intersect_rect(a: Rect, b: Rect) -> Rect {
    let x0 = i64::from(a.x).max(i64::from(b.x));
    let y0 = i64::from(a.y).max(i64::from(b.y));
    let x1 = (i64::from(a.x) + i64::from(a.width)).min(i64::from(b.x) + i64::from(b.width));
    let y1 = (i64::from(a.y) + i64::from(a.height)).min(i64::from(b.y) + i64::from(b.height));
    let rx = i32::try_from(x0).unwrap_or(if x0 < 0 { i32::MIN } else { i32::MAX });
    let ry = i32::try_from(y0).unwrap_or(if y0 < 0 { i32::MIN } else { i32::MAX });
    if x1 <= x0 || y1 <= y0 {
        Rect::new(rx, ry, 0, 0)
    } else {
        let w = u32::try_from(x1 - x0).unwrap_or(u32::MAX);
        let h = u32::try_from(y1 - y0).unwrap_or(u32::MAX);
        Rect::new(rx, ry, w, h)
    }
}

#[cfg(test)]
pub(super) fn rect_distance_axis(v: i32, start: i32, end_excl: i32) -> i32 {
    let dist = if v < start {
        i64::from(start) - i64::from(v)
    } else if v >= end_excl {
        i64::from(v) - i64::from(end_excl) + 1
    } else {
        0
    };
    i32::try_from(dist).unwrap_or(i32::MAX)
}

#[cfg(test)]
pub(super) fn rect_distance_axis_span(v: i32, start: i32, span: u32) -> i32 {
    let start_i64 = i64::from(start);
    let end_excl = start_i64 + i64::from(span);
    let v_i64 = i64::from(v);
    let dist = if v_i64 < start_i64 {
        start_i64 - v_i64
    } else if v_i64 >= end_excl {
        v_i64 - end_excl + 1
    } else {
        0
    };
    i32::try_from(dist).unwrap_or(i32::MAX)
}
