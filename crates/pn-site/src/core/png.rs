use crate::core::error::SiteError;
use flate2::write::ZlibEncoder;
use flate2::{Compression, Crc};
use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;

const MAX_PROBE_IMAGE_BYTES: u64 = 16 * 1024 * 1024;

#[cfg(unix)]
const fn unix_o_nofollow() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios"
    ))]
    {
        0x0100
    }
    #[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
    {
        0o100000
    }
    #[cfg(all(
        target_os = "linux",
        not(any(target_arch = "aarch64", target_arch = "arm"))
    ))]
    {
        0x2_0000
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios",
        target_os = "linux"
    )))]
    {
        0
    }
}

#[cfg(unix)]
const fn unix_o_nonblock() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios"
    ))]
    {
        0x0004
    }
    #[cfg(target_os = "linux")]
    {
        0x0800
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios",
        target_os = "linux"
    )))]
    {
        0
    }
}

pub(crate) fn read_regular_file_capped(path: &Path, max_bytes: u64) -> Result<Vec<u8>, SiteError> {
    let meta = fs::symlink_metadata(path)?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(SiteError::SecurityViolation(format!(
            "file '{}' must be a regular non-symlink file",
            path.display()
        )));
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(unix_o_nofollow() | unix_o_nonblock());
    }
    let file = opts.open(path)?;
    let fmeta = file.metadata()?;
    if !fmeta.file_type().is_file() {
        return Err(SiteError::SecurityViolation(format!(
            "file '{}' is not a regular file",
            path.display()
        )));
    }
    if fmeta.len() > max_bytes {
        return Err(SiteError::BudgetExceeded(format!(
            "file '{}' exceeds {max_bytes} byte limit",
            path.display()
        )));
    }
    let mut buf = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut buf)?;
    if buf.len() as u64 > max_bytes {
        return Err(SiteError::BudgetExceeded(format!(
            "file '{}' exceeds {max_bytes} byte limit",
            path.display()
        )));
    }
    Ok(buf)
}

pub const PNG_SIGNATURE: &[u8; 8] = b"\x89PNG\r\n\x1a\n";

fn write_chunk(out: &mut Vec<u8>, chunk_type: &[u8; 4], data: &[u8]) {
    let len = data.len() as u32;
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(chunk_type);
    out.extend_from_slice(data);
    let mut crc = Crc::new();
    crc.update(chunk_type);
    crc.update(data);
    out.extend_from_slice(&crc.sum().to_be_bytes());
}

fn deflate_rows(raw_scanlines: &[u8]) -> Result<Vec<u8>, SiteError> {
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(raw_scanlines)?;
    Ok(encoder.finish()?)
}

/// Encodes an indexed-color PNG (color type 3) with a `PLTE` chunk and zero `tIME` metadata.
/// Preserves exact `C8` hardware palette slot indices.
pub fn encode_indexed_c8(
    width: u32,
    height: u32,
    stride: usize,
    indices: &[u8],
    palette_argb: &[u32],
) -> Result<Vec<u8>, SiteError> {
    if width == 0 || height == 0 {
        return Err(SiteError::InvalidInput(
            "PNG dimensions must be > 0".to_owned(),
        ));
    }
    if palette_argb.is_empty() || palette_argb.len() > 256 {
        return Err(SiteError::InvalidInput(format!(
            "PLTE palette length {} out of range 1..=256",
            palette_argb.len()
        )));
    }
    let w = width as usize;
    let h = height as usize;
    let mut raw = Vec::with_capacity(h.saturating_mul(w + 1));
    for y in 0..h {
        let row_start = y.saturating_mul(stride);
        raw.push(0); // filter type: None
        for x in 0..w {
            let idx = indices.get(row_start + x).copied().unwrap_or(0);
            raw.push(idx);
        }
    }
    let idat = deflate_rows(&raw)?;

    let mut plte = Vec::with_capacity(palette_argb.len() * 3);
    for &argb in palette_argb {
        plte.push(((argb >> 16) & 0xFF) as u8);
        plte.push(((argb >> 8) & 0xFF) as u8);
        plte.push((argb & 0xFF) as u8);
    }

    let mut ihdr = [0u8; 13];
    ihdr[0..4].copy_from_slice(&width.to_be_bytes());
    ihdr[4..8].copy_from_slice(&height.to_be_bytes());
    ihdr[8] = 8; // bit depth
    ihdr[9] = 3; // indexed color (PLTE)

    let mut out = Vec::with_capacity(8 + 25 + plte.len() + 12 + idat.len() + 12);
    out.extend_from_slice(PNG_SIGNATURE);
    write_chunk(&mut out, b"IHDR", &ihdr);
    write_chunk(&mut out, b"PLTE", &plte);
    write_chunk(&mut out, b"IDAT", &idat);
    write_chunk(&mut out, b"IEND", &[]);
    Ok(out)
}

/// Encodes a deterministic 24-bit RGB8 PNG (color type 2) with zero `tIME` metadata.
pub fn encode_rgb8(width: u32, height: u32, rgb: &[u8]) -> Result<Vec<u8>, SiteError> {
    let w = width as usize;
    let h = height as usize;
    let expected = w.saturating_mul(h).saturating_mul(3);
    if width == 0 || height == 0 || rgb.len() != expected {
        return Err(SiteError::InvalidInput(format!(
            "RGB8 PNG buffer length {} != expected {expected}",
            rgb.len()
        )));
    }
    let row_bytes = w * 3;
    let mut raw = Vec::with_capacity(h.saturating_mul(row_bytes + 1));
    for y in 0..h {
        raw.push(0); // filter type: None
        let start = y * row_bytes;
        raw.extend_from_slice(&rgb[start..start + row_bytes]);
    }
    let idat = deflate_rows(&raw)?;

    let mut ihdr = [0u8; 13];
    ihdr[0..4].copy_from_slice(&width.to_be_bytes());
    ihdr[4..8].copy_from_slice(&height.to_be_bytes());
    ihdr[8] = 8;
    ihdr[9] = 2; // RGB

    let mut out = Vec::with_capacity(8 + 25 + idat.len() + 12);
    out.extend_from_slice(PNG_SIGNATURE);
    write_chunk(&mut out, b"IHDR", &ihdr);
    write_chunk(&mut out, b"IDAT", &idat);
    write_chunk(&mut out, b"IEND", &[]);
    Ok(out)
}

/// Encodes a deterministic 32-bit RGBA8 PNG (color type 6) with zero `tIME` metadata.
pub fn encode_rgba8(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, SiteError> {
    let w = width as usize;
    let h = height as usize;
    let expected = w.saturating_mul(h).saturating_mul(4);
    if width == 0 || height == 0 || rgba.len() != expected {
        return Err(SiteError::InvalidInput(format!(
            "RGBA8 PNG buffer length {} != expected {expected}",
            rgba.len()
        )));
    }
    let row_bytes = w * 4;
    let mut raw = Vec::with_capacity(h.saturating_mul(row_bytes + 1));
    for y in 0..h {
        raw.push(0); // filter type: None
        let start = y * row_bytes;
        raw.extend_from_slice(&rgba[start..start + row_bytes]);
    }
    let idat = deflate_rows(&raw)?;

    let mut ihdr = [0u8; 13];
    ihdr[0..4].copy_from_slice(&width.to_be_bytes());
    ihdr[4..8].copy_from_slice(&height.to_be_bytes());
    ihdr[8] = 8;
    ihdr[9] = 6; // RGBA

    let mut out = Vec::with_capacity(8 + 25 + idat.len() + 12);
    out.extend_from_slice(PNG_SIGNATURE);
    write_chunk(&mut out, b"IHDR", &ihdr);
    write_chunk(&mut out, b"IDAT", &idat);
    write_chunk(&mut out, b"IEND", &[]);
    Ok(out)
}

/// Returns `true` when raw RGB/RGBA/indexed buffer has more than 1 unique color value.
pub fn has_multiple_colors_c8(indices: &[u8], stride: usize, width: u32, height: u32) -> bool {
    let mut seen: HashSet<u8> = HashSet::new();
    for y in 0..height as usize {
        let start = y.saturating_mul(stride);
        for x in 0..width as usize {
            if let Some(&v) = indices.get(start + x) {
                seen.insert(v);
                if seen.len() > 1 {
                    return true;
                }
            }
        }
    }
    false
}

pub fn has_multiple_colors_rgb(rgb: &[u8]) -> bool {
    let chunks = rgb.as_chunks::<3>().0;
    let Some(first) = chunks.first() else {
        return false;
    };
    chunks.iter().any(|px| px != first)
}

pub fn has_multiple_colors_rgba(rgba: &[u8]) -> bool {
    let chunks = rgba.as_chunks::<4>().0;
    let Some(first) = chunks.first() else {
        return false;
    };
    chunks.iter().any(|px| px != first)
}

/// Reads real intrinsic `(width, height)` from PNG `IHDR`, JPEG `SOF0`/`SOF1`/`SOF2`, GIF header, or SVG `viewBox`.
pub fn probe_image_dimensions(path: &Path) -> Option<(u32, u32)> {
    let bytes = read_regular_file_capped(path, MAX_PROBE_IMAGE_BYTES).ok()?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)?;
    match ext.as_str() {
        "png" => probe_png_dims(&bytes),
        "jpg" | "jpeg" => probe_jpeg_dims(&bytes),
        "gif" => probe_gif_dims(&bytes),
        "svg" => probe_svg_dims(&String::from_utf8_lossy(&bytes)),
        _ => None,
    }
}

fn probe_gif_dims(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 10 || (&bytes[0..6] != b"GIF87a" && &bytes[0..6] != b"GIF89a") {
        return None;
    }
    let w = u32::from(u16::from_le_bytes([bytes[6], bytes[7]]));
    let h = u32::from(u16::from_le_bytes([bytes[8], bytes[9]]));
    (w > 0 && h > 0).then_some((w, h))
}

pub fn probe_png_dims(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 24 || &bytes[0..8] != PNG_SIGNATURE || &bytes[12..16] != b"IHDR" {
        return None;
    }
    let w = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let h = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    if w > 0 && h > 0 { Some((w, h)) } else { None }
}

fn probe_jpeg_dims(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 4 || bytes[0] != 0xFF || bytes[1] != 0xD8 {
        return None;
    }
    let mut i = 2usize;
    while i + 3 < bytes.len() {
        if bytes[i] != 0xFF {
            i += 1;
            continue;
        }
        while i < bytes.len() && bytes[i] == 0xFF {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let marker = bytes[i];
        i += 1;
        if marker == 0xD8 || marker == 0xD9 || (0xD0..=0xD7).contains(&marker) || marker == 0x01 {
            continue;
        }
        if i + 1 >= bytes.len() {
            break;
        }
        let seg_len = u16::from_be_bytes([bytes[i], bytes[i + 1]]) as usize;
        if seg_len < 2 || i + seg_len > bytes.len() {
            break;
        }
        if matches!(marker, 0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF) && seg_len >= 7 {
            let h = u16::from_be_bytes([bytes[i + 3], bytes[i + 4]]) as u32;
            let w = u16::from_be_bytes([bytes[i + 5], bytes[i + 6]]) as u32;
            if w > 0 && h > 0 {
                return Some((w, h));
            }
        }
        i += seg_len;
    }
    None
}

fn probe_svg_dims(svg: &str) -> Option<(u32, u32)> {
    if let Some(vb) = extract_svg_attr(svg, "viewBox") {
        let nums: Vec<f64> = vb
            .split(|c: char| c.is_whitespace() || c == ',')
            .filter(|s| !s.is_empty())
            .filter_map(|s| s.parse::<f64>().ok())
            .collect();
        if nums.len() == 4
            && nums[2].is_finite()
            && nums[3].is_finite()
            && nums[2] > 0.0
            && nums[3] > 0.0
        {
            let rw = nums[2].round();
            let rh = nums[3].round();
            if (1.0..=65_535.0).contains(&rw) && (1.0..=65_535.0).contains(&rh) {
                return Some((rw as u32, rh as u32));
            }
        }
    }
    let w = extract_svg_attr(svg, "width")
        .and_then(|s| s.trim_end_matches("px").parse::<u32>().ok())?;
    let h = extract_svg_attr(svg, "height")
        .and_then(|s| s.trim_end_matches("px").parse::<u32>().ok())?;
    if w > 0 && h > 0 { Some((w, h)) } else { None }
}

fn find_tag_end(bytes: &[u8], start: usize) -> Option<usize> {
    let mut i = start;
    let mut quote: Option<u8> = None;
    while i < bytes.len() {
        let b = bytes[i];
        match quote {
            Some(q) => {
                if b == q {
                    quote = None;
                }
            }
            None => match b {
                b'"' | b'\'' => quote = Some(b),
                b'>' => return Some(i),
                _ => {}
            },
        }
        i += 1;
    }
    None
}

fn extract_svg_attr<'a>(svg: &'a str, attr: &str) -> Option<&'a str> {
    let start = svg.find("<svg")?;
    let tag_end = find_tag_end(&svg.as_bytes()[start..], 4)?;
    let open_tag = &svg[start..start + tag_end];
    let bytes = open_tag.as_bytes();
    let mut i = 4usize;
    while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'/' {
        i += 1;
    }
    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] == b'/' {
            break;
        }
        let name_start = i;
        while i < bytes.len()
            && !bytes[i].is_ascii_whitespace()
            && bytes[i] != b'='
            && bytes[i] != b'/'
        {
            i += 1;
        }
        let name = &open_tag[name_start..i];
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] != b'=' {
            continue;
        }
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let val = if bytes[i] == b'"' || bytes[i] == b'\'' {
            let quote = bytes[i];
            i += 1;
            let val_start = i;
            while i < bytes.len() && bytes[i] != quote {
                i += 1;
            }
            if i >= bytes.len() {
                return None;
            }
            let slice = &open_tag[val_start..i];
            i += 1;
            slice
        } else {
            let val_start = i;
            while i < bytes.len() && !bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            &open_tag[val_start..i]
        };
        if name.eq_ignore_ascii_case(attr) {
            return Some(val);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::probe_svg_dims;

    #[test]
    fn probe_svg_dims_ignores_prefixed_attrs_and_non_finite_or_zero_viewbox() {
        assert_eq!(
            probe_svg_dims(r#"<svg stroke-width="2" width="120" height="60"></svg>"#),
            Some((120, 60))
        );
        assert_eq!(probe_svg_dims(r#"<svg viewBox="0 0 0.1 0.1"></svg>"#), None);
        assert_eq!(probe_svg_dims(r#"<svg viewBox="0 0 inf 100"></svg>"#), None);
        assert_eq!(
            probe_svg_dims(r#"<svg viewBox="0 0 460 120"></svg>"#),
            Some((460, 120))
        );
        assert_eq!(
            probe_svg_dims(r#"<svg data-note="a > b" viewBox="0 0 320 180"></svg>"#),
            Some((320, 180))
        );
        assert_eq!(
            probe_svg_dims(r#"<svg data-note="unclosed width="120" height="60"></svg>"#),
            None
        );
    }
}
