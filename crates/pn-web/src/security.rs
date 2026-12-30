//! Origin isolation, Document vs. Worker CSP split, `SRX-WEB-E01`..`E05`, and `W5` budgets.

use core::fmt;

use pn_core::is_unsafe_ui_char;

mod optical;
mod relay;

use optical::is_windows_reserved_stem;
pub use optical::{
    OPTICAL_FRONTIER_HEADER_BYTES, OPTICAL_FRONTIER_MAX_BASE45_CHARS,
    OPTICAL_FRONTIER_MAX_BINARY_BYTES, OPTICAL_FRONTIER_MAX_FRAME_BYTES,
    OPTICAL_FRONTIER_MAX_FRAMES, OPTICAL_FRONTIER_MAX_PAYLOAD_BASE45_CHARS,
    OPTICAL_FRONTIER_QR_PREFIX, OpticalQrFrameCollector, decode_optical_frontier_qr_frame,
    encode_optical_frontier_qr_frames, render_optical_frontier_card_html,
    validate_optical_frontier_qr_frame,
};
pub use relay::worker_csp;
use relay::{has_unsafe_relay_suffix, is_valid_relay_origin};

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
/// `transport_label` is not `"GATT"` or `"L2CAP"`, `control + bulk` overflows,
/// or `queued < control + bulk`.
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
    if queued < sum {
        return String::new();
    }
    format!(
        "<span class=\"pn-dtn-hud\" data-transport=\"{label}\">[BLE:{label}] q={queued} ctrl={control} bulk={bulk} tomb={tombstones}</span>"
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
mod dtn_hud_tests;

#[cfg(test)]
mod optical_qr_tests;
