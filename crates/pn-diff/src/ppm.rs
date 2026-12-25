//! Fail-closed binary `P6` PPM decoder producing bounded [`RgbaSurface`] images.

use core::fmt;

use pn_render::{MAX_SURFACE_HEIGHT, MAX_SURFACE_WIDTH, RgbaSurface};

/// Maximum ASCII header byte length (magic, tokens, whitespace, and comments) accepted by [`decode_ppm`].
pub const MAX_PPM_HEADER_BYTES: usize = 4_096;

/// Errors emitted while parsing a binary `P6` PPM buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PpmError {
    /// Missing or non-`P6` magic header.
    InvalidMagic,
    /// Malformed ASCII header tokens or missing payload separator.
    InvalidHeader,
    /// Header `maxval` is not `255`.
    UnsupportedMaxval(u32),
    /// Image dimensions are zero or exceed `3840 x 2160`.
    DimensionsOutOfBounds { width: u32, height: u32 },
    /// Binary RGB payload byte count does not equal `width * height * 3`.
    PayloadLengthMismatch { expected: usize, actual: usize },
}

impl fmt::Display for PpmError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMagic => f.write_str("invalid PPM magic (expected P6)"),
            Self::InvalidHeader => f.write_str("malformed PPM header"),
            Self::UnsupportedMaxval(v) => write!(f, "unsupported PPM maxval {v} (expected 255)"),
            Self::DimensionsOutOfBounds { width, height } => {
                write!(f, "PPM dimensions {width}x{height} out of bounds")
            }
            Self::PayloadLengthMismatch { expected, actual } => {
                write!(
                    f,
                    "PPM payload length mismatch (expected {expected} bytes, got {actual})"
                )
            }
        }
    }
}

impl core::error::Error for PpmError {}

fn skip_ws_and_comments(bytes: &[u8], pos: &mut usize) -> Result<(), PpmError> {
    let header_limit = bytes.len().min(MAX_PPM_HEADER_BYTES);
    while *pos < header_limit {
        let b = bytes[*pos];
        if b.is_ascii_whitespace() {
            *pos += 1;
        } else if b == b'#' {
            *pos += 1;
            while *pos < header_limit && bytes[*pos] != b'\n' {
                let c = bytes[*pos];
                if (c < 0x20 && c != b'\t' && c != b'\r') || c == 0x7f {
                    return Err(PpmError::InvalidHeader);
                }
                *pos += 1;
            }
            if *pos >= header_limit {
                return Err(PpmError::InvalidHeader);
            }
            *pos += 1;
        } else {
            return Ok(());
        }
    }
    Err(PpmError::InvalidHeader)
}

fn parse_u32_token(bytes: &[u8], pos: &mut usize) -> Result<u32, PpmError> {
    skip_ws_and_comments(bytes, pos)?;
    let header_limit = bytes.len().min(MAX_PPM_HEADER_BYTES);
    let start = *pos;
    while *pos < header_limit && bytes[*pos].is_ascii_digit() {
        *pos += 1;
    }
    if *pos == start || *pos >= header_limit {
        return Err(PpmError::InvalidHeader);
    }
    let delim = bytes[*pos];
    if !delim.is_ascii_whitespace() && delim != b'#' {
        return Err(PpmError::InvalidHeader);
    }
    let slice = core::str::from_utf8(&bytes[start..*pos]).map_err(|_| PpmError::InvalidHeader)?;
    slice.parse::<u32>().map_err(|_| PpmError::InvalidHeader)
}

/// Decodes a binary `P6` (`maxval = 255`) PPM byte buffer into an opaque [`RgbaSurface`].
pub fn decode_ppm(bytes: &[u8]) -> Result<RgbaSurface, PpmError> {
    if bytes.len() < 3 || bytes[0] != b'P' || bytes[1] != b'6' {
        return Err(PpmError::InvalidMagic);
    }
    if !bytes[2].is_ascii_whitespace() && bytes[2] != b'#' {
        return Err(PpmError::InvalidMagic);
    }
    let mut pos = 2usize;
    let width = parse_u32_token(bytes, &mut pos)?;
    let height = parse_u32_token(bytes, &mut pos)?;
    let maxval = parse_u32_token(bytes, &mut pos)?;

    if maxval != 255 {
        return Err(PpmError::UnsupportedMaxval(maxval));
    }
    if width == 0 || height == 0 || width > MAX_SURFACE_WIDTH || height > MAX_SURFACE_HEIGHT {
        return Err(PpmError::DimensionsOutOfBounds { width, height });
    }
    if pos >= bytes.len() || pos >= MAX_PPM_HEADER_BYTES || !bytes[pos].is_ascii_whitespace() {
        return Err(PpmError::InvalidHeader);
    }
    // Skip the single mandatory whitespace byte separating header from binary raster data.
    pos += 1;

    let expected = (width as usize)
        .checked_mul(height as usize)
        .and_then(|px| px.checked_mul(3))
        .ok_or(PpmError::DimensionsOutOfBounds { width, height })?;
    let payload = &bytes[pos..];
    if payload.len() != expected {
        return Err(PpmError::PayloadLengthMismatch {
            expected,
            actual: payload.len(),
        });
    }

    let mut surface = RgbaSurface::new(width, height)
        .map_err(|_| PpmError::DimensionsOutOfBounds { width, height })?;
    let mut idx = 0usize;
    for y in 0..height {
        for x in 0..width {
            let r = u32::from(payload[idx]);
            let g = u32::from(payload[idx + 1]);
            let b = u32::from(payload[idx + 2]);
            let argb = 0xFF00_0000 | (r << 16) | (g << 8) | b;
            let _ = surface.blend_pixel(x as i32, y as i32, argb);
            idx += 3;
        }
    }
    Ok(surface)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_missing_magic_delimiter_oversized_header_and_control_comments() {
        assert_eq!(
            decode_ppm(b"P61 1\n255\n\x01\x02\x03"),
            Err(PpmError::InvalidMagic)
        );
        assert_eq!(
            decode_ppm(b"P6\n1 1\n# bad\x00comment\n255\n\x01\x02\x03"),
            Err(PpmError::InvalidHeader)
        );
        let mut oversized = b"P6\n# ".to_vec();
        oversized.extend(core::iter::repeat_n(b'a', MAX_PPM_HEADER_BYTES));
        oversized.extend_from_slice(b"\n1 1\n255\n\x01\x02\x03");
        assert_eq!(decode_ppm(&oversized), Err(PpmError::InvalidHeader));
    }
}
