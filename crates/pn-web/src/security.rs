//! Origin isolation, Document vs. Worker CSP split, `SRX-WEB-E01`..`E05`, and `W5` budgets.

use core::fmt;

use pn_core::is_unsafe_ui_char;

/// Maximum gzipped `srx-web` bundle budget (`2.0 MiB`).
pub const MAX_WEB_BUNDLE_GZIP_BYTES: usize = 2 * 1024 * 1024;

/// Maximum RSS growth allowed across a TV kiosk soak window (`120 MiB`).
pub const MAX_TV_SOAK_RSS_SLOPE_BYTES: u64 = 120 * 1024 * 1024;

/// Minimum duration for the TV kiosk soak gate (`72` hours).
pub const TV_SOAK_MIN_HOURS: u32 = 72;

/// Maximum single-use TTL for web pairing tickets (`120` seconds).
pub const PAIRING_TICKET_MAX_TTL_SECS: u64 = 120;

/// Maximum concurrent active camera tracks retained by [`CameraGuard`] (`CameraGuard32` parity).
pub const MAX_ACTIVE_CAMERA_TRACKS: usize = 32;

/// Maximum relay origins accepted by [`worker_csp`] and [`validate_relay_dial`].
pub const MAX_RELAY_ALLOWLIST_ORIGINS: usize = 64;

/// Maximum byte length permitted for one relay origin entry.
pub const MAX_RELAY_ORIGIN_BYTES: usize = 256;

/// Maximum byte length permitted for one relay dial URL.
pub const MAX_RELAY_URL_BYTES: usize = 2_048;

/// Exact `Cross-Origin-Opener-Policy` header for `index.html`.
pub const DOCUMENT_COOP: &str = "same-origin";

/// Exact `Cross-Origin-Embedder-Policy` header for `index.html`.
pub const DOCUMENT_COEP: &str = "require-corp";

/// Exact `X-Frame-Options` header for `index.html`.
pub const DOCUMENT_XFO: &str = "DENY";

/// Exact top-level Document CSP header locking `connect-src` to `'self'`.
pub const DOCUMENT_CSP: &str = "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self' blob: data:; connect-src 'self'; worker-src 'self'; frame-ancestors 'none'; base-uri 'none'; object-src 'none'";

/// Normative `srx-web` error codes from `specs/surfaces.md` Section 6.8.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WebErrorCode {
    /// `SRX-WEB-E01`: host lacks `crossOriginIsolated` or `WebCrypto`.
    OriginIsolationMissing,
    /// `SRX-WEB-E02`: pairing ticket or `/r/<slug>` is expired, replayed, rate-limited, or malformed.
    PairingTicketRejected,
    /// `SRX-WEB-E03`: relay URL violates Worker `connect-src` allowlist or `AirgapLocal`.
    RelayConnectBlocked,
    /// `SRX-WEB-E04`: `Noise IK/XX` inner E2EE handshake or `SAS` check failed.
    InnerE2eeHandshakeFailed,
    /// `SRX-WEB-E05`: camera permission denied or track setup aborted.
    CameraAccessAborted,
}

impl WebErrorCode {
    /// Returns the normative identifier string (`SRX-WEB-E01`..`E05`).
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::OriginIsolationMissing => "SRX-WEB-E01",
            Self::PairingTicketRejected => "SRX-WEB-E02",
            Self::RelayConnectBlocked => "SRX-WEB-E03",
            Self::InnerE2eeHandshakeFailed => "SRX-WEB-E04",
            Self::CameraAccessAborted => "SRX-WEB-E05",
        }
    }
}

impl fmt::Display for WebErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OriginIsolationMissing => {
                f.write_str("SRX-WEB-E01: origin isolation or WebCrypto missing")
            }
            Self::PairingTicketRejected => f.write_str("SRX-WEB-E02: pairing ticket rejected"),
            Self::RelayConnectBlocked => f.write_str("SRX-WEB-E03: relay connection blocked"),
            Self::InnerE2eeHandshakeFailed => {
                f.write_str("SRX-WEB-E04: inner E2EE handshake failed")
            }
            Self::CameraAccessAborted => f.write_str("SRX-WEB-E05: camera access aborted"),
        }
    }
}

impl core::error::Error for WebErrorCode {}

/// Returns the exact four top-level Document security headers for `index.html`.
#[must_use]
pub const fn document_headers() -> [(&'static str, &'static str); 4] {
    [
        ("Cross-Origin-Opener-Policy", DOCUMENT_COOP),
        ("Cross-Origin-Embedder-Policy", DOCUMENT_COEP),
        ("X-Frame-Options", DOCUMENT_XFO),
        ("Content-Security-Policy", DOCUMENT_CSP),
    ]
}

fn is_valid_port(port: &str) -> bool {
    !port.is_empty()
        && !port.starts_with('0')
        && port.len() <= 5
        && port.bytes().all(|b| b.is_ascii_digit())
        && port.parse::<u16>().is_ok_and(|p| p >= 1)
}

fn is_numeric_or_hex_ipv4_label(label: &str) -> bool {
    let bytes = label.as_bytes();
    if bytes.is_empty() {
        return false;
    }
    if bytes.iter().all(u8::is_ascii_digit) {
        return true;
    }
    bytes.len() >= 2
        && bytes[0] == b'0'
        && matches!(bytes[1], b'x' | b'X')
        && bytes[2..].iter().all(u8::is_ascii_hexdigit)
}

fn is_valid_hostname(host: &str) -> bool {
    if host.is_empty() || host.len() > 253 {
        return false;
    }
    let mut last_label = "";
    for label in host.split('.') {
        if label.is_empty()
            || label.len() > 63
            || label.starts_with('-')
            || label.ends_with('-')
            || !label
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            return false;
        }
        last_label = label;
    }
    !is_numeric_or_hex_ipv4_label(last_label)
}

fn is_allowed_relay_ipv6(addr: core::net::Ipv6Addr) -> bool {
    let segs = addr.segments();
    let is_link_local = (segs[0] & 0xffc0) == 0xfe80;
    let is_ipv4_compat = !addr.is_loopback() && segs[..6] == [0; 6];
    let is_siit_translated = segs[..6] == [0, 0, 0, 0, 0xffff, 0];
    let is_local_nat64 = segs[0] == 0x0064 && segs[1] == 0xff9b && segs[2] == 0x0001;
    let is_teredo = segs[0] == 0x2001 && segs[1] == 0x0000;
    let is_nat64_disallowed = segs[..6] == [0x0064, 0xff9b, 0, 0, 0, 0] && {
        let [a, b] = segs[6].to_be_bytes();
        let [c, d] = segs[7].to_be_bytes();
        !is_allowed_relay_ipv4(core::net::Ipv4Addr::new(a, b, c, d))
    };
    let is_6to4_disallowed = segs[0] == 0x2002 && {
        let [a, b] = segs[1].to_be_bytes();
        let [c, d] = segs[2].to_be_bytes();
        !is_allowed_relay_ipv4(core::net::Ipv4Addr::new(a, b, c, d))
    };
    !addr.is_unspecified()
        && !is_link_local
        && !addr.is_multicast()
        && addr.to_ipv4_mapped().is_none()
        && !is_ipv4_compat
        && !is_siit_translated
        && !is_local_nat64
        && !is_teredo
        && !is_nat64_disallowed
        && !is_6to4_disallowed
}

fn is_allowed_relay_ipv4(addr: core::net::Ipv4Addr) -> bool {
    !addr.is_unspecified() && !addr.is_link_local() && !addr.is_multicast() && !addr.is_broadcast()
}

fn is_dot_dot_segment(seg: &str) -> bool {
    seg == ".."
        || seg.eq_ignore_ascii_case("%2e%2e")
        || seg.eq_ignore_ascii_case(".%2e")
        || seg.eq_ignore_ascii_case("%2e.")
}

fn has_unsafe_relay_suffix(rest: &str) -> bool {
    if rest.starts_with("//") {
        return true;
    }
    let path = rest.split_once('?').map_or(rest, |(p, _)| p);
    if path.split('/').any(is_dot_dot_segment) {
        return true;
    }
    let bytes = rest.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len()
                || !bytes[i + 1].is_ascii_hexdigit()
                || !bytes[i + 2].is_ascii_hexdigit()
            {
                return true;
            }
            let code = &bytes[i + 1..i + 3];
            if code.eq_ignore_ascii_case(b"00")
                || code.eq_ignore_ascii_case(b"0a")
                || code.eq_ignore_ascii_case(b"0d")
                || code.eq_ignore_ascii_case(b"2f")
                || code.eq_ignore_ascii_case(b"5c")
            {
                return true;
            }
            i += 3;
            continue;
        }
        i += 1;
    }
    false
}

fn is_valid_relay_origin(origin: &str) -> bool {
    if origin.is_empty()
        || origin.len() > MAX_RELAY_ORIGIN_BYTES
        || !origin.bytes().all(|b| (0x21..=0x7E).contains(&b))
        || origin.bytes().any(|b| {
            matches!(
                b,
                b';' | b'*' | b',' | b'\'' | b'"' | b'\\' | b'@' | b'?' | b'#'
            )
        })
    {
        return false;
    }
    let Some((scheme, authority)) = origin.split_once("://") else {
        return false;
    };
    if authority.is_empty() || authority.contains('/') {
        return false;
    }
    let (host, port_opt) = if let Some(after_open) = authority.strip_prefix('[') {
        let Some((ipv6, tail)) = after_open.split_once(']') else {
            return false;
        };
        let Ok(addr) = ipv6.parse::<core::net::Ipv6Addr>() else {
            return false;
        };
        if !is_allowed_relay_ipv6(addr) {
            return false;
        }
        let port_opt = if tail.is_empty() {
            None
        } else if let Some(port) = tail.strip_prefix(':') {
            Some(port)
        } else {
            return false;
        };
        (ipv6, port_opt)
    } else if let Some((h, p)) = authority.split_once(':') {
        if p.contains(':') {
            return false;
        }
        (h, Some(p))
    } else {
        (authority, None)
    };
    if let Some(port) = port_opt
        && !is_valid_port(port)
    {
        return false;
    }
    match scheme {
        "https" | "wss" => {
            if authority.starts_with('[') {
                true
            } else if let Ok(ipv4) = host.parse::<core::net::Ipv4Addr>() {
                is_allowed_relay_ipv4(ipv4)
            } else {
                is_valid_hostname(host)
            }
        }
        "http" | "ws" => host == "127.0.0.1",
        _ => false,
    }
}

/// Builds the Dedicated Worker CSP header scoped strictly to validated relay origins.
pub fn worker_csp(relay_origins: &[&str]) -> Result<String, WebErrorCode> {
    if relay_origins.len() > MAX_RELAY_ALLOWLIST_ORIGINS {
        return Err(WebErrorCode::RelayConnectBlocked);
    }
    let mut csp = String::from("default-src 'none'; connect-src 'self'");
    let mut seen: Vec<&str> = Vec::with_capacity(relay_origins.len());
    for &origin in relay_origins {
        if !is_valid_relay_origin(origin) {
            return Err(WebErrorCode::RelayConnectBlocked);
        }
        if !seen
            .iter()
            .any(|existing| existing.eq_ignore_ascii_case(origin))
        {
            seen.push(origin);
            csp.push(' ');
            csp.push_str(origin);
        }
    }
    Ok(csp)
}

/// Browser runtime capabilities evaluated fail-closed at startup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BrowserCapabilities {
    pub cross_origin_isolated: bool,
    pub web_crypto: bool,
    pub has_navigator_gpu: bool,
    pub airgap_local: bool,
}

/// Verifies `crossOriginIsolated` (`COOP`/`COEP`) and `WebCrypto` availability (`SRX-WEB-E01`).
pub const fn validate_origin_isolation(caps: &BrowserCapabilities) -> Result<(), WebErrorCode> {
    if !caps.cross_origin_isolated || !caps.web_crypto {
        return Err(WebErrorCode::OriginIsolationMissing);
    }
    Ok(())
}

/// Validates pairing ticket TTL, replay, rate-limit, and `/r/<slug>` grammar (`SRX-WEB-E02`).
pub fn validate_pairing_ticket(
    age_secs: u64,
    replayed: bool,
    rate_limited: bool,
    slug: &str,
) -> Result<(), WebErrorCode> {
    if age_secs > PAIRING_TICKET_MAX_TTL_SECS || replayed || rate_limited {
        return Err(WebErrorCode::PairingTicketRejected);
    }
    if slug.is_empty()
        || slug.len() > 64
        || slug.starts_with('-')
        || is_windows_reserved_stem(slug)
        || !slug
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(WebErrorCode::PairingTicketRejected);
    }
    Ok(())
}

/// Validates a relay dial URL against `AirgapLocal` closure and the Worker allowlist (`SRX-WEB-E03`).
pub fn validate_relay_dial(
    url: &str,
    allowlist: &[&str],
    airgap_local: bool,
) -> Result<(), WebErrorCode> {
    if airgap_local
        || url.is_empty()
        || url.len() > MAX_RELAY_URL_BYTES
        || allowlist.len() > MAX_RELAY_ALLOWLIST_ORIGINS
        || url.chars().any(|c| {
            !c.is_ascii()
                || is_unsafe_ui_char(c)
                || c.is_ascii_whitespace()
                || matches!(c, ';' | '*' | '\\' | '\'' | '"' | '#' | '@')
        })
    {
        return Err(WebErrorCode::RelayConnectBlocked);
    }
    let allowed = allowlist.iter().any(|&origin| {
        if !is_valid_relay_origin(origin) {
            return false;
        }
        url == origin
            || url
                .strip_prefix(origin)
                .is_some_and(|rest| rest.starts_with('/') && !has_unsafe_relay_suffix(rest))
    });
    if !allowed {
        return Err(WebErrorCode::RelayConnectBlocked);
    }
    Ok(())
}

/// Tracks QR camera `MediaStreamTrack` handles for immediate teardown on decode or abort (`SRX-WEB-E05`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CameraGuard {
    active_tracks: Vec<u64>,
    stopped_tracks: u64,
    explicit_user_click: bool,
}

impl Drop for CameraGuard {
    fn drop(&mut self) {
        let _ = self.stop_all_tracks();
    }
}

impl CameraGuard {
    /// Creates a new camera guard with zero active tracks.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            active_tracks: Vec::new(),
            stopped_tracks: 0,
            explicit_user_click: false,
        }
    }

    /// Requests one camera track; stops all active tracks and returns `SRX-WEB-E05` on failure.
    pub fn request_track(
        &mut self,
        track_id: u64,
        user_clicked: bool,
        permission_granted: bool,
    ) -> Result<(), WebErrorCode> {
        self.explicit_user_click = user_clicked;
        if !user_clicked || !permission_granted {
            let _ = self.stop_all_tracks();
            return Err(WebErrorCode::CameraAccessAborted);
        }
        if self.active_tracks.contains(&track_id) {
            return Ok(());
        }
        if self.active_tracks.len() >= MAX_ACTIVE_CAMERA_TRACKS {
            return Err(WebErrorCode::CameraAccessAborted);
        }
        self.active_tracks.push(track_id);
        Ok(())
    }

    /// Immediately stops all active `MediaStreamTrack` handles.
    pub fn stop_all_tracks(&mut self) -> usize {
        let count = self.active_tracks.len();
        self.active_tracks.clear();
        self.stopped_tracks = self.stopped_tracks.saturating_add(count as u64);
        count
    }

    /// Returns the number of currently active camera tracks.
    #[must_use]
    pub fn active_track_count(&self) -> usize {
        self.active_tracks.len()
    }

    /// Returns total camera tracks stopped across the lifetime of this guard.
    #[must_use]
    pub const fn stopped_tracks(&self) -> u64 {
        self.stopped_tracks
    }

    /// Reports whether the latest track request came from an explicit user click.
    #[must_use]
    pub const fn explicit_user_click(&self) -> bool {
        self.explicit_user_click
    }

    /// Stops all active camera tracks unconditionally and validates one optical Base45 QR frame.
    pub fn complete_optical_qr_scan(&mut self, frame: &str) -> Result<(u8, u8), WebErrorCode> {
        let _ = self.stop_all_tracks();
        validate_optical_frontier_qr_frame(frame)
    }
}

/// Fail-closed multi-frame collector for out-of-order optical Base45 QR scans.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpticalQrFrameCollector {
    expected_total: Option<u8>,
    frames: [Option<String>; OPTICAL_FRONTIER_MAX_FRAMES as usize],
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

const BASE45_ALPHABET: &[u8; 45] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";

fn base45_digit(byte: u8) -> Option<u32> {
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

fn is_windows_reserved_stem(id: &str) -> bool {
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

/// Measured artifact metrics evaluated by [`check_w5_bundle_budget`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WebBundleMetrics {
    pub gzip_bytes: usize,
    pub contains_wgpu: bool,
    pub contains_naga: bool,
    pub contains_font_binaries: bool,
}

/// Enforces the `W5` single-bundle budget (`<= 2.0 MiB` gzip, zero `wgpu`, `naga`, or font binaries).
#[must_use]
pub const fn check_w5_bundle_budget(metrics: &WebBundleMetrics) -> bool {
    metrics.gzip_bytes <= MAX_WEB_BUNDLE_GZIP_BYTES
        && !metrics.contains_wgpu
        && !metrics.contains_naga
        && !metrics.contains_font_binaries
}

/// Enforces the `72 h` TV kiosk soak RSS slope ceiling (`<= 120 MiB`).
#[must_use]
pub const fn check_tv_soak_slope(
    rss_start_bytes: u64,
    rss_end_bytes: u64,
    elapsed_hours: u32,
) -> bool {
    elapsed_hours >= TV_SOAK_MIN_HOURS
        && rss_end_bytes.saturating_sub(rss_start_bytes) <= MAX_TV_SOAK_RSS_SLOPE_BYTES
}

/// Fixed binary wire length for DTN spool telemetry matching `shulni`, `srx-kit`, and `srx-mobile`.
pub const DTN_TELEMETRY_WIRE_BYTES: usize = 17;

/// Renders a strict CSP zero-JS DTN spool HUD badge directly from a 17-byte binary wire frame.
///
/// Fails closed on invalid length, unknown transport mode, non-zero counters while disabled,
/// integer overflow, or `queued < control + bulk`. Returns an empty string when `airgap_local`
/// is true or the transport mode is disabled (`0`).
pub fn render_dtn_spool_hud_from_wire_html(
    airgap_local: bool,
    raw: &[u8],
) -> Result<String, WebErrorCode> {
    if raw.len() != DTN_TELEMETRY_WIRE_BYTES {
        return Err(WebErrorCode::PairingTicketRejected);
    }
    let mode = raw[0];
    let queued = u32::from_le_bytes([raw[1], raw[2], raw[3], raw[4]]);
    let control = u32::from_le_bytes([raw[5], raw[6], raw[7], raw[8]]);
    let bulk = u32::from_le_bytes([raw[9], raw[10], raw[11], raw[12]]);
    let tombstones = u32::from_le_bytes([raw[13], raw[14], raw[15], raw[16]]);
    let label = match mode {
        0 => {
            if queued != 0 || control != 0 || bulk != 0 || tombstones != 0 {
                return Err(WebErrorCode::PairingTicketRejected);
            }
            return Ok(String::new());
        }
        1 => "GATT",
        2 => "L2CAP",
        _ => return Err(WebErrorCode::PairingTicketRejected),
    };
    let min_q = control
        .checked_add(bulk)
        .ok_or(WebErrorCode::PairingTicketRejected)?;
    if queued < min_q {
        return Err(WebErrorCode::PairingTicketRejected);
    }
    if airgap_local {
        return Ok(String::new());
    }
    Ok(render_dtn_spool_hud_html(
        false,
        true,
        Some(label),
        queued,
        control,
        bulk,
        tombstones,
    ))
}

/// Renders a fail-closed DTN spool HUD badge for the pure-Rust web shell.
///
/// Returns an empty string when `airgap_local` is true, `radio_active` is false,
/// or `transport_label` is not `"GATT"` or `"L2CAP"`.
#[must_use]
pub fn render_dtn_spool_hud_html(
    airgap_local: bool,
    radio_active: bool,
    transport_label: Option<&str>,
    queued: u32,
    control: u32,
    bulk: u32,
    tombstones: u32,
) -> String {
    if airgap_local || !radio_active {
        return String::new();
    }
    let Some(label) = transport_label else {
        return String::new();
    };
    if !matches!(label, "GATT" | "L2CAP") {
        return String::new();
    }
    let Some(sum) = control.checked_add(bulk) else {
        return String::new();
    };
    let effective_queued = queued.max(sum);
    format!(
        "<span class=\"pn-dtn-hud\" data-transport=\"{label}\">[BLE:{label}] q={effective_queued} ctrl={control} bulk={bulk} tomb={tombstones}</span>"
    )
}

/// Number of quantized horizontal CSS grid columns for hidden IME placement (`style-src 'self'`).
pub const IME_GRID_CSS_COLS: usize = 16;

/// Number of quantized vertical CSS grid rows for hidden IME placement (`style-src 'self'`).
pub const IME_GRID_CSS_ROWS: usize = 16;

/// Static CSS rules for the pull-only `sr-only` ARIA mirror and quantized IME grid (`VER-SURF-67`).
pub const STATIC_ARIA_MIRROR_CSS: &str = ".pn-sr-only{position:absolute;width:1px;height:1px;padding:0;margin:-1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap;border:0}\n.pn-aria-mirror[data-safety-inert=\"true\"] .pn-aria-node:not([role=\"alert\"]):not([role=\"alertdialog\"]){pointer-events:none}\n.pn-ime-grid{position:fixed;opacity:0;width:1px;height:16px}\n.pn-ime-c0{left:0%}.pn-ime-c1{left:6.25%}.pn-ime-c2{left:12.5%}.pn-ime-c3{left:18.75%}.pn-ime-c4{left:25%}.pn-ime-c5{left:31.25%}.pn-ime-c6{left:37.5%}.pn-ime-c7{left:43.75%}.pn-ime-c8{left:50%}.pn-ime-c9{left:56.25%}.pn-ime-c10{left:62.5%}.pn-ime-c11{left:68.75%}.pn-ime-c12{left:75%}.pn-ime-c13{left:81.25%}.pn-ime-c14{left:87.5%}.pn-ime-c15{left:93.75%}\n.pn-ime-r0{top:0%}.pn-ime-r1{top:6.25%}.pn-ime-r2{top:12.5%}.pn-ime-r3{top:18.75%}.pn-ime-r4{top:25%}.pn-ime-r5{top:31.25%}.pn-ime-r6{top:37.5%}.pn-ime-r7{top:43.75%}.pn-ime-r8{top:50%}.pn-ime-r9{top:56.25%}.pn-ime-r10{top:62.5%}.pn-ime-r11{top:68.75%}.pn-ime-r12{top:75%}.pn-ime-r13{top:81.25%}.pn-ime-r14{top:87.5%}.pn-ime-r15{top:93.75%}";

fn consume_html_comment(bytes: &[u8], start: usize) -> Option<usize> {
    if bytes.get(start + 4) == Some(&b'>') {
        return Some(start + 5);
    }
    if bytes.get(start + 4..start + 6) == Some(b"->") {
        return Some(start + 6);
    }
    let mut c = start + 4;
    while c < bytes.len() {
        if bytes.get(c..c + 3) == Some(b"-->") {
            return Some(c + 3);
        }
        if bytes.get(c..c + 4) == Some(b"--!>") {
            return Some(c + 4);
        }
        c += 1;
    }
    None
}

fn consume_html_declaration_or_pi(bytes: &[u8], start: usize) -> Option<usize> {
    if bytes.len() >= start + 16
        && bytes[start + 1..start + 16].eq_ignore_ascii_case(b"?xml-stylesheet")
        && (start + 16 == bytes.len()
            || bytes[start + 16].is_ascii_whitespace()
            || bytes[start + 16].is_ascii_control()
            || matches!(bytes[start + 16], b'?' | b'>'))
    {
        return None;
    }
    let mut c = start + 2;
    while c < bytes.len() {
        if bytes[c] == b'<' {
            return None;
        }
        if bytes[c] == b'>' {
            return Some(c + 1);
        }
        c += 1;
    }
    None
}

/// Verifies HTML contains zero inline `style=` attributes and zero `<style>` tags (`VER-SURF-67`).
#[must_use]
pub fn validate_no_inline_style_attr(html: &str) -> bool {
    let bytes = html.as_bytes();
    if bytes.contains(&0) {
        return false;
    }
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] != b'<' {
            i += 1;
            continue;
        }
        if bytes.get(i..i + 4) == Some(b"<!--") {
            let Some(next) = consume_html_comment(bytes, i) else {
                return false;
            };
            i = next;
            continue;
        }
        if matches!(bytes.get(i + 1), Some(b'!' | b'?')) {
            let Some(next) = consume_html_declaration_or_pi(bytes, i) else {
                return false;
            };
            i = next;
            continue;
        }

        i += 1;
        let is_closing = i < bytes.len() && bytes[i] == b'/';
        if is_closing {
            i += 1;
        }
        let tag_start = i;
        while i < bytes.len()
            && (bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b'-' | b'_' | b':'))
        {
            i += 1;
        }
        let tag_name = &bytes[tag_start..i];
        let is_style_tag = tag_name.eq_ignore_ascii_case(b"style")
            || (tag_name.len() >= 6
                && tag_name[tag_name.len() - 6..].eq_ignore_ascii_case(b":style"));
        if !is_closing
            && is_style_tag
            && (i == bytes.len()
                || bytes[i].is_ascii_whitespace()
                || bytes[i].is_ascii_control()
                || matches!(bytes[i], b'>' | b'/'))
        {
            return false;
        }

        let mut tag_closed = false;
        while i < bytes.len() {
            while i < bytes.len()
                && (bytes[i].is_ascii_whitespace()
                    || bytes[i].is_ascii_control()
                    || bytes[i] == b'/')
            {
                i += 1;
            }
            if i >= bytes.len() {
                return false;
            }
            if bytes[i] == b'>' {
                i += 1;
                tag_closed = true;
                break;
            }
            let attr_start = i;
            while i < bytes.len()
                && !bytes[i].is_ascii_whitespace()
                && !bytes[i].is_ascii_control()
                && !matches!(bytes[i], b'/' | b'>' | b'=')
            {
                i += 1;
            }
            let attr_name = &bytes[attr_start..i];
            while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i].is_ascii_control())
            {
                i += 1;
            }
            if i < bytes.len() && bytes[i] == b'=' {
                if attr_name.eq_ignore_ascii_case(b"style") {
                    return false;
                }
                i += 1;
                while i < bytes.len()
                    && (bytes[i].is_ascii_whitespace() || bytes[i].is_ascii_control())
                {
                    i += 1;
                }
                if i >= bytes.len() {
                    return false;
                }
                if matches!(bytes[i], b'"' | b'\'') {
                    let q = bytes[i];
                    i += 1;
                    while i < bytes.len() && bytes[i] != q {
                        i += 1;
                    }
                    if i >= bytes.len() {
                        return false;
                    }
                    i += 1;
                } else {
                    while i < bytes.len()
                        && !bytes[i].is_ascii_whitespace()
                        && !bytes[i].is_ascii_control()
                        && bytes[i] != b'>'
                    {
                        i += 1;
                    }
                }
            }
        }
        if !tag_closed {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod dtn_hud_tests {
    use super::*;

    #[test]
    fn dtn_spool_hud_html_fails_closed_under_airgap_and_invalid_labels() {
        assert_eq!(
            render_dtn_spool_hud_html(true, true, Some("L2CAP"), 3, 1, 2, 0),
            ""
        );
        assert_eq!(
            render_dtn_spool_hud_html(false, false, Some("GATT"), 3, 1, 2, 0),
            ""
        );
        assert_eq!(
            render_dtn_spool_hud_html(false, true, Some("INVALID"), 3, 1, 2, 0),
            ""
        );
        assert_eq!(render_dtn_spool_hud_html(false, true, None, 3, 1, 2, 0), "");
        assert_eq!(
            render_dtn_spool_hud_html(false, true, Some("GATT"), 1, 2, 1, 4),
            "<span class=\"pn-dtn-hud\" data-transport=\"GATT\">[BLE:GATT] q=3 ctrl=2 bulk=1 tomb=4</span>"
        );
        assert_eq!(
            render_dtn_spool_hud_html(false, true, Some("L2CAP"), 5, 2, 3, 1),
            "<span class=\"pn-dtn-hud\" data-transport=\"L2CAP\">[BLE:L2CAP] q=5 ctrl=2 bulk=3 tomb=1</span>"
        );
        assert_eq!(
            render_dtn_spool_hud_html(false, true, Some("GATT"), u32::MAX, u32::MAX, 1, 0),
            ""
        );
    }

    #[test]
    fn dtn_spool_hud_from_wire_html_validates_binary_frame_and_enforces_airgap() {
        let mut l2cap = [0u8; DTN_TELEMETRY_WIRE_BYTES];
        l2cap[0] = 2;
        l2cap[1..5].copy_from_slice(&5u32.to_le_bytes());
        l2cap[5..9].copy_from_slice(&2u32.to_le_bytes());
        l2cap[9..13].copy_from_slice(&3u32.to_le_bytes());
        l2cap[13..17].copy_from_slice(&1u32.to_le_bytes());

        let Ok(html) = render_dtn_spool_hud_from_wire_html(false, &l2cap) else {
            panic!("expected valid L2CAP HUD HTML");
        };
        assert!(validate_no_inline_style_attr(&html));
        assert_eq!(
            html,
            "<span class=\"pn-dtn-hud\" data-transport=\"L2CAP\">[BLE:L2CAP] q=5 ctrl=2 bulk=3 tomb=1</span>"
        );
        assert_eq!(
            render_dtn_spool_hud_from_wire_html(true, &l2cap),
            Ok(String::new())
        );

        let mut gatt = l2cap;
        gatt[0] = 1;
        assert_eq!(
            render_dtn_spool_hud_from_wire_html(false, &gatt),
            Ok("<span class=\"pn-dtn-hud\" data-transport=\"GATT\">[BLE:GATT] q=5 ctrl=2 bulk=3 tomb=1</span>".to_owned())
        );
        assert_eq!(
            render_dtn_spool_hud_from_wire_html(false, &[0u8; DTN_TELEMETRY_WIRE_BYTES]),
            Ok(String::new())
        );

        let mut bad_mode = l2cap;
        bad_mode[0] = 9;
        let mut bad_disabled = [0u8; DTN_TELEMETRY_WIRE_BYTES];
        bad_disabled[1..5].copy_from_slice(&1u32.to_le_bytes());
        let mut bad_overflow = l2cap;
        bad_overflow[5..9].copy_from_slice(&u32::MAX.to_le_bytes());
        bad_overflow[9..13].copy_from_slice(&1u32.to_le_bytes());
        let mut bad_queued = l2cap;
        bad_queued[1..5].copy_from_slice(&4u32.to_le_bytes());
        let trailing = [0u8; DTN_TELEMETRY_WIRE_BYTES + 1];
        for bad in [
            &l2cap[..16],
            &trailing[..],
            &bad_mode[..],
            &bad_disabled[..],
            &bad_overflow[..],
            &bad_queued[..],
        ] {
            assert_eq!(
                render_dtn_spool_hud_from_wire_html(false, bad),
                Err(WebErrorCode::PairingTicketRejected)
            );
        }
    }

    #[test]
    fn relay_origin_and_dial_reject_loopback_prefix_userinfo_backslash_and_csp_injection() {
        assert!(worker_csp(&["http://127.0.0.1", "ws://127.0.0.1:8080"]).is_ok());
        assert!(worker_csp(&["https://[::1]:8443", "wss://relay.sharbh.dev:443"]).is_ok());
        for bad in [
            "http://127.0.0.1.evil.com",
            "ws://127.0.0.1.nip.io:8080",
            "http://127.0.0.1@evil.com",
            "https://relay.sharbh.dev@evil.com",
            "https://relay.sharbh.dev\\evil.com",
            "https://relay.sharbh.dev,evil.com",
            "https://relay.sharbh.dev'unsafe-inline'",
            "https://:443",
            "https://relay.sharbh.dev:",
            "https://relay.sharbh.dev:0",
            "https://relay.sharbh.dev:99999",
            "https://relay.sharbh.dev:abc",
            "https://[::1",
            "https://relay.sharbh.dev\0",
        ] {
            assert_eq!(
                worker_csp(&[bad]),
                Err(WebErrorCode::RelayConnectBlocked),
                "expected bad origin rejected: {bad}"
            );
            assert_eq!(
                validate_relay_dial(bad, &[bad], false),
                Err(WebErrorCode::RelayConnectBlocked),
                "expected bad dial rejected: {bad}"
            );
        }
        let allow = ["https://relay.sharbh.dev"];
        assert_eq!(
            validate_relay_dial("https://relay.sharbh.dev/\\evil.com", &allow, false),
            Err(WebErrorCode::RelayConnectBlocked)
        );
        assert_eq!(
            validate_relay_dial("https://relay.sharbh.dev/r/ok\u{202E}", &allow, false),
            Err(WebErrorCode::RelayConnectBlocked)
        );
        assert_eq!(
            validate_relay_dial("https://relay.sharbh.dev/r/ok\0", &allow, false),
            Err(WebErrorCode::RelayConnectBlocked)
        );

        let long_label = format!("https://{}.dev", "a".repeat(64));
        for bad_rfc in [
            "https://[:::]",
            "https://[1:2:3:4:5:6:7:8:9]",
            "https://[g::1]",
            "https://a.-b.dev",
            "https://a-.b.dev",
            long_label.as_str(),
        ] {
            assert_eq!(
                worker_csp(&[bad_rfc]),
                Err(WebErrorCode::RelayConnectBlocked),
                "expected invalid host/IPv6 rejected: {bad_rfc}"
            );
        }
        assert_eq!(
            worker_csp(&[
                "https://relay.sharbh.dev",
                "https://relay.sharbh.dev",
                "wss://[::1]:443",
            ]),
            Ok(
                "default-src 'none'; connect-src 'self' https://relay.sharbh.dev wss://[::1]:443"
                    .to_owned()
            )
        );
    }
}

#[cfg(test)]
mod optical_qr_tests {
    use super::*;

    #[test]
    fn optical_frontier_qr_frame_validates_rfc9285_and_fails_closed() {
        assert_eq!(
            validate_optical_frontier_qr_frame("SRX-FRONTIER-V1:1/2:BB8"),
            Ok((1, 2))
        );
        assert_eq!(
            validate_optical_frontier_qr_frame("SRX-FRONTIER-V1:2/2:%69 VD92EX0"),
            Ok((2, 2))
        );
        let oversize = format!(
            "{OPTICAL_FRONTIER_QR_PREFIX}1/1:{}",
            "0".repeat(OPTICAL_FRONTIER_MAX_BASE45_CHARS + 1)
        );
        let rejected = [
            "WRONG:1/1:BB8",
            "SRX-FRONTIER-V1:01/2:BB8",
            "SRX-FRONTIER-V1:+1/2:BB8",
            "SRX-FRONTIER-V1:3/2:BB8",
            "SRX-FRONTIER-V1:1/9:BB8",
            "SRX-FRONTIER-V1:1/1:",
            "SRX-FRONTIER-V1:1/1:A",
            "SRX-FRONTIER-V1:1/1:ZZZ",
            "SRX-FRONTIER-V1:1/1:::",
            "SRX-FRONTIER-V1:1/1:ab",
            oversize.as_str(),
        ];
        for frame in rejected {
            assert_eq!(
                validate_optical_frontier_qr_frame(frame),
                Err(WebErrorCode::CameraAccessAborted),
                "expected rejection for frame={frame:?}"
            );
        }
    }

    #[test]
    fn camera_guard_complete_optical_qr_scan_always_stops_tracks() {
        let mut guard = CameraGuard::new();
        assert_eq!(guard.request_track(1, true, true), Ok(()));
        assert_eq!(guard.active_track_count(), 1);
        assert_eq!(
            guard.complete_optical_qr_scan("SRX-FRONTIER-V1:1/2:BB8"),
            Ok((1, 2))
        );
        assert_eq!(guard.active_track_count(), 0);
        assert_eq!(guard.stopped_tracks(), 1);

        assert_eq!(guard.request_track(2, true, true), Ok(()));
        assert_eq!(guard.active_track_count(), 1);
        assert_eq!(
            guard.complete_optical_qr_scan("SRX-FRONTIER-V1:1/1:ZZZ"),
            Err(WebErrorCode::CameraAccessAborted)
        );
        assert_eq!(guard.active_track_count(), 0);
        assert_eq!(guard.stopped_tracks(), 2);
    }

    #[test]
    fn optical_qr_collector_reassembles_out_of_order_and_fails_closed() {
        let mut guard = CameraGuard::new();
        let mut collector = OpticalQrFrameCollector::new();
        let f1 = "SRX-FRONTIER-V1:1/2:BB8";
        let f2 = "SRX-FRONTIER-V1:2/2:%69 VD92EX0";

        assert_eq!(
            collector.take_ordered_frames(),
            Err(WebErrorCode::CameraAccessAborted)
        );
        assert_eq!(guard.request_track(10, true, true), Ok(()));
        assert_eq!(
            collector.ingest_scanned_frame(&mut guard, f2),
            Ok((1, 2, false))
        );
        assert_eq!(guard.active_track_count(), 0);
        assert_eq!(collector.expected_total(), Some(2));
        assert_eq!(
            collector.take_ordered_frames(),
            Err(WebErrorCode::CameraAccessAborted)
        );

        // Duplicate, inconsistent total, and malformed payload fail closed while stopping tracks.
        assert_eq!(guard.request_track(11, true, true), Ok(()));
        assert_eq!(
            collector.ingest_scanned_frame(&mut guard, f2),
            Err(WebErrorCode::CameraAccessAborted)
        );
        assert_eq!(guard.active_track_count(), 0);
        assert_eq!(guard.request_track(12, true, true), Ok(()));
        assert_eq!(
            collector.ingest_scanned_frame(&mut guard, "SRX-FRONTIER-V1:1/3:BB8"),
            Err(WebErrorCode::CameraAccessAborted)
        );
        assert_eq!(guard.active_track_count(), 0);
        assert_eq!(guard.request_track(13, true, true), Ok(()));
        assert_eq!(
            collector.ingest_scanned_frame(&mut guard, "SRX-FRONTIER-V1:1/2:ZZZ"),
            Err(WebErrorCode::CameraAccessAborted)
        );
        assert_eq!(guard.active_track_count(), 0);

        let mut partial = OpticalQrFrameCollector::new();
        assert_eq!(guard.request_track(15, true, true), Ok(()));
        assert_eq!(
            partial.ingest_scanned_frame(&mut guard, f2),
            Ok((1, 2, false))
        );
        drop(partial);

        // Second valid frame completes out-of-order set and drains in canonical order.
        assert_eq!(guard.request_track(14, true, true), Ok(()));
        assert_eq!(
            collector.ingest_scanned_frame(&mut guard, f1),
            Ok((2, 2, true))
        );
        assert_eq!(guard.active_track_count(), 0);
        assert_eq!(
            collector.take_ordered_frames(),
            Ok(vec![f1.to_owned(), f2.to_owned()])
        );
        assert_eq!(collector.expected_total(), None);
        assert_eq!(collector.received_count(), 0);
        assert!(!collector.is_complete());
    }

    #[test]
    fn optical_qr_base45_decoder_matches_rfc9285_and_reassembles_out_of_order() {
        assert_eq!(
            decode_optical_frontier_qr_frame("SRX-FRONTIER-V1:1/1:BB8"),
            Ok((1, 1, b"AB".to_vec()))
        );
        assert_eq!(
            decode_optical_frontier_qr_frame("SRX-FRONTIER-V1:1/1:%69 VD92EX0"),
            Ok((1, 1, b"Hello!!".to_vec()))
        );
        assert_eq!(
            decode_optical_frontier_qr_frame("SRX-FRONTIER-V1:1/1:UJCLQE7W581"),
            Ok((1, 1, b"base-45".to_vec()))
        );

        for bad in [
            "SRX-FRONTIER-V1:1/1:ZZZ",
            "SRX-FRONTIER-V1:1/1:::",
            "SRX-FRONTIER-V1:0/1:BB8",
            "SRX-FRONTIER-V1:2/1:BB8",
            "SRX-FRONTIER-V1:1/9:BB8",
            "SRX-FRONTIER-V1:1/1:A",
            "WRONG:1/1:BB8",
        ] {
            assert_eq!(
                decode_optical_frontier_qr_frame(bad),
                Err(WebErrorCode::CameraAccessAborted)
            );
        }

        let mut guard = CameraGuard::new();
        let mut collector = OpticalQrFrameCollector::new();
        assert_eq!(guard.request_track(1, true, true), Ok(()));
        assert_eq!(
            collector.ingest_scanned_frame(&mut guard, "SRX-FRONTIER-V1:2/2:%69 VD92EX0"),
            Ok((1, 2, false))
        );
        assert_eq!(
            collector.take_reassembled_bytes(),
            Err(WebErrorCode::CameraAccessAborted)
        );
        assert_eq!(guard.request_track(2, true, true), Ok(()));
        assert_eq!(
            collector.ingest_scanned_frame(&mut guard, "SRX-FRONTIER-V1:1/2:BB8"),
            Ok((2, 2, true))
        );
        assert_eq!(
            collector.take_reassembled_bytes(),
            Ok(b"ABHello!!".to_vec())
        );
        assert_eq!(guard.active_track_count(), 0);
        assert_eq!(collector.received_count(), 0);

        // Encoder matches RFC 9285 vectors and round-trips multi-frame binary payloads.
        assert_eq!(
            encode_optical_frontier_qr_frames(b"AB"),
            Ok(vec!["SRX-FRONTIER-V1:1/1:BB8".to_owned()])
        );
        assert_eq!(
            encode_optical_frontier_qr_frames(b"Hello!!"),
            Ok(vec!["SRX-FRONTIER-V1:1/1:%69 VD92EX0".to_owned()])
        );
        assert_eq!(
            encode_optical_frontier_qr_frames(b""),
            Err(WebErrorCode::CameraAccessAborted)
        );
        assert_eq!(
            encode_optical_frontier_qr_frames(&vec![0x5Au8; 8 * 2_864 + 1]),
            Err(WebErrorCode::CameraAccessAborted)
        );
        let payload: Vec<u8> = (0..4_000usize).map(|i| (i % 251) as u8).collect();
        let encoded = encode_optical_frontier_qr_frames(&payload)
            .unwrap_or_else(|e| panic!("encode failed: {e:?}"));
        assert_eq!(encoded.len(), 2);
        for frame in encoded.iter().rev() {
            assert_eq!(guard.request_track(99, true, true), Ok(()));
            assert!(collector.ingest_scanned_frame(&mut guard, frame).is_ok());
        }
        assert_eq!(collector.take_reassembled_bytes(), Ok(payload));
    }

    #[test]
    fn camera_guard_enforces_32_track_cap_and_relay_guards_bound_lengths_and_counts() {
        let mut guard = CameraGuard::new();
        for id in 0..MAX_ACTIVE_CAMERA_TRACKS {
            assert_eq!(guard.request_track(id as u64, true, true), Ok(()));
        }
        // Idempotent re-request for an existing track succeeds at capacity.
        assert_eq!(guard.request_track(0, true, true), Ok(()));
        // 33rd unique track fails closed without tearing down active tracks.
        assert_eq!(
            guard.request_track(MAX_ACTIVE_CAMERA_TRACKS as u64, true, true),
            Err(WebErrorCode::CameraAccessAborted)
        );
        assert_eq!(guard.active_track_count(), MAX_ACTIVE_CAMERA_TRACKS);

        let too_many = ["https://relay.sharbh.dev"; MAX_RELAY_ALLOWLIST_ORIGINS + 1];
        assert_eq!(
            worker_csp(&too_many),
            Err(WebErrorCode::RelayConnectBlocked)
        );
        assert_eq!(
            validate_relay_dial("https://relay.sharbh.dev/ws", &too_many, false),
            Err(WebErrorCode::RelayConnectBlocked)
        );

        let long_origin = format!("https://{}.dev", "a".repeat(MAX_RELAY_ORIGIN_BYTES));
        assert_eq!(
            worker_csp(&[long_origin.as_str()]),
            Err(WebErrorCode::RelayConnectBlocked)
        );
        let long_url = format!(
            "https://relay.sharbh.dev/{}",
            "p".repeat(MAX_RELAY_URL_BYTES)
        );
        assert_eq!(
            validate_relay_dial(&long_url, &["https://relay.sharbh.dev"], false),
            Err(WebErrorCode::RelayConnectBlocked)
        );
    }

    #[test]
    fn inline_style_and_port_guards_reject_quote_adjacent_nul_leading_zero_and_non_ascii() {
        assert!(!validate_no_inline_style_attr(
            "<div class=\"x\"style=\"color:red\">bad</div>"
        ));
        assert!(!validate_no_inline_style_attr(
            "<div id='x'style='color:red'>bad</div>"
        ));
        assert!(!validate_no_inline_style_attr("<div\0>bad</div>"));
        assert!(validate_no_inline_style_attr(
            "<div class=\"pn-sr-only\" aria-label=\"style=safe\">ok</div>"
        ));

        assert_eq!(
            worker_csp(&["https://relay.sharbh.dev:0443"]),
            Err(WebErrorCode::RelayConnectBlocked)
        );
        assert_eq!(
            validate_relay_dial(
                "https://relay.sharbh.dev/r/ok#frag",
                &["https://relay.sharbh.dev"],
                false,
            ),
            Err(WebErrorCode::RelayConnectBlocked)
        );
        assert_eq!(
            validate_relay_dial(
                "https://relay.sharbh.dev/r/caf\u{00E9}",
                &["https://relay.sharbh.dev"],
                false,
            ),
            Err(WebErrorCode::RelayConnectBlocked)
        );
    }

    #[test]
    fn relay_security_rejects_metadata_ips_path_smuggling_and_namespaced_style_tags() {
        for bad_origin in [
            "https://0.0.0.0:443",
            "https://169.254.169.254",
            "wss://169.254.1.2:443",
            "https://255.255.255.255",
            "https://224.0.0.1",
            "https://[::]:443",
            "https://[fe80::1]:443",
            "wss://[::ffff:169.254.169.254]:443",
            "https://[ff02::1]:443",
        ] {
            assert_eq!(
                worker_csp(&[bad_origin]),
                Err(WebErrorCode::RelayConnectBlocked),
                "expected special-use IP origin rejected: {bad_origin}"
            );
        }

        // Case-insensitive deduplication in worker_csp.
        assert_eq!(
            worker_csp(&["https://Relay.Sharbh.Dev", "https://relay.sharbh.dev"]),
            Ok("default-src 'none'; connect-src 'self' https://Relay.Sharbh.Dev".to_owned())
        );

        let allow = ["https://relay.sharbh.dev"];
        assert_eq!(
            validate_relay_dial("https://relay.sharbh.dev/r/ok?token=a..b", &allow, false),
            Ok(())
        );
        for bad_dial in [
            "https://relay.sharbh.dev//evil.com",
            "https://relay.sharbh.dev/../admin",
            "https://relay.sharbh.dev/r/%2e%2e/admin",
            "https://relay.sharbh.dev/r/.%2E/admin",
            "https://relay.sharbh.dev/r/%2e./admin",
            "https://relay.sharbh.dev/r/ok%2fadmin",
            "https://relay.sharbh.dev/r/ok%5Cadmin",
            "https://relay.sharbh.dev/r/ok%00tail",
            "https://relay.sharbh.dev/r/user@evil.com",
        ] {
            assert_eq!(
                validate_relay_dial(bad_dial, &allow, false),
                Err(WebErrorCode::RelayConnectBlocked),
                "expected unsafe relay dial rejected: {bad_dial}"
            );
        }

        assert!(!validate_no_inline_style_attr(
            "<svg:style>body{display:none}</svg:style>"
        ));
        assert!(!validate_no_inline_style_attr(
            "<X:STYLE type=\"text/css\">a{}</X:STYLE>"
        ));
        assert!(!validate_no_inline_style_attr(
            "<?xml-stylesheet type=\"text/css\" href=\"evil.css\"?>"
        ));
        assert!(validate_no_inline_style_attr(
            "<svg:rect class=\"pn-sr-only\"></svg:rect>"
        ));
    }

    #[test]
    fn optical_frontier_card_html_is_csp_safe_and_enforces_v40l_payload_cap() {
        let html = render_optical_frontier_card_html("ws-airgap-01", "aaaaaaaaaaaa", 3, true, true);
        let Ok(rendered) = html else {
            panic!("expected valid optical frontier card HTML");
        };
        assert!(validate_no_inline_style_attr(&rendered));
        assert!(rendered.contains("data-airgap=\"true\""));
        assert!(rendered.contains("data-verified=\"true\""));
        assert!(rendered.contains("data-frames=\"3\""));
        assert!(rendered.contains("SIG:VERIFIED AIRGAP"));
        assert!(rendered.contains("ws-airgap-01"));

        let unverified = render_optical_frontier_card_html("ws-01", "deadbeef", 1, false, false);
        assert!(unverified.is_ok_and(|h| h.contains("SIG:UNVERIFIED") && !h.contains("AIRGAP")));

        let unverified_airgap =
            render_optical_frontier_card_html("ws-01", "deadbeef", 1, false, true);
        let Ok(unverified_airgap_html) = unverified_airgap else {
            panic!("expected valid unverified airgap optical frontier card HTML");
        };
        assert!(validate_no_inline_style_attr(&unverified_airgap_html));
        assert!(unverified_airgap_html.contains("SIG:UNVERIFIED AIRGAP"));

        assert_eq!(
            render_optical_frontier_card_html("bad<script>", "deadbeef", 1, true, true),
            Err(WebErrorCode::CameraAccessAborted)
        );
        assert_eq!(
            render_optical_frontier_card_html("ws-01", "xyz1", 1, true, true),
            Err(WebErrorCode::CameraAccessAborted)
        );
        assert_eq!(
            render_optical_frontier_card_html("ws-01", "deadbeef", 0, true, true),
            Err(WebErrorCode::CameraAccessAborted)
        );
        assert_eq!(
            render_optical_frontier_card_html("ws-01", "deadbeef", 9, true, true),
            Err(WebErrorCode::CameraAccessAborted)
        );

        let over_payload = format!(
            "{OPTICAL_FRONTIER_QR_PREFIX}1/1:{}",
            "0".repeat(OPTICAL_FRONTIER_MAX_PAYLOAD_BASE45_CHARS + 3)
        );
        assert_eq!(
            validate_optical_frontier_qr_frame(&over_payload),
            Err(WebErrorCode::CameraAccessAborted)
        );
        assert!(encode_optical_frontier_qr_frames(&vec![1u8; 8 * 2_850 + 1]).is_err());

        for (ws, head) in [
            (" ws-01", "deadbeef"),
            ("ws-01\n", "deadbeef"),
            ("ws-01", " deadbeef"),
            ("ws-01", "deadbeef\t"),
            (".", "deadbeef"),
            ("..", "deadbeef"),
            ("a..b", "deadbeef"),
            ("-ws", "deadbeef"),
            (".ws", "deadbeef"),
            ("ws.", "deadbeef"),
            ("CON", "deadbeef"),
            ("NUL.ws", "deadbeef"),
            ("lpt9", "deadbeef"),
            ("ws-01", "00000000"),
        ] {
            assert_eq!(
                render_optical_frontier_card_html(ws, head, 1, true, true),
                Err(WebErrorCode::CameraAccessAborted),
                "expected invalid optical card field rejected: ws={ws:?} head={head:?}"
            );
        }
        assert!(render_optical_frontier_card_html("org.ws-01", "deadbeef", 1, true, true).is_ok());
    }

    #[test]
    fn inline_style_guard_blocks_comment_quote_bypass_and_unterminated_constructs() {
        assert!(!validate_no_inline_style_attr(
            "<!-- don't --><div style=\"color:red\">x</div>"
        ));
        assert!(!validate_no_inline_style_attr("<!-- unterminated"));
        assert!(!validate_no_inline_style_attr("<div class=\"unclosed"));
        assert!(!validate_no_inline_style_attr("<div class=\"ok\""));
        assert!(validate_no_inline_style_attr(
            "<!-- don't --><div class=\"pn-sr-only\">ok</div>"
        ));
    }

    #[test]
    fn inline_style_guard_blocks_html5_comment_ends_bogus_comments_and_unquoted_quote_desync() {
        for bypass in [
            "<!--><style>body{display:none}</style>-->",
            "<!---><div style=\"color:red\">x</div>-->",
            "<!-- ok --!><style>body{display:none}</style>-->",
            "<!a '><style>body{display:none}</style><a '>",
            "<![CDATA[<style>body{display:none}</style>]]>",
            "<div title=foo\" style=\"color:red\" data-x=y\">x</div>",
            "<div title=foo' style='color:red' data-x=y'>x</div>",
            "<div title=\"a>b\" style=\"color:red\">x</div>",
        ] {
            assert!(
                !validate_no_inline_style_attr(bypass),
                "expected CSP bypass rejected: {bypass}"
            );
        }
        assert!(validate_no_inline_style_attr(
            "<!DOCTYPE html><div class=\"pn-sr-only\" title=\"a>b\">ok</div>"
        ));
        assert!(validate_no_inline_style_attr(
            "<!--><div class=\"pn-sr-only\">ok</div>"
        ));
        assert!(validate_no_inline_style_attr(
            "<!---><div class=\"pn-sr-only\">ok</div>"
        ));
        assert!(validate_no_inline_style_attr(
            "<!-- ok --!><div class=\"pn-sr-only\">ok</div>"
        ));
    }

    #[test]
    fn relay_guards_reject_ipv4_compat_nat64_metadata_crlf_and_malformed_percent_escapes() {
        for bad_origin in [
            "https://[::169.254.169.254]:443",
            "wss://[::127.0.0.1]:443",
            "https://[64:ff9b::169.254.169.254]:443",
            "wss://[64:ff9b::0.0.0.0]:443",
            "https://[64:ff9b::224.0.0.1]:443",
            "https://[64:ff9b::255.255.255.255]:443",
        ] {
            assert_eq!(
                worker_csp(&[bad_origin]),
                Err(WebErrorCode::RelayConnectBlocked),
                "expected IPv6 origin rejected: {bad_origin}"
            );
        }
        assert!(worker_csp(&["https://[64:ff9b::198.51.100.1]:443"]).is_ok());

        let allow = ["https://relay.sharbh.dev"];
        for bad_dial in [
            "https://relay.sharbh.dev/r/ok%0d%0aX-Injected:1",
            "https://relay.sharbh.dev/r/ok%0A",
            "https://relay.sharbh.dev/r/ok%0D",
            "https://relay.sharbh.dev/r/ok%",
            "https://relay.sharbh.dev/r/ok%2",
            "https://relay.sharbh.dev/r/ok%ZZ",
        ] {
            assert_eq!(
                validate_relay_dial(bad_dial, &allow, false),
                Err(WebErrorCode::RelayConnectBlocked),
                "expected relay dial rejected: {bad_dial}"
            );
        }
        assert_eq!(
            validate_relay_dial("https://relay.sharbh.dev/r/ok?name=a%20b", &allow, false),
            Ok(())
        );
    }

    #[test]
    fn validate_pairing_ticket_rejects_windows_reserved_stems() {
        for reserved in ["CON", "nul", "COM1", "LPT9"] {
            assert_eq!(
                validate_pairing_ticket(30, false, false, reserved),
                Err(WebErrorCode::PairingTicketRejected),
                "expected reserved slug rejected: {reserved}"
            );
        }
        assert!(is_windows_reserved_stem("CONIN$"));
        assert!(is_windows_reserved_stem("CONOUT$.txt"));
        assert!(is_windows_reserved_stem("CON .bin"));
        assert!(!is_windows_reserved_stem("COM0"));
        assert!(!is_windows_reserved_stem("LPT0"));
        assert_eq!(
            validate_pairing_ticket(30, false, false, "pair_01-ok"),
            Ok(())
        );
        let mut guard = CameraGuard::new();
        assert_eq!(guard.request_track(1, true, true), Ok(()));
        drop(guard);
    }

    #[test]
    fn relay_guards_reject_numeric_ipv4_shorthands_and_ipv6_transition_ssrf() {
        for bad_origin in [
            "https://2852039166:443",
            "wss://0xa9fea9fe:443",
            "https://169.254.43518:443",
            "https://0251.0376.0251.0376:443",
            "https://0x7f.1:443",
            "https://0x:443",
            "https://[64:ff9b:1::169.254.169.254]:443",
            "wss://[::ffff:0:169.254.169.254]:443",
            "https://[2002:a9fe:a9fe::1]:443",
            "wss://[2002:0000:0000::1]:443",
            "https://[2001:0::1]:443",
        ] {
            assert_eq!(
                worker_csp(&[bad_origin]),
                Err(WebErrorCode::RelayConnectBlocked),
                "expected SSRF relay origin rejected: {bad_origin}"
            );
        }
        assert!(worker_csp(&["https://[2002:c633:6401::1]:443"]).is_ok());
    }
}
