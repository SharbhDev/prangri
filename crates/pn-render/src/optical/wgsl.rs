//! Static optical blur WGSL shaders and their fail-closed contract check.

use super::OpticalPipelineError;

/// Maximum byte length allowed for each static optical blur WGSL shader (`4 KiB`).
pub const MAX_OPTICAL_WGSL_BYTES: usize = 4 * 1024;

/// Static audited Dual Kawase 5-tap downsample WGSL shader (zero `@compute`, zero loops).
pub const OPTICAL_DOWNSAMPLE_WGSL: &str = r#"
struct Params {
    texel_size: vec2<f32>,
    uv_min: vec2<f32>,
    uv_max: vec2<f32>,
    offset: f32,
    _pad: f32,
};

@group(0) @binding(0) var src_tex: texture_2d<f32>;
@group(0) @binding(1) var src_sampler: sampler;
@group(0) @binding(2) var<uniform> params: Params;

struct VertexOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vid: u32) -> VertexOut {
    var corners = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    let p = corners[vid];
    var out: VertexOut;
    out.pos = vec4<f32>(p, 0.0, 1.0);
    out.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5);
    return out;
}

fn clamp_uv(uv: vec2<f32>) -> vec2<f32> {
    return clamp(uv, params.uv_min, params.uv_max);
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let half_px = params.texel_size * (0.5 * params.offset);
    let c = textureSample(src_tex, src_sampler, clamp_uv(in.uv)) * 4.0;
    let tl = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(-half_px.x, -half_px.y)));
    let tr = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(half_px.x, -half_px.y)));
    let bl = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(-half_px.x, half_px.y)));
    let br = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(half_px.x, half_px.y)));
    return (c + tl + tr + bl + br) * (1.0 / 8.0);
}
"#;

/// Static audited Dual Kawase 8-tap upsample + scrim composite WGSL shader (zero `@compute`, zero loops).
pub const OPTICAL_UPSAMPLE_WGSL: &str = r#"
struct UpsampleParams {
    texel_size: vec2<f32>,
    uv_min: vec2<f32>,
    uv_max: vec2<f32>,
    scrim_rgba: vec4<f32>,
    offset: f32,
    _pad: f32,
};

@group(0) @binding(0) var src_tex: texture_2d<f32>;
@group(0) @binding(1) var src_sampler: sampler;
@group(0) @binding(2) var<uniform> params: UpsampleParams;

struct VertexOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vid: u32) -> VertexOut {
    var corners = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    let p = corners[vid];
    var out: VertexOut;
    out.pos = vec4<f32>(p, 0.0, 1.0);
    out.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5);
    return out;
}

fn clamp_uv(uv: vec2<f32>) -> vec2<f32> {
    return clamp(uv, params.uv_min, params.uv_max);
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let h = params.texel_size * (0.5 * params.offset);
    let s1 = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(-h.x * 2.0, 0.0)));
    let s2 = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(-h.x, h.y))) * 2.0;
    let s3 = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(0.0, h.y * 2.0)));
    let s4 = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(h.x, h.y))) * 2.0;
    let s5 = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(h.x * 2.0, 0.0)));
    let s6 = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(h.x, -h.y))) * 2.0;
    let s7 = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(0.0, -h.y * 2.0)));
    let s8 = textureSample(src_tex, src_sampler, clamp_uv(in.uv + vec2<f32>(-h.x, -h.y))) * 2.0;
    let blurred = (s1 + s2 + s3 + s4 + s5 + s6 + s7 + s8) * (1.0 / 12.0);
    let out_rgb = mix(blurred.rgb, params.scrim_rgba.rgb, params.scrim_rgba.a);
    return vec4<f32>(out_rgb, 1.0);
}
"#;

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

fn contains_wgsl_keyword(src: &str, kw: &str) -> bool {
    let bytes = src.as_bytes();
    let kw_bytes = kw.as_bytes();
    let mut offset = 0usize;
    while let Some(rel) = src[offset..].find(kw) {
        let start = offset + rel;
        let end = start + kw_bytes.len();
        let before_ok =
            start == 0 || !(bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_');
        let after_ok =
            end == bytes.len() || !(bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_');
        if before_ok && after_ok {
            return true;
        }
        offset = start + 1;
    }
    false
}

fn strip_wgsl_comments(src: &str) -> Result<String, OpticalPipelineError> {
    let bytes = src.as_bytes();
    let mut out = String::with_capacity(bytes.len());
    let mut i = 0usize;
    let mut block_depth = 0usize;

    while i < bytes.len() {
        if block_depth == 0 {
            if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'/' {
                out.push(' ');
                i += 2;
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
            } else if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'*' {
                out.push(' ');
                block_depth = 1;
                i += 2;
            } else {
                out.push(bytes[i] as char);
                i += 1;
            }
        } else if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            block_depth = block_depth.saturating_add(1);
            i += 2;
        } else if i + 1 < bytes.len() && bytes[i] == b'*' && bytes[i + 1] == b'/' {
            block_depth -= 1;
            i += 2;
        } else {
            i += 1;
        }
    }

    if block_depth != 0 {
        return Err(OpticalPipelineError::InvalidWgsl);
    }
    Ok(out)
}

/// Validates a static optical blur WGSL shader against size, control-byte, `@compute`, and loop bans.
pub fn validate_optical_wgsl_contract(src: &str) -> Result<(), OpticalPipelineError> {
    if src.is_empty() || src.len() > MAX_OPTICAL_WGSL_BYTES || !src.is_ascii() {
        return Err(OpticalPipelineError::InvalidWgsl);
    }
    if src
        .chars()
        .any(|c| c.is_ascii_control() && !matches!(c, '\n' | '\r' | '\t'))
    {
        return Err(OpticalPipelineError::InvalidWgsl);
    }
    let stripped = strip_wgsl_comments(src)?;
    if !contains_wgsl_attribute(&stripped, "vertex")
        || !contains_wgsl_attribute(&stripped, "fragment")
        || contains_wgsl_attribute(src, "compute")
        || contains_wgsl_attribute(&stripped, "compute")
    {
        return Err(OpticalPipelineError::InvalidWgsl);
    }
    for kw in ["for", "while", "loop"] {
        if contains_wgsl_keyword(src, kw) || contains_wgsl_keyword(&stripped, kw) {
            return Err(OpticalPipelineError::InvalidWgsl);
        }
    }
    Ok(())
}
