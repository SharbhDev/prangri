//! Static WGSL `GlyphGrid` shader contract and instanced byte packing (zero `wgpu`/`naga`).

use pn_core::{DisplayOp, SrxDisplayList};
use pn_render::{FALLBACK_GLYPH, GLYPH_HEIGHT, GLYPH_WIDTH, glyph_8x16};

/// Maximum allowed byte length for the static `GlyphGrid` WGSL source (`8 KiB`).
pub const MAX_WGSL_BYTES: usize = 8 * 1024;

/// Encoded byte size of one [`GlyphInstance`] record.
pub const GLYPH_INSTANCE_BYTES: usize = 32;

/// Hard cap on total [`GlyphInstance`] records packed from one display list.
pub const MAX_PACKED_GLYPH_INSTANCES: usize = 65_536;

/// Columns in the built-in ASCII `8x16` font atlas (`96` slots total: `0x20..=0x7E` + fallback).
pub const FONT_ATLAS_COLS: u32 = 16;

/// Rows in the built-in ASCII `8x16` font atlas.
pub const FONT_ATLAS_ROWS: u32 = 6;

/// Packed 1-bit monochrome ROM size for `96` clean-room `8x16` glyphs (`1,536 B < 2 KiB`, `Target`).
pub const ASCII_GLYPH_ROM_BYTES: usize = 96 * GLYPH_HEIGHT;

/// Pixel width of the unpacked `r8unorm` font atlas texture.
pub const FONT_ATLAS_WIDTH_PX: u32 = FONT_ATLAS_COLS * (GLYPH_WIDTH as u32);

/// Pixel height of the unpacked `r8unorm` font atlas texture.
pub const FONT_ATLAS_HEIGHT_PX: u32 = FONT_ATLAS_ROWS * (GLYPH_HEIGHT as u32);

/// Packs the clean-room `8x16` ASCII font ROM (`0x20..=0x7E` plus fallback) into `1,536` bytes.
#[must_use]
pub const fn build_ascii_rom_1bit() -> [u8; ASCII_GLYPH_ROM_BYTES] {
    let mut rom = [0u8; ASCII_GLYPH_ROM_BYTES];
    let mut slot = 0usize;
    while slot < 96 {
        let glyph = if slot < 95 {
            glyph_8x16((0x20u8 + slot as u8) as char)
        } else {
            FALLBACK_GLYPH
        };
        let base = slot * GLYPH_HEIGHT;
        let mut row = 0usize;
        while row < GLYPH_HEIGHT {
            rom[base + row] = glyph[row];
            row += 1;
        }
        slot += 1;
    }
    rom
}

/// Unpacks the clean-room `8x16` ASCII font ROM into an `r8unorm` alpha texture (`128 x 96`).
#[must_use]
pub fn unpack_ascii_atlas_r8unorm() -> Vec<u8> {
    let rom = build_ascii_rom_1bit();
    let atlas_w = FONT_ATLAS_WIDTH_PX as usize;
    let atlas_h = FONT_ATLAS_HEIGHT_PX as usize;
    let cols = FONT_ATLAS_COLS as usize;
    let mut tex = vec![0u8; atlas_w * atlas_h];

    for slot in 0..96usize {
        let cell_x = (slot % cols) * GLYPH_WIDTH;
        let cell_y = (slot / cols) * GLYPH_HEIGHT;
        let base = slot * GLYPH_HEIGHT;
        for row in 0..GLYPH_HEIGHT {
            let bits = rom[base + row];
            let dst_row = (cell_y + row) * atlas_w + cell_x;
            for col in 0..GLYPH_WIDTH {
                if (bits & (0x80u8 >> col)) != 0 {
                    tex[dst_row + col] = 0xFFu8;
                }
            }
        }
    }
    tex
}

/// Static vertex and fragment WGSL shader for instanced monospace `GlyphGrid` rendering.
///
/// Samples the clean-room `r8unorm` `8x16` font atlas and requires zero runtime `naga` translation.
pub const GLYPH_GRID_WGSL: &str = r#"
struct Viewport {
    size_px: vec2<f32>,
    atlas_grid: vec2<f32>,
};

@group(0) @binding(0) var glyph_atlas: texture_2d<f32>;
@group(0) @binding(1) var glyph_sampler: sampler;
@group(0) @binding(2) var<uniform> viewport: Viewport;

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
    let alpha = textureSample(glyph_atlas, glyph_sampler, in.uv).r;
    return mix(bg, fg, alpha);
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

fn strip_wgsl_comments(src: &str) -> Option<String> {
    let bytes = src.as_bytes();
    let mut out = String::with_capacity(bytes.len());
    let mut i = 0usize;
    let mut block_depth = 0usize;
    while i < bytes.len() {
        if block_depth == 0 {
            if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'/') {
                out.push(' ');
                i += 2;
                while i < bytes.len() && !matches!(bytes[i], b'\n' | b'\r') {
                    i += 1;
                }
            } else if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'*') {
                out.push(' ');
                block_depth = 1;
                i += 2;
            } else {
                out.push(bytes[i] as char);
                i += 1;
            }
        } else if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'*') {
            block_depth = block_depth.saturating_add(1);
            i += 2;
        } else if bytes[i] == b'*' && bytes.get(i + 1) == Some(&b'/') {
            block_depth -= 1;
            i += 2;
        } else {
            i += 1;
        }
    }
    (block_depth == 0).then_some(out)
}

fn is_wgsl_ident_or_num(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'.'
}

fn is_wgsl_zero_token(token: &[u8]) -> bool {
    if token.is_empty() {
        return false;
    }
    let core = match token.last() {
        Some(b'f' | b'h' | b'i' | b'u') if token.len() > 1 => &token[..token.len() - 1],
        _ => token,
    };
    let mantissa = match core.iter().position(|&b| b == b'e' || b == b'E') {
        Some(pos) => {
            let exp = &core[pos + 1..];
            let exp_digits = exp
                .strip_prefix(b"+")
                .or_else(|| exp.strip_prefix(b"-"))
                .unwrap_or(exp);
            if exp_digits.is_empty() || !exp_digits.iter().all(u8::is_ascii_digit) {
                return false;
            }
            &core[..pos]
        }
        None => core,
    };
    let mut saw_zero = false;
    let mut dot_count = 0usize;
    for &b in mantissa {
        match b {
            b'0' => saw_zero = true,
            b'.' => dot_count += 1,
            _ => return false,
        }
    }
    saw_zero && dot_count <= 1
}

fn contains_zero_multiply_stub(code: &str) -> bool {
    let compact: Vec<u8> = code.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    for i in 0..compact.len() {
        if compact[i] != b'*' {
            continue;
        }
        let rhs_start = i + 1;
        let mut rhs_end = rhs_start;
        while rhs_end < compact.len() && is_wgsl_ident_or_num(compact[rhs_end]) {
            rhs_end += 1;
        }
        if rhs_end < compact.len()
            && matches!(compact[rhs_end], b'+' | b'-')
            && rhs_end > rhs_start
            && matches!(compact[rhs_end - 1], b'e' | b'E')
        {
            rhs_end += 1;
            while rhs_end < compact.len() && is_wgsl_ident_or_num(compact[rhs_end]) {
                rhs_end += 1;
            }
        }
        if is_wgsl_zero_token(&compact[rhs_start..rhs_end]) {
            return true;
        }
        let mut lhs_start = i;
        while lhs_start > 0 && is_wgsl_ident_or_num(compact[lhs_start - 1]) {
            lhs_start -= 1;
        }
        if lhs_start > 1
            && matches!(compact[lhs_start - 1], b'+' | b'-')
            && matches!(compact[lhs_start - 2], b'e' | b'E')
        {
            lhs_start -= 2;
            while lhs_start > 0 && is_wgsl_ident_or_num(compact[lhs_start - 1]) {
                lhs_start -= 1;
            }
        }
        if is_wgsl_zero_token(&compact[lhs_start..i]) {
            return true;
        }
    }
    false
}

/// Validates WGSL source bounds, control/NUL-byte exclusion, entry points, `r8unorm` atlas bindings, and return derivation.
#[must_use]
pub fn validate_wgsl_static_contract(src: &str) -> bool {
    if src.is_empty() || src.len() > MAX_WGSL_BYTES {
        return false;
    }
    if !src.is_ascii()
        || src
            .bytes()
            .any(|b| (b < 0x20 && !matches!(b, b'\n' | b'\r' | b'\t')) || b == 0x7F)
    {
        return false;
    }
    let Some(code) = strip_wgsl_comments(src) else {
        return false;
    };
    !contains_wgsl_attribute(src, "compute")
        && !contains_wgsl_attribute(&code, "compute")
        && contains_wgsl_attribute(&code, "vertex")
        && contains_wgsl_attribute(&code, "fragment")
        && code.contains("@group(0) @binding(0)")
        && code.contains("texture_2d<f32>")
        && code.contains("@group(0) @binding(1)")
        && code.contains("sampler")
        && code.contains("@group(0) @binding(2)")
        && code.contains("var<uniform>")
        && code.contains("textureSample(")
        && code.contains("return mix(")
        && !contains_zero_multiply_stub(&code)
}

/// Validates both static Phase-B `F5 Optical` Dual Kawase WGSL shaders against `pn-web` rules.
#[must_use]
pub fn validate_optical_blur_wgsl_sources() -> bool {
    pn_render::validate_optical_wgsl_contract(pn_render::OPTICAL_DOWNSAMPLE_WGSL).is_ok()
        && pn_render::validate_optical_wgsl_contract(pn_render::OPTICAL_UPSAMPLE_WGSL).is_ok()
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
        if cols_usize == 0 || count == 0 || cell_w == 0 || cell_h == 0 {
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

    #[test]
    fn wgsl_contract_samples_r8unorm_atlas_and_rejects_stub() {
        assert!(validate_wgsl_static_contract(GLYPH_GRID_WGSL));
        assert!(!validate_wgsl_static_contract(
            "@vertex fn v() {} @fragment fn f() { return mix(a, b, e * 0.0); }"
        ));
        assert_eq!(ASCII_GLYPH_ROM_BYTES, 1_536);
        const { assert!(ASCII_GLYPH_ROM_BYTES < 2_048) };
        let tex = unpack_ascii_atlas_r8unorm();
        assert_eq!(
            tex.len(),
            (FONT_ATLAS_WIDTH_PX * FONT_ATLAS_HEIGHT_PX) as usize
        );
        assert!(tex.contains(&0xFF));
        assert!(tex.contains(&0x00));
    }
}

#[cfg(test)]
mod hardening_tests {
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
    fn optical_blur_wgsl_sources_pass_strict_contract() {
        assert!(validate_optical_blur_wgsl_sources());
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

    #[test]
    fn wgsl_contract_rejects_comment_smuggled_compute_spoofed_comments_and_zero_stubs() {
        assert!(validate_wgsl_static_contract(GLYPH_GRID_WGSL));
        let comment_compute = format!("{GLYPH_GRID_WGSL}\n@/*bypass*/compute fn evil() {{}}");
        assert!(!validate_wgsl_static_contract(&comment_compute));
        let nested_comment_compute =
            format!("{GLYPH_GRID_WGSL}\n@/* outer /* inner */ */compute fn evil() {{}}");
        assert!(!validate_wgsl_static_contract(&nested_comment_compute));
        let unterminated = format!("{GLYPH_GRID_WGSL}\n/* unterminated");
        assert!(!validate_wgsl_static_contract(&unterminated));
        let comment_only = "// @vertex @fragment @group(0) @binding(0) texture_2d<f32> \
            @group(0) @binding(1) sampler @group(0) @binding(2) var<uniform> \
            textureSample( return mix(";
        assert!(!validate_wgsl_static_contract(comment_only));
        let tight_zero_stub = GLYPH_GRID_WGSL.replace("alpha", "alpha*0.0");
        assert!(!validate_wgsl_static_contract(&tight_zero_stub));
        let lhs_zero_stub = GLYPH_GRID_WGSL.replace("alpha", "0.0 * alpha");
        assert!(!validate_wgsl_static_contract(&lhs_zero_stub));

        let mut zero_cell_list = SrxDisplayList::new();
        assert!(
            zero_cell_list
                .push(
                    RenderBand::GlyphGrid,
                    DisplayOp::GlyphSlab {
                        rect: Rect::new(0, 0, 64, 32),
                        cols: 4,
                        rows: 2,
                        cell_w: 0,
                        cell_h: 16,
                        fg_argb: 0xFFFF_FFFF,
                        bg_argb: 0xFF00_0000,
                        glyph_offset: 0,
                        glyph_len: 8,
                    },
                )
                .is_ok()
        );
        assert!(pack_glyph_instances(&zero_cell_list, 16, 16).is_empty());
    }

    #[test]
    fn wgsl_contract_rejects_cr_comment_smuggling_and_equivalent_zero_literals() {
        let cr_compute = format!("{GLYPH_GRID_WGSL}\n// comment\r@/*x*/compute fn evil() {{}}");
        assert!(!validate_wgsl_static_contract(&cr_compute));

        for zero_expr in [
            "alpha * 0.00",
            "alpha * .0",
            "alpha * 0.",
            "alpha * 0f",
            "alpha * 0h",
            "alpha * 0.0e-1",
            "0.00 * alpha",
            ".0 * alpha",
            "0. * alpha",
            "0f * alpha",
            "0e+2 * alpha",
        ] {
            let stub = GLYPH_GRID_WGSL.replace(
                "return mix(bg, fg, alpha);",
                &format!("return mix(bg, fg, {zero_expr});"),
            );
            assert!(
                !validate_wgsl_static_contract(&stub),
                "expected zero-multiply stub rejected: {zero_expr}"
            );
        }

        // Non-zero multipliers and identifiers ending in 0 remain accepted.
        let valid_scaled = GLYPH_GRID_WGSL.replace(
            "return mix(bg, fg, alpha);",
            "return mix(bg, fg, alpha * 0.05);",
        );
        assert!(validate_wgsl_static_contract(&valid_scaled));
        let valid_ident = GLYPH_GRID_WGSL.replace(
            "return mix(bg, fg, alpha);",
            "return mix(bg, fg, v0 * 1.0);",
        );
        assert!(validate_wgsl_static_contract(&valid_ident));
    }
}
