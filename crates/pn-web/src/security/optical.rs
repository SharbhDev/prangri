//! Optical Frontier QR frames and the card view.

use super::*;

/// Fail-closed multi-frame collector for out-of-order optical Base45 QR scans.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpticalQrFrameCollector {
    pub(super) expected_total: Option<u8>,
    pub(super) frames: [Option<String>; OPTICAL_FRONTIER_MAX_FRAMES as usize],
}

impl Default for OpticalQrFrameCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for OpticalQrFrameCollector {
    fn drop(&mut self) {
        self.reset();
    }
}

impl OpticalQrFrameCollector {
    /// Creates an empty collector awaiting frames `1..=8`.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            expected_total: None,
            frames: [const { None }; OPTICAL_FRONTIER_MAX_FRAMES as usize],
        }
    }

    /// Returns the expected frame total once the first valid frame is ingested.
    #[must_use]
    pub const fn expected_total(&self) -> Option<u8> {
        self.expected_total
    }

    /// Returns the number of unique frames currently buffered.
    #[must_use]
    pub fn received_count(&self) -> u8 {
        self.frames.iter().filter(|slot| slot.is_some()).count() as u8
    }

    /// Returns `true` when all expected frames have been collected.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        matches!(self.expected_total, Some(t) if self.received_count() == t)
    }

    /// Clears all buffered frames and resets the expected total.
    pub fn reset(&mut self) {
        self.expected_total = None;
        self.frames.fill(None);
    }

    /// Validates one scanned QR frame via `camera`, always stopping active tracks.
    ///
    /// Returns `(received_count, total, is_complete)`.
    pub fn ingest_scanned_frame(
        &mut self,
        camera: &mut CameraGuard,
        frame: &str,
    ) -> Result<(u8, u8, bool), WebErrorCode> {
        let (idx, total) = camera.complete_optical_qr_scan(frame)?;
        match self.expected_total {
            None => self.expected_total = Some(total),
            Some(prev) if prev != total => return Err(WebErrorCode::CameraAccessAborted),
            Some(_) => {}
        }
        let slot = usize::from(idx - 1);
        if self.frames[slot].is_some() {
            return Err(WebErrorCode::CameraAccessAborted);
        }
        self.frames[slot] = Some(frame.to_owned());
        Ok((self.received_count(), total, self.is_complete()))
    }

    /// Drains all collected frames in canonical `1..=total` order and resets state.
    pub fn take_ordered_frames(&mut self) -> Result<Vec<String>, WebErrorCode> {
        if !self.is_complete() {
            return Err(WebErrorCode::CameraAccessAborted);
        }
        let total = self
            .expected_total
            .ok_or(WebErrorCode::CameraAccessAborted)?;
        let mut out = Vec::with_capacity(usize::from(total));
        for slot in &mut self.frames[..usize::from(total)] {
            let frame = slot.take().ok_or(WebErrorCode::CameraAccessAborted)?;
            out.push(frame);
        }
        self.expected_total = None;
        Ok(out)
    }

    /// Drains collected frames in canonical order, decodes RFC 9285 Base45 payloads, and concatenates bytes.
    pub fn take_reassembled_bytes(&mut self) -> Result<Vec<u8>, WebErrorCode> {
        let ordered = self.take_ordered_frames()?;
        let max_total =
            usize::from(OPTICAL_FRONTIER_MAX_FRAMES) * OPTICAL_FRONTIER_MAX_BINARY_BYTES;
        let mut out = Vec::new();
        for frame in ordered {
            let (_, _, chunk) = decode_optical_frontier_qr_frame(&frame)?;
            if out.len().saturating_add(chunk.len()) > max_total {
                return Err(WebErrorCode::CameraAccessAborted);
            }
            out.extend_from_slice(&chunk);
        }
        Ok(out)
    }
}

/// Header prefix for optical Base45 QR `SyncFrontier` frames.
pub const OPTICAL_FRONTIER_QR_PREFIX: &str = "SRX-FRONTIER-V1:";

/// Maximum numbered optical frames permitted for one `SyncFrontier` waterline.
pub const OPTICAL_FRONTIER_MAX_FRAMES: u8 = 8;

/// Maximum binary payload bytes decoded from one QR version-40 frame.
pub const OPTICAL_FRONTIER_MAX_BINARY_BYTES: usize = 2_953;

/// Maximum RFC 9285 Base45 alphanumeric characters per QR frame.
pub const OPTICAL_FRONTIER_MAX_BASE45_CHARS: usize = 4_296;

/// Maximum byte length of the `SRX-FRONTIER-V1:<idx>/<total>:` optical frame header.
pub const OPTICAL_FRONTIER_HEADER_BYTES: usize = 20;

/// Maximum Base45 payload characters per QR frame after subtracting the optical header.
pub const OPTICAL_FRONTIER_MAX_PAYLOAD_BASE45_CHARS: usize =
    OPTICAL_FRONTIER_MAX_BASE45_CHARS - OPTICAL_FRONTIER_HEADER_BYTES;

/// Maximum total wire bytes allowed for one optical Base45 QR frame (`prefix + "8/8:" + payload`).
pub const OPTICAL_FRONTIER_MAX_FRAME_BYTES: usize =
    OPTICAL_FRONTIER_QR_PREFIX.len() + 4 + OPTICAL_FRONTIER_MAX_PAYLOAD_BASE45_CHARS;

pub(super) const BASE45_ALPHABET: &[u8; 45] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";

pub(super) fn base45_digit(byte: u8) -> Option<u32> {
    let mut i = 0usize;
    while i < BASE45_ALPHABET.len() {
        if BASE45_ALPHABET[i] == byte {
            return Some(i as u32);
        }
        i += 1;
    }
    None
}

/// Validates one optical `SRX-FRONTIER-V1:<idx>/<total>:<base45>` QR frame fail-closed.
pub fn validate_optical_frontier_qr_frame(frame: &str) -> Result<(u8, u8), WebErrorCode> {
    if frame.len() > OPTICAL_FRONTIER_MAX_FRAME_BYTES {
        return Err(WebErrorCode::CameraAccessAborted);
    }
    let rest = frame
        .strip_prefix(OPTICAL_FRONTIER_QR_PREFIX)
        .ok_or(WebErrorCode::CameraAccessAborted)?;
    let (header, b45) = rest
        .split_once(':')
        .ok_or(WebErrorCode::CameraAccessAborted)?;
    let (idx_s, total_s) = header
        .split_once('/')
        .ok_or(WebErrorCode::CameraAccessAborted)?;
    if idx_s.len() != 1 || total_s.len() != 1 {
        return Err(WebErrorCode::CameraAccessAborted);
    }
    let idx_b = idx_s.as_bytes()[0];
    let total_b = total_s.as_bytes()[0];
    if !matches!(idx_b, b'1'..=b'8') || !matches!(total_b, b'1'..=b'8') {
        return Err(WebErrorCode::CameraAccessAborted);
    }
    let idx = idx_b - b'0';
    let total = total_b - b'0';
    if idx == 0 || total == 0 || idx > total || total > OPTICAL_FRONTIER_MAX_FRAMES {
        return Err(WebErrorCode::CameraAccessAborted);
    }
    let bytes = b45.as_bytes();
    if bytes.is_empty()
        || bytes.len() > OPTICAL_FRONTIER_MAX_PAYLOAD_BASE45_CHARS
        || bytes.len() % 3 == 1
    {
        return Err(WebErrorCode::CameraAccessAborted);
    }
    let mut i = 0usize;
    while i + 3 <= bytes.len() {
        let c = base45_digit(bytes[i]).ok_or(WebErrorCode::CameraAccessAborted)?;
        let d = base45_digit(bytes[i + 1]).ok_or(WebErrorCode::CameraAccessAborted)?;
        let e = base45_digit(bytes[i + 2]).ok_or(WebErrorCode::CameraAccessAborted)?;
        if c + d * 45 + e * 2025 > 65_535 {
            return Err(WebErrorCode::CameraAccessAborted);
        }
        i += 3;
    }
    if bytes.len() % 3 == 2 {
        let c = base45_digit(bytes[i]).ok_or(WebErrorCode::CameraAccessAborted)?;
        let d = base45_digit(bytes[i + 1]).ok_or(WebErrorCode::CameraAccessAborted)?;
        if c + d * 45 > 255 {
            return Err(WebErrorCode::CameraAccessAborted);
        }
    }
    Ok((idx, total))
}

/// Encodes `payload` into `1..=8` numbered RFC 9285 Base45 optical QR frames fail-closed.
pub fn encode_optical_frontier_qr_frames(payload: &[u8]) -> Result<Vec<String>, WebErrorCode> {
    let max_chunk = (OPTICAL_FRONTIER_MAX_PAYLOAD_BASE45_CHARS / 3) * 2;
    let max_total = max_chunk * usize::from(OPTICAL_FRONTIER_MAX_FRAMES);
    if payload.is_empty() || payload.len() > max_total {
        return Err(WebErrorCode::CameraAccessAborted);
    }
    let count = payload.len().div_ceil(max_chunk);
    let total = u8::try_from(count).map_err(|_| WebErrorCode::CameraAccessAborted)?;
    let mut frames = Vec::with_capacity(count);
    for (idx, chunk) in payload.chunks(max_chunk).enumerate() {
        let mut b45 = String::with_capacity(chunk.len() * 3 / 2 + 2);
        let mut i = 0usize;
        while i + 2 <= chunk.len() {
            let mut val = (u32::from(chunk[i]) << 8) | u32::from(chunk[i + 1]);
            let c = val % 45;
            val /= 45;
            let d = val % 45;
            let e = val / 45;
            b45.push(BASE45_ALPHABET[c as usize] as char);
            b45.push(BASE45_ALPHABET[d as usize] as char);
            b45.push(BASE45_ALPHABET[e as usize] as char);
            i += 2;
        }
        if i < chunk.len() {
            let val = u32::from(chunk[i]);
            let c = val % 45;
            let d = val / 45;
            b45.push(BASE45_ALPHABET[c as usize] as char);
            b45.push(BASE45_ALPHABET[d as usize] as char);
        }
        let frame = format!("{OPTICAL_FRONTIER_QR_PREFIX}{}/{total}:{b45}", idx + 1);
        if frame.len() > OPTICAL_FRONTIER_MAX_BASE45_CHARS {
            return Err(WebErrorCode::CameraAccessAborted);
        }
        frames.push(frame);
    }
    Ok(frames)
}

pub(super) fn is_windows_reserved_stem(id: &str) -> bool {
    let stem = id
        .split('.')
        .next()
        .unwrap_or(id)
        .trim_end_matches(' ')
        .to_ascii_uppercase();
    matches!(
        stem.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "CONIN$"
            | "CONOUT$"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

/// Renders a strict CSP zero-JS HTML summary card for an optical Base45 QR `SyncFrontier` sheet.
pub fn render_optical_frontier_card_html(
    workspace_id: &str,
    repo_head_short: &str,
    frame_count: u8,
    signature_verified: bool,
    airgap_enforced: bool,
) -> Result<String, WebErrorCode> {
    if workspace_id.is_empty()
        || workspace_id.len() > 64
        || workspace_id == "."
        || workspace_id == ".."
        || workspace_id.starts_with('-')
        || workspace_id.starts_with('.')
        || workspace_id.ends_with('.')
        || workspace_id.contains("..")
        || is_windows_reserved_stem(workspace_id)
        || !workspace_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b':'))
    {
        return Err(WebErrorCode::CameraAccessAborted);
    }
    if !(4..=64).contains(&repo_head_short.len())
        || !repo_head_short.bytes().all(|b| b.is_ascii_hexdigit())
        || !repo_head_short.bytes().any(|b| b != b'0')
    {
        return Err(WebErrorCode::CameraAccessAborted);
    }
    if frame_count == 0 || frame_count > OPTICAL_FRONTIER_MAX_FRAMES {
        return Err(WebErrorCode::CameraAccessAborted);
    }
    let status = if signature_verified {
        "SIG:VERIFIED"
    } else {
        "SIG:UNVERIFIED"
    };
    let airgap_suffix = if airgap_enforced { " AIRGAP" } else { "" };
    Ok(format!(
        "<section class=\"pn-optical-frontier\" data-airgap=\"{airgap_enforced}\" data-verified=\"{signature_verified}\" data-frames=\"{frame_count}\"><span class=\"pn-optical-ws\">{workspace_id}</span> <code class=\"pn-optical-head\">{repo_head_short}</code> <span class=\"pn-optical-status\">{status}{airgap_suffix}</span></section>"
    ))
}

/// Decodes one optical `SRX-FRONTIER-V1:<idx>/<total>:<base45>` QR frame into binary bytes fail-closed.
pub fn decode_optical_frontier_qr_frame(frame: &str) -> Result<(u8, u8, Vec<u8>), WebErrorCode> {
    if frame.len() > OPTICAL_FRONTIER_MAX_FRAME_BYTES {
        return Err(WebErrorCode::CameraAccessAborted);
    }
    let rest = frame
        .strip_prefix(OPTICAL_FRONTIER_QR_PREFIX)
        .ok_or(WebErrorCode::CameraAccessAborted)?;
    let (header, b45) = rest
        .split_once(':')
        .ok_or(WebErrorCode::CameraAccessAborted)?;
    let (idx_s, total_s) = header
        .split_once('/')
        .ok_or(WebErrorCode::CameraAccessAborted)?;
    if idx_s.len() != 1 || total_s.len() != 1 {
        return Err(WebErrorCode::CameraAccessAborted);
    }
    let idx_b = idx_s.as_bytes()[0];
    let total_b = total_s.as_bytes()[0];
    if !matches!(idx_b, b'1'..=b'8') || !matches!(total_b, b'1'..=b'8') {
        return Err(WebErrorCode::CameraAccessAborted);
    }
    let idx = idx_b - b'0';
    let total = total_b - b'0';
    if idx == 0 || total == 0 || idx > total || total > OPTICAL_FRONTIER_MAX_FRAMES {
        return Err(WebErrorCode::CameraAccessAborted);
    }
    let bytes = b45.as_bytes();
    if bytes.is_empty()
        || bytes.len() > OPTICAL_FRONTIER_MAX_PAYLOAD_BASE45_CHARS
        || bytes.len() % 3 == 1
    {
        return Err(WebErrorCode::CameraAccessAborted);
    }
    let mut out = Vec::with_capacity((bytes.len() / 3) * 2 + usize::from(bytes.len() % 3 == 2));
    let mut i = 0usize;
    while i + 3 <= bytes.len() {
        let c = base45_digit(bytes[i]).ok_or(WebErrorCode::CameraAccessAborted)?;
        let d = base45_digit(bytes[i + 1]).ok_or(WebErrorCode::CameraAccessAborted)?;
        let e = base45_digit(bytes[i + 2]).ok_or(WebErrorCode::CameraAccessAborted)?;
        let val = c + d * 45 + e * 2025;
        if val > 65_535 {
            return Err(WebErrorCode::CameraAccessAborted);
        }
        out.push((val >> 8) as u8);
        out.push((val & 0xFF) as u8);
        i += 3;
    }
    if bytes.len() % 3 == 2 {
        let c = base45_digit(bytes[i]).ok_or(WebErrorCode::CameraAccessAborted)?;
        let d = base45_digit(bytes[i + 1]).ok_or(WebErrorCode::CameraAccessAborted)?;
        let val = c + d * 45;
        if val > 255 {
            return Err(WebErrorCode::CameraAccessAborted);
        }
        out.push(val as u8);
    }
    if out.is_empty() || out.len() > OPTICAL_FRONTIER_MAX_BINARY_BYTES {
        return Err(WebErrorCode::CameraAccessAborted);
    }
    Ok((idx, total, out))
}
