//! Bounded little-endian `DisplayListWireV1` (`PNW1`) command stream for `/play/studio/`.

#![forbid(unsafe_code)]

use core::fmt;

use crate::canvas2d::{Canvas2dBackend, Canvas2dOp};

/// Four-byte little-endian header magic (`"PNW1"`).
pub const WIRE_MAGIC: [u8; 4] = *b"PNW1";

/// Current `DisplayListWireV1` wire format version.
pub const WIRE_VERSION: u16 = 1;

/// Fixed byte length of the `DisplayListWireV1` header.
pub const WIRE_HEADER_BYTES: usize = 20;

/// Maximum encoded byte length permitted for a studio command stream (`64 KiB`).
pub const MAX_STUDIO_CMD_BYTES: usize = 65_536;

/// Maximum nested `TAG_CLIP_PUSH` depth accepted by [`validate_wire_v1`].
pub const MAX_WIRE_CLIP_DEPTH: usize = 64;

pub const TAG_FILL_RECT: u8 = 0;
pub const TAG_SHADOW_RECT: u8 = 1;
pub const TAG_HAIRLINE_RULE: u8 = 2;
pub const TAG_CLIP_PUSH: u8 = 3;
pub const TAG_CLIP_POP: u8 = 4;
pub const TAG_GLYPH_SLAB: u8 = 5;
pub const TAG_SHAPED_RUN: u8 = 6;
pub const TAG_IME_UNDERLINE: u8 = 7;
pub const TAG_ATLAS_QUAD: u8 = 8;
pub const TAG_CACHED_VECTOR_TILE: u8 = 9;

/// Encoding or validation failure for `DisplayListWireV1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WireError {
    CapacityExceeded { needed: usize, max: usize },
    BadMagic,
    UnsupportedVersion(u16),
    UnsupportedFlags(u16),
    TruncatedHeader,
    TruncatedOp { index: usize },
    UnknownTag(u8),
    UnbalancedClipStack,
    InvalidPayload { index: usize },
    InvalidTextSlab,
    InvalidUtf8,
}

impl fmt::Display for WireError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CapacityExceeded { needed, max } => {
                write!(f, "wire stream size {needed} B exceeds cap {max} B")
            }
            Self::BadMagic => f.write_str("wire stream magic mismatch (expected PNW1)"),
            Self::UnsupportedVersion(v) => write!(f, "unsupported wire stream version {v}"),
            Self::UnsupportedFlags(flags) => write!(f, "unsupported wire stream flags {flags:#x}"),
            Self::TruncatedHeader => f.write_str("wire stream header truncated"),
            Self::TruncatedOp { index } => write!(f, "wire stream op {index} truncated"),
            Self::UnknownTag(tag) => write!(f, "unknown wire stream op tag {tag}"),
            Self::UnbalancedClipStack => f.write_str("wire stream clip stack unbalanced"),
            Self::InvalidPayload { index } => write!(f, "wire stream op {index} payload invalid"),
            Self::InvalidTextSlab => f.write_str("wire stream text slab out of bounds"),
            Self::InvalidUtf8 => f.write_str("wire stream text slab is not valid UTF-8"),
        }
    }
}

impl core::error::Error for WireError {}

/// Decoded `DisplayListWireV1` 20-byte header.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WireHeader {
    pub version: u16,
    pub flags: u16,
    pub op_count: u32,
    pub text_slab_offset: u32,
    pub text_slab_len: u32,
}

fn push_u16(buf: &mut Vec<u8>, v: u16) {
    buf.extend_from_slice(&v.to_le_bytes());
}

fn push_u32(buf: &mut Vec<u8>, v: u32) {
    buf.extend_from_slice(&v.to_le_bytes());
}

fn push_i32(buf: &mut Vec<u8>, v: i32) {
    buf.extend_from_slice(&v.to_le_bytes());
}

fn check_wire_capacity(ops_len: usize, slab_len: usize) -> Result<usize, WireError> {
    let total = WIRE_HEADER_BYTES
        .saturating_add(ops_len)
        .saturating_add(slab_len);
    if total > MAX_STUDIO_CMD_BYTES {
        return Err(WireError::CapacityExceeded {
            needed: total,
            max: MAX_STUDIO_CMD_BYTES,
        });
    }
    Ok(total)
}

fn append_text_slice(
    slab: &mut Vec<u8>,
    ops_len: usize,
    text: &str,
) -> Result<(u32, u32), WireError> {
    let _ = check_wire_capacity(ops_len, slab.len().saturating_add(text.len()))?;
    let off = u32::try_from(slab.len()).map_err(|_| WireError::CapacityExceeded {
        needed: slab.len(),
        max: MAX_STUDIO_CMD_BYTES,
    })?;
    let len = u32::try_from(text.len()).map_err(|_| WireError::CapacityExceeded {
        needed: text.len(),
        max: MAX_STUDIO_CMD_BYTES,
    })?;
    slab.extend_from_slice(text.as_bytes());
    Ok((off, len))
}

fn safe_glyph_slice(glyph_text: &str, offset: u32, len: u32) -> &str {
    let start = offset as usize;
    let Some(end) = start.checked_add(len as usize) else {
        return "";
    };
    if end > glyph_text.len()
        || !glyph_text.is_char_boundary(start)
        || !glyph_text.is_char_boundary(end)
    {
        return "";
    }
    &glyph_text[start..end]
}

struct FillRectWire {
    x: i32,
    y: i32,
    w: u32,
    h: u32,
    color_argb: u32,
    radius_px: u16,
    border_width_px: u16,
    border_argb: u32,
}

fn push_fill_rect(ops_buf: &mut Vec<u8>, f: FillRectWire) {
    ops_buf.push(TAG_FILL_RECT);
    push_i32(ops_buf, f.x);
    push_i32(ops_buf, f.y);
    push_u32(ops_buf, f.w);
    push_u32(ops_buf, f.h);
    push_u32(ops_buf, f.color_argb);
    push_u16(ops_buf, f.radius_px);
    push_u16(ops_buf, f.border_width_px);
    push_u32(ops_buf, f.border_argb);
}

/// Encodes recorded `Canvas2dBackend` operations into a bounded `DisplayListWireV1` buffer.
///
/// Pre-insets translucent fills when a border is present so `Canvas2D` never double-blends edges.
pub fn encode_wire_v1(backend: &Canvas2dBackend, out: &mut Vec<u8>) -> Result<(), WireError> {
    let mut ops_buf = Vec::new();
    let mut slab = Vec::new();
    let mut op_count = 0u32;

    for op in backend.ops() {
        match *op {
            Canvas2dOp::Save => {}
            Canvas2dOp::ClipRect(rect, radius_px) => {
                ops_buf.push(TAG_CLIP_PUSH);
                push_i32(&mut ops_buf, rect.x);
                push_i32(&mut ops_buf, rect.y);
                push_u32(&mut ops_buf, rect.width);
                push_u32(&mut ops_buf, rect.height);
                push_u16(&mut ops_buf, radius_px);
                push_u16(&mut ops_buf, 0);
                op_count = op_count.saturating_add(1);
            }
            Canvas2dOp::Restore => {
                ops_buf.push(TAG_CLIP_POP);
                op_count = op_count.saturating_add(1);
            }
            Canvas2dOp::FillRect {
                rect,
                color_argb,
                radius_px,
                border_width_px,
                border_argb,
            } => {
                if border_width_px == 0 {
                    push_fill_rect(
                        &mut ops_buf,
                        FillRectWire {
                            x: rect.x,
                            y: rect.y,
                            w: rect.width,
                            h: rect.height,
                            color_argb,
                            radius_px,
                            border_width_px: 0,
                            border_argb: 0,
                        },
                    );
                    op_count = op_count.saturating_add(1);
                } else {
                    let bw = u32::from(border_width_px);
                    let min_dim = rect.width.min(rect.height);
                    if bw.saturating_mul(2) >= min_dim {
                        push_fill_rect(
                            &mut ops_buf,
                            FillRectWire {
                                x: rect.x,
                                y: rect.y,
                                w: rect.width,
                                h: rect.height,
                                color_argb: border_argb,
                                radius_px,
                                border_width_px: 0,
                                border_argb: 0,
                            },
                        );
                        op_count = op_count.saturating_add(1);
                    } else {
                        if (color_argb >> 24) != 0 {
                            let inset = i32::from(border_width_px);
                            let double_bw = bw.saturating_mul(2);
                            push_fill_rect(
                                &mut ops_buf,
                                FillRectWire {
                                    x: rect.x.saturating_add(inset),
                                    y: rect.y.saturating_add(inset),
                                    w: rect.width.saturating_sub(double_bw),
                                    h: rect.height.saturating_sub(double_bw),
                                    color_argb,
                                    radius_px: radius_px.saturating_sub(border_width_px),
                                    border_width_px: 0,
                                    border_argb: 0,
                                },
                            );
                            op_count = op_count.saturating_add(1);
                        }
                        if (border_argb >> 24) != 0 {
                            push_fill_rect(
                                &mut ops_buf,
                                FillRectWire {
                                    x: rect.x,
                                    y: rect.y,
                                    w: rect.width,
                                    h: rect.height,
                                    color_argb: 0,
                                    radius_px,
                                    border_width_px,
                                    border_argb,
                                },
                            );
                            op_count = op_count.saturating_add(1);
                        }
                    }
                }
            }
            Canvas2dOp::ShadowRect {
                rect,
                spread_px,
                blur_px,
                radius_px,
                color_argb,
            } => {
                ops_buf.push(TAG_SHADOW_RECT);
                push_i32(&mut ops_buf, rect.x);
                push_i32(&mut ops_buf, rect.y);
                push_u32(&mut ops_buf, rect.width);
                push_u32(&mut ops_buf, rect.height);
                push_u16(&mut ops_buf, spread_px);
                push_u16(&mut ops_buf, blur_px);
                push_u16(&mut ops_buf, radius_px);
                push_u16(&mut ops_buf, 0);
                push_u32(&mut ops_buf, color_argb);
                op_count = op_count.saturating_add(1);
            }
            Canvas2dOp::HairlineRule {
                x0,
                y0,
                x1,
                y1,
                color_argb,
            } => {
                ops_buf.push(TAG_HAIRLINE_RULE);
                push_i32(&mut ops_buf, x0);
                push_i32(&mut ops_buf, y0);
                push_i32(&mut ops_buf, x1);
                push_i32(&mut ops_buf, y1);
                push_u32(&mut ops_buf, color_argb);
                op_count = op_count.saturating_add(1);
            }
            Canvas2dOp::DrawGlyphSlab {
                rect,
                cols,
                rows,
                cell_w,
                cell_h,
                fg_argb,
                bg_argb,
                glyph_offset,
                glyph_len,
            } => {
                let text = safe_glyph_slice(backend.glyph_text(), glyph_offset, glyph_len);
                let (off, len) = append_text_slice(&mut slab, ops_buf.len(), text)?;
                ops_buf.push(TAG_GLYPH_SLAB);
                push_i32(&mut ops_buf, rect.x);
                push_i32(&mut ops_buf, rect.y);
                push_u32(&mut ops_buf, rect.width);
                push_u32(&mut ops_buf, rect.height);
                push_u16(&mut ops_buf, cols);
                push_u16(&mut ops_buf, rows);
                push_u16(&mut ops_buf, cell_w);
                push_u16(&mut ops_buf, cell_h);
                push_u32(&mut ops_buf, fg_argb);
                push_u32(&mut ops_buf, bg_argb);
                push_u32(&mut ops_buf, off);
                push_u32(&mut ops_buf, len);
                op_count = op_count.saturating_add(1);
            }
            Canvas2dOp::DrawShapedRun {
                rect,
                fg_argb,
                run_id,
            } => {
                let text = backend.shaped_run(run_id).unwrap_or("");
                let (off, len) = append_text_slice(&mut slab, ops_buf.len(), text)?;
                ops_buf.push(TAG_SHAPED_RUN);
                push_i32(&mut ops_buf, rect.x);
                push_i32(&mut ops_buf, rect.y);
                push_u32(&mut ops_buf, rect.width);
                push_u32(&mut ops_buf, rect.height);
                push_u32(&mut ops_buf, fg_argb);
                push_u32(&mut ops_buf, off);
                push_u32(&mut ops_buf, len);
                op_count = op_count.saturating_add(1);
            }
            Canvas2dOp::DrawImeUnderline {
                x,
                y,
                width,
                color_argb,
                dashed,
            } => {
                ops_buf.push(TAG_IME_UNDERLINE);
                push_i32(&mut ops_buf, x);
                push_i32(&mut ops_buf, y);
                push_u32(&mut ops_buf, width);
                push_u32(&mut ops_buf, color_argb);
                ops_buf.push(u8::from(dashed));
                ops_buf.extend_from_slice(&[0u8; 3]);
                op_count = op_count.saturating_add(1);
            }
            Canvas2dOp::DrawAtlasQuad { dst, tint_argb, .. } => {
                ops_buf.push(TAG_ATLAS_QUAD);
                push_i32(&mut ops_buf, dst.x);
                push_i32(&mut ops_buf, dst.y);
                push_u32(&mut ops_buf, dst.width);
                push_u32(&mut ops_buf, dst.height);
                push_u32(&mut ops_buf, tint_argb);
                op_count = op_count.saturating_add(1);
            }
            Canvas2dOp::DrawVectorTile { rect, .. } => {
                ops_buf.push(TAG_CACHED_VECTOR_TILE);
                push_i32(&mut ops_buf, rect.x);
                push_i32(&mut ops_buf, rect.y);
                push_u32(&mut ops_buf, rect.width);
                push_u32(&mut ops_buf, rect.height);
                op_count = op_count.saturating_add(1);
            }
        }
        let _ = check_wire_capacity(ops_buf.len(), slab.len())?;
    }

    let total = check_wire_capacity(ops_buf.len(), slab.len())?;
    let text_slab_offset = WIRE_HEADER_BYTES + ops_buf.len();
    let text_slab_len = slab.len();

    out.clear();
    out.reserve(total);
    out.extend_from_slice(&WIRE_MAGIC);
    push_u16(out, WIRE_VERSION);
    push_u16(out, 0);
    push_u32(out, op_count);
    push_u32(out, text_slab_offset as u32);
    push_u32(out, text_slab_len as u32);
    out.extend_from_slice(&ops_buf);
    out.extend_from_slice(&slab);
    Ok(())
}

fn read_u16_le(bytes: &[u8], off: usize) -> Option<u16> {
    let slice = bytes.get(off..off.checked_add(2)?)?;
    Some(u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_u32_le(bytes: &[u8], off: usize) -> Option<u32> {
    let slice = bytes.get(off..off.checked_add(4)?)?;
    Some(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn payload_len_for_tag(tag: u8) -> Option<usize> {
    match tag {
        TAG_FILL_RECT => Some(28),
        TAG_SHADOW_RECT => Some(28),
        TAG_HAIRLINE_RULE => Some(20),
        TAG_CLIP_PUSH => Some(20),
        TAG_CLIP_POP => Some(0),
        TAG_GLYPH_SLAB => Some(40),
        TAG_SHAPED_RUN => Some(28),
        TAG_IME_UNDERLINE => Some(20),
        TAG_ATLAS_QUAD => Some(20),
        TAG_CACHED_VECTOR_TILE => Some(16),
        _ => None,
    }
}

/// Validates a `DisplayListWireV1` header, every op payload, and UTF-8 text-slab slices.
pub fn validate_wire_v1(bytes: &[u8]) -> Result<WireHeader, WireError> {
    if bytes.len() > MAX_STUDIO_CMD_BYTES {
        return Err(WireError::CapacityExceeded {
            needed: bytes.len(),
            max: MAX_STUDIO_CMD_BYTES,
        });
    }
    if bytes.len() < WIRE_HEADER_BYTES {
        return Err(WireError::TruncatedHeader);
    }
    if bytes.get(0..4) != Some(&WIRE_MAGIC[..]) {
        return Err(WireError::BadMagic);
    }
    let version = read_u16_le(bytes, 4).ok_or(WireError::TruncatedHeader)?;
    if version != WIRE_VERSION {
        return Err(WireError::UnsupportedVersion(version));
    }
    let flags = read_u16_le(bytes, 6).ok_or(WireError::TruncatedHeader)?;
    if flags != 0 {
        return Err(WireError::UnsupportedFlags(flags));
    }
    let op_count = read_u32_le(bytes, 8).ok_or(WireError::TruncatedHeader)?;
    let text_slab_offset = read_u32_le(bytes, 12).ok_or(WireError::TruncatedHeader)?;
    let text_slab_len = read_u32_le(bytes, 16).ok_or(WireError::TruncatedHeader)?;

    let slab_start = text_slab_offset as usize;
    let slab_len = text_slab_len as usize;
    let slab_end = slab_start
        .checked_add(slab_len)
        .ok_or(WireError::InvalidTextSlab)?;
    if slab_start < WIRE_HEADER_BYTES || slab_end != bytes.len() {
        return Err(WireError::InvalidTextSlab);
    }
    let slab_bytes = bytes
        .get(slab_start..slab_end)
        .ok_or(WireError::InvalidTextSlab)?;
    let slab_str = core::str::from_utf8(slab_bytes).map_err(|_| WireError::InvalidUtf8)?;

    let mut cursor = WIRE_HEADER_BYTES;
    let mut clip_depth = 0usize;
    for index in 0..(op_count as usize) {
        if cursor >= slab_start {
            return Err(WireError::TruncatedOp { index });
        }
        let tag = bytes[cursor];
        cursor += 1;
        let payload = payload_len_for_tag(tag).ok_or(WireError::UnknownTag(tag))?;
        let next = cursor
            .checked_add(payload)
            .ok_or(WireError::TruncatedOp { index })?;
        if next > slab_start {
            return Err(WireError::TruncatedOp { index });
        }
        match tag {
            TAG_CLIP_PUSH => {
                if read_u16_le(bytes, cursor + 18) != Some(0) {
                    return Err(WireError::InvalidPayload { index });
                }
                if clip_depth >= MAX_WIRE_CLIP_DEPTH {
                    return Err(WireError::UnbalancedClipStack);
                }
                clip_depth += 1;
            }
            TAG_CLIP_POP => {
                if clip_depth == 0 {
                    return Err(WireError::UnbalancedClipStack);
                }
                clip_depth -= 1;
            }
            TAG_SHADOW_RECT => {
                if read_u16_le(bytes, cursor + 22) != Some(0) {
                    return Err(WireError::InvalidPayload { index });
                }
            }
            TAG_IME_UNDERLINE => {
                if bytes[cursor + 16] > 1 || bytes[cursor + 17..cursor + 20] != [0, 0, 0] {
                    return Err(WireError::InvalidPayload { index });
                }
            }
            TAG_GLYPH_SLAB | TAG_SHAPED_RUN => {
                let (off_pos, len_pos) = if tag == TAG_GLYPH_SLAB {
                    (cursor + 32, cursor + 36)
                } else {
                    (cursor + 20, cursor + 24)
                };
                let toff =
                    read_u32_le(bytes, off_pos).ok_or(WireError::TruncatedOp { index })? as usize;
                let tlen =
                    read_u32_le(bytes, len_pos).ok_or(WireError::TruncatedOp { index })? as usize;
                let tend = toff.checked_add(tlen).ok_or(WireError::InvalidTextSlab)?;
                if tend > slab_str.len()
                    || !slab_str.is_char_boundary(toff)
                    || !slab_str.is_char_boundary(tend)
                {
                    return Err(WireError::InvalidTextSlab);
                }
            }
            _ => {}
        }
        cursor = next;
    }

    if cursor != slab_start {
        return Err(WireError::InvalidTextSlab);
    }
    if clip_depth != 0 {
        return Err(WireError::UnbalancedClipStack);
    }

    Ok(WireHeader {
        version,
        flags,
        op_count,
        text_slab_offset,
        text_slab_len,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use pn_core::{DisplayOp, Rect, RenderBackend, RenderBand, SrxDisplayList};

    fn make_backend() -> Canvas2dBackend {
        match Canvas2dBackend::new(1280, 720) {
            Ok(b) => b,
            Err(err) => panic!("backend init failed: {err}"),
        }
    }

    #[test]
    fn wire_rejects_bad_magic_and_truncated_slab() {
        assert_eq!(validate_wire_v1(&[0u8; 8]), Err(WireError::TruncatedHeader));

        let mut bad_magic = vec![0u8; WIRE_HEADER_BYTES];
        bad_magic[0..4].copy_from_slice(b"NOPE");
        assert_eq!(validate_wire_v1(&bad_magic), Err(WireError::BadMagic));

        let mut bad_ver = vec![0u8; WIRE_HEADER_BYTES];
        bad_ver[0..4].copy_from_slice(&WIRE_MAGIC);
        bad_ver[4..6].copy_from_slice(&2u16.to_le_bytes());
        assert_eq!(
            validate_wire_v1(&bad_ver),
            Err(WireError::UnsupportedVersion(2))
        );

        let mut trunc_slab = vec![0u8; WIRE_HEADER_BYTES];
        trunc_slab[0..4].copy_from_slice(&WIRE_MAGIC);
        trunc_slab[4..6].copy_from_slice(&WIRE_VERSION.to_le_bytes());
        trunc_slab[12..16].copy_from_slice(&20u32.to_le_bytes());
        trunc_slab[16..20].copy_from_slice(&10u32.to_le_bytes());
        assert_eq!(
            validate_wire_v1(&trunc_slab),
            Err(WireError::InvalidTextSlab)
        );
    }

    #[test]
    fn wire_handles_atlas_quad_and_vector_tile_safely() {
        let mut backend = make_backend();
        let mut list = SrxDisplayList::new();
        assert!(
            list.push(
                RenderBand::Chrome,
                DisplayOp::AtlasQuad {
                    dst: Rect::new(10, 20, 64, 32),
                    src: Rect::new(0, 0, 64, 32),
                    atlas_id: 7,
                    tint_argb: 0xAA11_2233,
                },
            )
            .is_ok()
        );
        assert!(
            list.push(
                RenderBand::Chrome,
                DisplayOp::CachedVectorTile {
                    rect: Rect::new(100, 120, 48, 48),
                    tile_hash: 0xDEAD_BEEF,
                },
            )
            .is_ok()
        );
        assert!(
            backend
                .submit_frame(&list, &[Rect::new(0, 0, 1280, 720)])
                .is_ok()
        );

        let mut wire = Vec::new();
        assert_eq!(encode_wire_v1(&backend, &mut wire), Ok(()));
        let hdr = match validate_wire_v1(&wire) {
            Ok(h) => h,
            Err(err) => panic!("wire validation failed: {err}"),
        };
        assert_eq!(hdr.op_count, 2);
        assert_eq!(hdr.text_slab_len, 0);
        assert_eq!(wire[WIRE_HEADER_BYTES], TAG_ATLAS_QUAD);
        assert_eq!(wire[WIRE_HEADER_BYTES + 1 + 20], TAG_CACHED_VECTOR_TILE);
    }

    #[test]
    fn wire_pre_insets_translucent_border() {
        let mut backend = make_backend();
        let mut list = SrxDisplayList::new();
        // Normal case: 2 * 2 < min(100, 40) -> inset translucent fill + inner border stroke.
        assert!(
            list.push(
                RenderBand::Chrome,
                DisplayOp::FillRect {
                    rect: Rect::new(10, 20, 100, 40),
                    color_argb: 0x801B_445E,
                    radius_px: 8,
                    border_width_px: 2,
                    border_argb: 0xFF8F_A4B2,
                },
            )
            .is_ok()
        );
        // Collapsed case: 2 * 10 >= min(16, 40) -> single solid border_argb fill.
        assert!(
            list.push(
                RenderBand::Chrome,
                DisplayOp::FillRect {
                    rect: Rect::new(200, 20, 16, 40),
                    color_argb: 0x801B_445E,
                    radius_px: 4,
                    border_width_px: 10,
                    border_argb: 0xFFED_9C0A,
                },
            )
            .is_ok()
        );
        assert!(
            backend
                .submit_frame(&list, &[Rect::new(0, 0, 1280, 720)])
                .is_ok()
        );

        let mut wire = Vec::new();
        assert_eq!(encode_wire_v1(&backend, &mut wire), Ok(()));
        let hdr = match validate_wire_v1(&wire) {
            Ok(h) => h,
            Err(err) => panic!("wire validation failed: {err}"),
        };
        assert_eq!(hdr.op_count, 3);

        // Op 0: inset fill (12, 22, 96, 36, r=6, bw=0).
        let o0 = WIRE_HEADER_BYTES + 1;
        assert_eq!(wire[WIRE_HEADER_BYTES], TAG_FILL_RECT);
        assert_eq!(read_u32_le(&wire, o0).map(|v| v as i32), Some(12));
        assert_eq!(read_u32_le(&wire, o0 + 4).map(|v| v as i32), Some(22));
        assert_eq!(read_u32_le(&wire, o0 + 8), Some(96));
        assert_eq!(read_u32_le(&wire, o0 + 12), Some(36));
        assert_eq!(read_u32_le(&wire, o0 + 16), Some(0x801B_445E));
        assert_eq!(read_u16_le(&wire, o0 + 20), Some(6));
        assert_eq!(read_u16_le(&wire, o0 + 22), Some(0));

        // Op 1: stroke-only border (10, 20, 100, 40, color=0, r=8, bw=2).
        let o1 = o0 + 28 + 1;
        assert_eq!(wire[o0 + 28], TAG_FILL_RECT);
        assert_eq!(read_u32_le(&wire, o1 + 16), Some(0));
        assert_eq!(read_u16_le(&wire, o1 + 22), Some(2));
        assert_eq!(read_u32_le(&wire, o1 + 24), Some(0xFF8F_A4B2));

        // Op 2: collapsed solid border fill.
        let o2 = o1 + 28 + 1;
        assert_eq!(read_u32_le(&wire, o2 + 16), Some(0xFFED_9C0A));
        assert_eq!(read_u16_le(&wire, o2 + 22), Some(0));
    }

    #[test]
    fn wire_resolves_shaped_run_text_offset() {
        let mut backend = make_backend();
        let label = "PRANGRI · WEB";
        let run = "Shaped · Text";
        backend.set_glyph_buffer(label);
        backend.register_shaped_run(42, run);

        let mut list = SrxDisplayList::new();
        assert!(
            list.push(
                RenderBand::GlyphGrid,
                DisplayOp::GlyphSlab {
                    rect: Rect::new(8, 8, 120, 16),
                    cols: 15,
                    rows: 1,
                    cell_w: 8,
                    cell_h: 16,
                    fg_argb: 0xFFEB_F3F9,
                    bg_argb: 0,
                    glyph_offset: 0,
                    glyph_len: label.len() as u32,
                },
            )
            .is_ok()
        );
        assert!(
            list.push(
                RenderBand::GlyphGrid,
                DisplayOp::ShapedRun {
                    rect: Rect::new(8, 32, 160, 18),
                    fg_argb: 0xFFED_9C0A,
                    run_id: 42,
                },
            )
            .is_ok()
        );
        assert!(
            backend
                .submit_frame(&list, &[Rect::new(0, 0, 1280, 720)])
                .is_ok()
        );

        let mut wire = Vec::new();
        assert_eq!(encode_wire_v1(&backend, &mut wire), Ok(()));
        let hdr = match validate_wire_v1(&wire) {
            Ok(h) => h,
            Err(err) => panic!("wire validation failed: {err}"),
        };
        assert_eq!(hdr.op_count, 2);
        let slab_start = hdr.text_slab_offset as usize;
        let slab = &wire[slab_start..slab_start + hdr.text_slab_len as usize];
        let run_op = WIRE_HEADER_BYTES + 1 + 40;
        assert_eq!(wire[run_op], TAG_SHAPED_RUN);
        let off = read_u32_le(&wire, run_op + 1 + 20).unwrap_or(0) as usize;
        let len = read_u32_le(&wire, run_op + 1 + 24).unwrap_or(0) as usize;
        assert_eq!(off, label.len());
        assert_eq!(&slab[off..off + len], run.as_bytes());
    }

    fn build_wire(op_count: u32, ops_buf: &[u8], slab: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(WIRE_HEADER_BYTES + ops_buf.len() + slab.len());
        out.extend_from_slice(&WIRE_MAGIC);
        push_u16(&mut out, WIRE_VERSION);
        push_u16(&mut out, 0);
        push_u32(&mut out, op_count);
        push_u32(&mut out, (WIRE_HEADER_BYTES + ops_buf.len()) as u32);
        push_u32(&mut out, slab.len() as u32);
        out.extend_from_slice(ops_buf);
        out.extend_from_slice(slab);
        out
    }

    #[test]
    fn wire_rejects_nonzero_flags_trailing_bytes_and_invalid_ime_payload() {
        let mut nonzero_flags = build_wire(0, &[], &[]);
        nonzero_flags[6..8].copy_from_slice(&1u16.to_le_bytes());
        assert_eq!(
            validate_wire_v1(&nonzero_flags),
            Err(WireError::UnsupportedFlags(1))
        );

        let mut trailing = build_wire(0, &[], b"ok");
        trailing.push(0xAA);
        assert_eq!(validate_wire_v1(&trailing), Err(WireError::InvalidTextSlab));

        let mut bad_dash = Vec::new();
        bad_dash.push(TAG_IME_UNDERLINE);
        bad_dash.extend_from_slice(&[0u8; 16]);
        bad_dash.push(2);
        bad_dash.extend_from_slice(&[0u8; 3]);
        assert_eq!(
            validate_wire_v1(&build_wire(1, &bad_dash, &[])),
            Err(WireError::InvalidPayload { index: 0 })
        );

        let mut bad_pad = bad_dash;
        bad_pad[17] = 1;
        bad_pad[18] = 7;
        assert_eq!(
            validate_wire_v1(&build_wire(1, &bad_pad, &[])),
            Err(WireError::InvalidPayload { index: 0 })
        );
    }

    #[test]
    fn wire_enforces_clip_balance_and_max_clip_depth() {
        let push_op = {
            let mut v = vec![TAG_CLIP_PUSH];
            v.extend_from_slice(&[0u8; 20]);
            v
        };

        // Unmatched pop fails closed.
        assert_eq!(
            validate_wire_v1(&build_wire(1, &[TAG_CLIP_POP], &[])),
            Err(WireError::UnbalancedClipStack)
        );

        // Unclosed push fails closed.
        assert_eq!(
            validate_wire_v1(&build_wire(1, &push_op, &[])),
            Err(WireError::UnbalancedClipStack)
        );

        // Balanced push/pop up to MAX_WIRE_CLIP_DEPTH succeeds.
        let mut exact_ops = Vec::new();
        for _ in 0..MAX_WIRE_CLIP_DEPTH {
            exact_ops.extend_from_slice(&push_op);
        }
        exact_ops.extend(std::iter::repeat_n(TAG_CLIP_POP, MAX_WIRE_CLIP_DEPTH));
        assert!(
            validate_wire_v1(&build_wire(
                (MAX_WIRE_CLIP_DEPTH * 2) as u32,
                &exact_ops,
                &[]
            ))
            .is_ok()
        );

        // Depth MAX_WIRE_CLIP_DEPTH + 1 fails closed.
        let mut deep_ops = Vec::new();
        for _ in 0..=MAX_WIRE_CLIP_DEPTH {
            deep_ops.extend_from_slice(&push_op);
        }
        deep_ops.extend(std::iter::repeat_n(TAG_CLIP_POP, MAX_WIRE_CLIP_DEPTH + 1));
        assert_eq!(
            validate_wire_v1(&build_wire(
                ((MAX_WIRE_CLIP_DEPTH + 1) * 2) as u32,
                &deep_ops,
                &[]
            )),
            Err(WireError::UnbalancedClipStack)
        );
    }

    #[test]
    fn wire_rejects_nonzero_reserved_padding_on_clip_and_shadow() {
        let mut bad_clip = vec![TAG_CLIP_PUSH];
        let mut clip_payload = [0u8; 20];
        clip_payload[18] = 1;
        bad_clip.extend_from_slice(&clip_payload);
        bad_clip.push(TAG_CLIP_POP);
        assert_eq!(
            validate_wire_v1(&build_wire(2, &bad_clip, &[])),
            Err(WireError::InvalidPayload { index: 0 })
        );

        let mut bad_shadow = vec![TAG_SHADOW_RECT];
        let mut shadow_payload = [0u8; 28];
        shadow_payload[23] = 2;
        bad_shadow.extend_from_slice(&shadow_payload);
        assert_eq!(
            validate_wire_v1(&build_wire(1, &bad_shadow, &[])),
            Err(WireError::InvalidPayload { index: 0 })
        );
    }
}
