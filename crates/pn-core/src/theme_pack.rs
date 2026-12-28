//! Binary `ThemePackV1` (`PNT1`) wire envelope admitted strictly as `Untrusted`.

#![forbid(unsafe_code)]

use core::fmt;

use crate::theme::{
    DesignMetrics, DesignSystem, ElevationSpec, ThemePolarity, ThemeTokens, ThemeTrustTier,
    ThemeValidationError,
};

/// Four-byte little-endian magic header for `ThemePackV1`.
pub const THEME_PACK_MAGIC: [u8; 4] = *b"PNT1";

/// Current `ThemePackV1` format version.
pub const THEME_PACK_VERSION: u16 = 1;

/// Fixed unpadded header size in bytes.
pub const THEME_PACK_HEADER_BYTES: usize = 20;

/// Exact serialized payload size for `ThemeTokens` + `DesignMetrics` in bytes.
pub const THEME_PACK_PAYLOAD_BYTES: usize = 197;

/// Maximum permitted encoded `ThemePackV1` byte size (`4 KiB`).
pub const MAX_THEME_PACK_BYTES: usize = 4_096;

const FNV1A_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV1A_PRIME: u64 = 0x0000_0100_0000_01b3;

/// Encoding, integrity, or admission failure for `ThemePackV1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemePackError {
    CapacityExceeded { needed: usize, max: usize },
    TruncatedHeader,
    BadMagic,
    UnsupportedVersion(u16),
    UnsupportedFlags(u16),
    TruncatedPayload,
    ChecksumMismatch,
    InvalidPolarity(u8),
    InvalidBool(u8),
    Validation(ThemeValidationError),
}

impl fmt::Display for ThemePackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CapacityExceeded { needed, max } => {
                write!(f, "theme pack size {needed} B exceeds cap {max} B")
            }
            Self::TruncatedHeader => f.write_str("theme pack header truncated"),
            Self::BadMagic => f.write_str("theme pack magic mismatch (expected PNT1)"),
            Self::UnsupportedVersion(v) => write!(f, "unsupported theme pack version {v}"),
            Self::UnsupportedFlags(fl) => write!(f, "unsupported theme pack flags 0x{fl:04x}"),
            Self::TruncatedPayload => f.write_str("theme pack payload length mismatch"),
            Self::ChecksumMismatch => f.write_str("theme pack FNV-1a checksum mismatch"),
            Self::InvalidPolarity(p) => write!(f, "invalid theme polarity discriminant {p}"),
            Self::InvalidBool(b) => write!(f, "invalid boolean byte {b} in theme pack"),
            Self::Validation(err) => write!(f, "theme pack rejected: {err}"),
        }
    }
}

impl core::error::Error for ThemePackError {}

/// Decoded 20-byte `ThemePackV1` header metadata.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemePackHeaderV1 {
    pub magic: [u8; 4],
    pub version: u16,
    pub flags: u16,
    pub payload_len: u32,
    pub fnv1a64: u64,
}

/// Deterministic 64-bit FNV-1a checksum over `bytes`.
#[must_use]
pub fn theme_pack_fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = FNV1A_OFFSET_BASIS;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(FNV1A_PRIME);
    }
    hash
}

fn push_u16(buf: &mut Vec<u8>, v: u16) {
    buf.extend_from_slice(&v.to_le_bytes());
}

fn push_i16(buf: &mut Vec<u8>, v: i16) {
    buf.extend_from_slice(&v.to_le_bytes());
}

fn push_u32(buf: &mut Vec<u8>, v: u32) {
    buf.extend_from_slice(&v.to_le_bytes());
}

fn read_u8(buf: &[u8], off: &mut usize) -> Result<u8, ThemePackError> {
    let b = *buf.get(*off).ok_or(ThemePackError::TruncatedPayload)?;
    *off += 1;
    Ok(b)
}

fn read_u16(buf: &[u8], off: &mut usize) -> Result<u16, ThemePackError> {
    let end = off.checked_add(2).ok_or(ThemePackError::TruncatedPayload)?;
    let s = buf.get(*off..end).ok_or(ThemePackError::TruncatedPayload)?;
    *off = end;
    Ok(u16::from_le_bytes([s[0], s[1]]))
}

fn read_i16(buf: &[u8], off: &mut usize) -> Result<i16, ThemePackError> {
    let end = off.checked_add(2).ok_or(ThemePackError::TruncatedPayload)?;
    let s = buf.get(*off..end).ok_or(ThemePackError::TruncatedPayload)?;
    *off = end;
    Ok(i16::from_le_bytes([s[0], s[1]]))
}

fn read_u32(buf: &[u8], off: &mut usize) -> Result<u32, ThemePackError> {
    let end = off.checked_add(4).ok_or(ThemePackError::TruncatedPayload)?;
    let s = buf.get(*off..end).ok_or(ThemePackError::TruncatedPayload)?;
    *off = end;
    Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn read_u64(buf: &[u8], off: &mut usize) -> Result<u64, ThemePackError> {
    let end = off.checked_add(8).ok_or(ThemePackError::TruncatedHeader)?;
    let s = buf.get(*off..end).ok_or(ThemePackError::TruncatedHeader)?;
    *off = end;
    Ok(u64::from_le_bytes([
        s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7],
    ]))
}

fn read_bool(buf: &[u8], off: &mut usize) -> Result<bool, ThemePackError> {
    match read_u8(buf, off)? {
        0 => Ok(false),
        1 => Ok(true),
        other => Err(ThemePackError::InvalidBool(other)),
    }
}

/// Encodes `tokens` and `metrics` into a checksummed `ThemePackV1` (`PNT1`) byte buffer.
pub fn encode_theme_pack_v1(
    tokens: &ThemeTokens,
    metrics: &DesignMetrics,
    out: &mut Vec<u8>,
) -> Result<ThemePackHeaderV1, ThemePackError> {
    let mut payload = Vec::with_capacity(THEME_PACK_PAYLOAD_BYTES);
    payload.push(tokens.polarity as u8);
    for col in [
        tokens.bg_canvas,
        tokens.bg_recessed,
        tokens.bg_elevated,
        tokens.bg_overlay,
        tokens.bg_hover,
        tokens.bg_active,
        tokens.bg_selection,
        tokens.fg_primary,
        tokens.fg_secondary,
        tokens.fg_muted,
        tokens.fg_inverse,
        tokens.fg_disabled,
        tokens.border_subtle,
        tokens.border_default,
        tokens.border_strong,
        tokens.focus_ring,
        tokens.focus_ring_outer,
        tokens.accent_primary,
        tokens.accent_hover,
        tokens.accent_active,
        tokens.accent_on_primary,
        tokens.status_pass,
        tokens.status_warn,
        tokens.status_fail,
        tokens.status_info,
        tokens.cvd_status_pass,
        tokens.cvd_status_warn,
        tokens.cvd_status_fail,
        tokens.cvd_status_info,
    ] {
        push_u32(&mut payload, col);
    }
    push_u16(&mut payload, tokens.bg_hover_alpha_bps);
    push_u16(&mut payload, tokens.bg_active_alpha_bps);
    push_u16(&mut payload, tokens.bg_selection_alpha_bps);
    payload.push(u8::from(tokens.reduced_motion));
    payload.push(u8::from(tokens.cvd_safe));

    for metric in [
        metrics.display_px,
        metrics.line_height_display_px,
        metrics.title_px,
        metrics.line_height_title_px,
        metrics.heading_px,
        metrics.line_height_heading_px,
        metrics.body_px,
        metrics.line_height_body_px,
        metrics.caption_px,
        metrics.line_height_caption_px,
        metrics.code_px,
        metrics.line_height_code_px,
        metrics.radius_none_px,
        metrics.radius_sm_px,
        metrics.radius_md_px,
        metrics.radius_lg_px,
        metrics.radius_pill_px,
        metrics.border_hairline_px,
        metrics.border_default_px,
        metrics.border_focus_px,
    ] {
        push_u16(&mut payload, metric);
    }
    for elev in metrics.elevation {
        push_i16(&mut payload, elev.offset_y_px);
        push_u16(&mut payload, elev.spread_px);
        push_u16(&mut payload, elev.blur_px);
        push_u16(&mut payload, elev.alpha_bps);
    }

    debug_assert_eq!(payload.len(), THEME_PACK_PAYLOAD_BYTES);
    let total = THEME_PACK_HEADER_BYTES.saturating_add(payload.len());
    if total > MAX_THEME_PACK_BYTES {
        return Err(ThemePackError::CapacityExceeded {
            needed: total,
            max: MAX_THEME_PACK_BYTES,
        });
    }
    let fnv1a64 = theme_pack_fnv1a64(&payload);
    let header = ThemePackHeaderV1 {
        magic: THEME_PACK_MAGIC,
        version: THEME_PACK_VERSION,
        flags: 0,
        payload_len: payload.len() as u32,
        fnv1a64,
    };

    out.clear();
    out.reserve(total);
    out.extend_from_slice(&header.magic);
    push_u16(out, header.version);
    push_u16(out, header.flags);
    push_u32(out, header.payload_len);
    out.extend_from_slice(&header.fnv1a64.to_le_bytes());
    out.extend_from_slice(&payload);
    Ok(header)
}

/// Parses and validates the 20-byte `ThemePackV1` header plus payload checksum.
pub fn parse_theme_pack_header_v1(
    bytes: &[u8],
) -> Result<(ThemePackHeaderV1, &[u8]), ThemePackError> {
    if bytes.len() > MAX_THEME_PACK_BYTES {
        return Err(ThemePackError::CapacityExceeded {
            needed: bytes.len(),
            max: MAX_THEME_PACK_BYTES,
        });
    }
    if bytes.len() < THEME_PACK_HEADER_BYTES {
        return Err(ThemePackError::TruncatedHeader);
    }
    if bytes.get(0..4) != Some(&THEME_PACK_MAGIC[..]) {
        return Err(ThemePackError::BadMagic);
    }
    let mut off = 4usize;
    let version = read_u16(bytes, &mut off)?;
    if version != THEME_PACK_VERSION {
        return Err(ThemePackError::UnsupportedVersion(version));
    }
    let flags = read_u16(bytes, &mut off)?;
    if flags != 0 {
        return Err(ThemePackError::UnsupportedFlags(flags));
    }
    let payload_len = read_u32(bytes, &mut off)?;
    let fnv1a64 = read_u64(bytes, &mut off)?;
    let payload = bytes
        .get(THEME_PACK_HEADER_BYTES..)
        .ok_or(ThemePackError::TruncatedPayload)?;
    if payload.len() != payload_len as usize || payload.len() != THEME_PACK_PAYLOAD_BYTES {
        return Err(ThemePackError::TruncatedPayload);
    }
    if theme_pack_fnv1a64(payload) != fnv1a64 {
        return Err(ThemePackError::ChecksumMismatch);
    }
    Ok((
        ThemePackHeaderV1 {
            magic: THEME_PACK_MAGIC,
            version,
            flags,
            payload_len,
            fnv1a64,
        },
        payload,
    ))
}

/// Decodes a `ThemePackV1` envelope and admits it unconditionally as `ThemeTrustTier::Untrusted`.
pub fn decode_theme_pack_v1(bytes: &[u8]) -> Result<DesignSystem, ThemePackError> {
    let (_, payload) = parse_theme_pack_header_v1(bytes)?;
    let mut off = 0usize;
    let polarity = match read_u8(payload, &mut off)? {
        0 => ThemePolarity::Dark,
        1 => ThemePolarity::Light,
        other => return Err(ThemePackError::InvalidPolarity(other)),
    };
    let tokens = ThemeTokens {
        polarity,
        bg_canvas: read_u32(payload, &mut off)?,
        bg_recessed: read_u32(payload, &mut off)?,
        bg_elevated: read_u32(payload, &mut off)?,
        bg_overlay: read_u32(payload, &mut off)?,
        bg_hover: read_u32(payload, &mut off)?,
        bg_active: read_u32(payload, &mut off)?,
        bg_selection: read_u32(payload, &mut off)?,
        fg_primary: read_u32(payload, &mut off)?,
        fg_secondary: read_u32(payload, &mut off)?,
        fg_muted: read_u32(payload, &mut off)?,
        fg_inverse: read_u32(payload, &mut off)?,
        fg_disabled: read_u32(payload, &mut off)?,
        border_subtle: read_u32(payload, &mut off)?,
        border_default: read_u32(payload, &mut off)?,
        border_strong: read_u32(payload, &mut off)?,
        focus_ring: read_u32(payload, &mut off)?,
        focus_ring_outer: read_u32(payload, &mut off)?,
        accent_primary: read_u32(payload, &mut off)?,
        accent_hover: read_u32(payload, &mut off)?,
        accent_active: read_u32(payload, &mut off)?,
        accent_on_primary: read_u32(payload, &mut off)?,
        status_pass: read_u32(payload, &mut off)?,
        status_warn: read_u32(payload, &mut off)?,
        status_fail: read_u32(payload, &mut off)?,
        status_info: read_u32(payload, &mut off)?,
        cvd_status_pass: read_u32(payload, &mut off)?,
        cvd_status_warn: read_u32(payload, &mut off)?,
        cvd_status_fail: read_u32(payload, &mut off)?,
        cvd_status_info: read_u32(payload, &mut off)?,
        bg_hover_alpha_bps: read_u16(payload, &mut off)?,
        bg_active_alpha_bps: read_u16(payload, &mut off)?,
        bg_selection_alpha_bps: read_u16(payload, &mut off)?,
        reduced_motion: read_bool(payload, &mut off)?,
        cvd_safe: read_bool(payload, &mut off)?,
    };
    let display_px = read_u16(payload, &mut off)?;
    let line_height_display_px = read_u16(payload, &mut off)?;
    let title_px = read_u16(payload, &mut off)?;
    let line_height_title_px = read_u16(payload, &mut off)?;
    let heading_px = read_u16(payload, &mut off)?;
    let line_height_heading_px = read_u16(payload, &mut off)?;
    let body_px = read_u16(payload, &mut off)?;
    let line_height_body_px = read_u16(payload, &mut off)?;
    let caption_px = read_u16(payload, &mut off)?;
    let line_height_caption_px = read_u16(payload, &mut off)?;
    let code_px = read_u16(payload, &mut off)?;
    let line_height_code_px = read_u16(payload, &mut off)?;
    let radius_none_px = read_u16(payload, &mut off)?;
    let radius_sm_px = read_u16(payload, &mut off)?;
    let radius_md_px = read_u16(payload, &mut off)?;
    let radius_lg_px = read_u16(payload, &mut off)?;
    let radius_pill_px = read_u16(payload, &mut off)?;
    let border_hairline_px = read_u16(payload, &mut off)?;
    let border_default_px = read_u16(payload, &mut off)?;
    let border_focus_px = read_u16(payload, &mut off)?;
    let mut elevation = [ElevationSpec {
        offset_y_px: 0,
        spread_px: 0,
        blur_px: 0,
        alpha_bps: 0,
    }; 4];
    for slot in &mut elevation {
        *slot = ElevationSpec {
            offset_y_px: read_i16(payload, &mut off)?,
            spread_px: read_u16(payload, &mut off)?,
            blur_px: read_u16(payload, &mut off)?,
            alpha_bps: read_u16(payload, &mut off)?,
        };
    }
    let metrics = DesignMetrics {
        display_px,
        line_height_display_px,
        title_px,
        line_height_title_px,
        heading_px,
        line_height_heading_px,
        body_px,
        line_height_body_px,
        caption_px,
        line_height_caption_px,
        code_px,
        line_height_code_px,
        radius_none_px,
        radius_sm_px,
        radius_md_px,
        radius_lg_px,
        radius_pill_px,
        border_hairline_px,
        border_default_px,
        border_focus_px,
        elevation,
    };
    DesignSystem::try_from_tokens(tokens, metrics, ThemeTrustTier::Untrusted)
        .map_err(ThemePackError::Validation)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{PRANGRI_DARK, PRANGRI_LIGHT, PRANGRI_METRICS};

    #[test]
    fn theme_pack_roundtrips_builtin_themes() -> Result<(), ThemePackError> {
        for tokens in [PRANGRI_DARK, PRANGRI_LIGHT] {
            let mut buf = Vec::new();
            let hdr = encode_theme_pack_v1(&tokens, &PRANGRI_METRICS, &mut buf)?;
            assert_eq!(hdr.magic, THEME_PACK_MAGIC);
            assert_eq!(hdr.version, THEME_PACK_VERSION);
            assert!(buf.len() <= MAX_THEME_PACK_BYTES);
            let ds = decode_theme_pack_v1(&buf)?;
            assert_eq!(ds.tokens, tokens);
            assert_eq!(ds.metrics, PRANGRI_METRICS);
            assert_eq!(ds.trust, ThemeTrustTier::Untrusted);
        }
        Ok(())
    }

    #[test]
    fn theme_pack_rejects_bad_checksum_and_spoofed_focus() -> Result<(), ThemePackError> {
        let mut buf = Vec::new();
        let _ = encode_theme_pack_v1(&PRANGRI_DARK, &PRANGRI_METRICS, &mut buf)?;
        let mut corrupted = buf.clone();
        corrupted[THEME_PACK_HEADER_BYTES] ^= 0xFF;
        assert_eq!(
            decode_theme_pack_v1(&corrupted),
            Err(ThemePackError::ChecksumMismatch)
        );

        let mut spoofed_tokens = PRANGRI_DARK;
        spoofed_tokens.focus_ring = 0xFF00_FF00;
        let mut spoof_buf = Vec::new();
        let _ = encode_theme_pack_v1(&spoofed_tokens, &PRANGRI_METRICS, &mut spoof_buf)?;
        assert_eq!(
            decode_theme_pack_v1(&spoof_buf),
            Err(ThemePackError::Validation(
                ThemeValidationError::AntiSpoofRejected
            ))
        );

        let mut zero_focus = PRANGRI_METRICS;
        zero_focus.border_focus_px = 0;
        let _ = encode_theme_pack_v1(&PRANGRI_DARK, &zero_focus, &mut spoof_buf)?;
        assert_eq!(
            decode_theme_pack_v1(&spoof_buf),
            Err(ThemePackError::Validation(
                ThemeValidationError::AntiSpoofRejected
            ))
        );

        let mut translucent_fg = PRANGRI_DARK;
        translucent_fg.fg_primary = 0x00EB_F3F9;
        let _ = encode_theme_pack_v1(&translucent_fg, &PRANGRI_METRICS, &mut spoof_buf)?;
        assert_eq!(
            decode_theme_pack_v1(&spoof_buf),
            Err(ThemePackError::Validation(
                ThemeValidationError::AntiSpoofRejected
            ))
        );
        Ok(())
    }
}
