//! Static WGSL `GlyphGrid` shader contract and instanced byte packing (zero `wgpu`/`naga`).

use pn_core::{DisplayOp, SrxDisplayList};

/// Maximum allowed byte length for the static `GlyphGrid` WGSL source (`8 KiB`).
pub const MAX_WGSL_BYTES: usize = 8 * 1024;

/// Encoded byte size of one [`GlyphInstance`] record.
pub const GLYPH_INSTANCE_BYTES: usize = 32;

/// Hard cap on total [`GlyphInstance`] records packed from one display list.
pub const MAX_PACKED_GLYPH_INSTANCES: usize = 65_536;

/// Static vertex and fragment WGSL shader for instanced monospace `GlyphGrid` rendering.
///
/// Contains zero compute shaders and requires zero runtime `naga` translation.
pub const GLYPH_GRID_WGSL: &str = r#"
struct Viewport {
    size_px: vec2<f32>,
    atlas_grid: vec2<f32>,
};

@group(0) @binding(0) var<uniform> viewport: Viewport;

struct VertexOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) @interpolate(flat) fg_argb: u32,
    @location(2) @interpolate(flat) bg_argb: u32,
};

fn unpack_argb(packed: u32) -> vec4<f32> {
    let a = f32((packed >> 24u) & 0xFFu) / 255.0;
    let r = f32((packed >> 16u) & 0xFFu) / 255.0;
    let g = f32((packed >> 8u) & 0xFFu) / 255.0;
    let b = f32(packed & 0xFFu) / 255.0;
    return vec4<f32>(r, g, b, a);
}

@vertex
fn vs_main(
    @builtin(vertex_index) vid: u32,
    @location(0) cell_pos: vec2<f32>,
    @location(1) cell_size: vec2<f32>,
    @location(2) atlas_uv: vec2<f32>,
    @location(3) fg_argb: u32,
    @location(4) bg_argb: u32,
) -> VertexOut {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 0.0),
        vec2<f32>(0.0, 1.0),
        vec2<f32>(0.0, 1.0),
        vec2<f32>(1.0, 0.0),
        vec2<f32>(1.0, 1.0),
    );
    let corner = corners[vid];
    let px = cell_pos + corner * cell_size;
    let ndc_x = (px.x / max(viewport.size_px.x, 1.0)) * 2.0 - 1.0;
    let ndc_y = 1.0 - (px.y / max(viewport.size_px.y, 1.0)) * 2.0;

    var out: VertexOut;
    out.pos = vec4<f32>(ndc_x, ndc_y, 0.0, 1.0);
    out.uv = atlas_uv + corner / max(viewport.atlas_grid, vec2<f32>(1.0, 1.0));
    out.fg_argb = fg_argb;
    out.bg_argb = bg_argb;
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let bg = unpack_argb(in.bg_argb);
    let fg = unpack_argb(in.fg_argb);
    let edge = step(0.1, in.uv.x) * step(0.1, in.uv.y);
    return mix(bg, fg, edge * 0.0);
}
"#;

/// Packed GPU instance record for one monospace glyph cell (`32` bytes little-endian).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlyphInstance {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub atlas_u: f32,
    pub atlas_v: f32,
    pub fg_argb: u32,
    pub bg_argb: u32,
}

impl GlyphInstance {
    /// Serializes this instance into `32` deterministic little-endian bytes with zero `unsafe`.
    #[must_use]
    pub fn to_le_bytes(&self) -> [u8; GLYPH_INSTANCE_BYTES] {
        let mut out = [0u8; GLYPH_INSTANCE_BYTES];
        out[0..4].copy_from_slice(&self.x.to_le_bytes());
        out[4..8].copy_from_slice(&self.y.to_le_bytes());
        out[8..12].copy_from_slice(&self.w.to_le_bytes());
        out[12..16].copy_from_slice(&self.h.to_le_bytes());
        out[16..20].copy_from_slice(&self.atlas_u.to_le_bytes());
        out[20..24].copy_from_slice(&self.atlas_v.to_le_bytes());
        out[24..28].copy_from_slice(&self.fg_argb.to_le_bytes());
        out[28..32].copy_from_slice(&self.bg_argb.to_le_bytes());
        out
    }
}

fn contains_wgsl_attribute(src: &str, name: &str) -> bool {
    let mut rest = src;
    while let Some(pos) = rest.find('@') {
        let after = rest[pos + 1..].trim_start_matches(|c: char| c.is_ascii_whitespace());
        if let Some(tail) = after.strip_prefix(name) {
            let boundary_ok = tail
                .chars()
                .next()
                .is_none_or(|c| !c.is_ascii_alphanumeric() && c != '_');
            if boundary_ok {
                return true;
            }
        }
        rest = &rest[pos + 1..];
    }
    false
}

/// Validates that WGSL source is non-empty, within [`MAX_WGSL_BYTES`], free of
/// control/NUL bytes, has vertex and fragment entry points, and contains zero compute shaders.
#[must_use]
pub fn validate_wgsl_static_contract(src: &str) -> bool {
    if src.is_empty() || src.len() > MAX_WGSL_BYTES {
        return false;
    }
    if src
        .chars()
        .any(|c| c.is_ascii_control() && !matches!(c, '\n' | '\r' | '\t'))
    {
        return false;
    }
    contains_wgsl_attribute(src, "vertex")
        && contains_wgsl_attribute(src, "fragment")
        && !contains_wgsl_attribute(src, "compute")
}

/// Extracts shelf-packed [`GlyphInstance`] records from all `DisplayOp::GlyphSlab` entries.
///
/// Returns an empty vector if `atlas_cols == 0` or `atlas_rows == 0`.
#[must_use]
pub fn pack_glyph_instances(
    list: &SrxDisplayList,
    atlas_cols: u32,
    atlas_rows: u32,
) -> Vec<GlyphInstance> {
    if atlas_cols == 0 || atlas_rows == 0 {
        return Vec::new();
    }
    let atlas_capacity = u64::from(atlas_cols).saturating_mul(u64::from(atlas_rows));
    let inv_cols = 1.0_f32 / (atlas_cols as f32);
    let inv_rows = 1.0_f32 / (atlas_rows as f32);
    let mut out = Vec::new();

    for tagged in list.ops() {
        let DisplayOp::GlyphSlab {
            rect,
            cols,
            rows,
            cell_w,
            cell_h,
            fg_argb,
            bg_argb,
            glyph_offset,
            glyph_len,
        } = tagged.op
        else {
            continue;
        };

        let remaining = MAX_PACKED_GLYPH_INSTANCES.saturating_sub(out.len());
        if remaining == 0 {
            break;
        }
        let grid_cells = usize::from(cols).saturating_mul(usize::from(rows));
        let count = grid_cells.min(glyph_len as usize).min(remaining);
        let cols_usize = usize::from(cols);
        if cols_usize == 0 || count == 0 {
            continue;
        }

        let base_x = rect.x as f32;
        let base_y = rect.y as f32;
        let w = f32::from(cell_w);
        let h = f32::from(cell_h);

        for i in 0..count {
            let row = i / cols_usize;
            let col = i % cols_usize;
            let slot = (u64::from(glyph_offset).saturating_add(i as u64)) % atlas_capacity;
            let atlas_x = (slot % u64::from(atlas_cols)) as f32;
            let atlas_y = (slot / u64::from(atlas_cols)) as f32;

            out.push(GlyphInstance {
                x: base_x + (col as f32) * w,
                y: base_y + (row as f32) * h,
                w,
                h,
                atlas_u: atlas_x * inv_cols,
                atlas_v: atlas_y * inv_rows,
                fg_argb,
                bg_argb,
            });
        }
    }

    out
}

/// Encodes a slice of [`GlyphInstance`] records into contiguous little-endian bytes.
#[must_use]
pub fn encode_instance_bytes(instances: &[GlyphInstance]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(instances.len().saturating_mul(GLYPH_INSTANCE_BYTES));
    for inst in instances {
        bytes.extend_from_slice(&inst.to_le_bytes());
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;
    use pn_core::{Rect, RenderBand};

    #[test]
    fn wgsl_contract_rejects_spaced_compute_attribute_and_nul_bytes() {
        assert!(validate_wgsl_static_contract(GLYPH_GRID_WGSL));
        let spaced = format!("{GLYPH_GRID_WGSL}\n@   compute fn evil() {{}}");
        assert!(!validate_wgsl_static_contract(&spaced));
        let with_nul = format!("{GLYPH_GRID_WGSL}\0");
        assert!(!validate_wgsl_static_contract(&with_nul));
    }

    #[test]
    fn pack_glyph_instances_caps_huge_slab_to_prevent_oom() {
        let mut list = SrxDisplayList::new();
        let res = list.push(
            RenderBand::GlyphGrid,
            DisplayOp::GlyphSlab {
                rect: Rect::new(0, 0, 800, 600),
                cols: u16::MAX,
                rows: u16::MAX,
                cell_w: 8,
                cell_h: 16,
                fg_argb: 0xFFFF_FFFF,
                bg_argb: 0xFF00_0000,
                glyph_offset: 0,
                glyph_len: u32::MAX,
            },
        );
        assert!(res.is_ok());
        let packed = pack_glyph_instances(&list, 16, 16);
        assert_eq!(packed.len(), MAX_PACKED_GLYPH_INSTANCES);
    }
}
