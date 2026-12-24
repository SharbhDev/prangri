//! Origin isolation, Document vs. Worker CSP split, `SRX-WEB-E01`..`E05`, and `W5` budgets.

use core::fmt;

/// Maximum gzipped `srx-web` bundle budget (`2.0 MiB`).
pub const MAX_WEB_BUNDLE_GZIP_BYTES: usize = 2 * 1024 * 1024;

/// Maximum RSS growth allowed across a TV kiosk soak window (`120 MiB`).
pub const MAX_TV_SOAK_RSS_SLOPE_BYTES: u64 = 120 * 1024 * 1024;

/// Minimum duration for the TV kiosk soak gate (`72` hours).
pub const TV_SOAK_MIN_HOURS: u32 = 72;

/// Maximum single-use TTL for web pairing tickets (`120` seconds).
pub const PAIRING_TICKET_MAX_TTL_SECS: u64 = 120;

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

fn is_valid_relay_origin(origin: &str) -> bool {
    if origin.is_empty()
        || origin
            .bytes()
            .any(|b| b.is_ascii_whitespace() || b == b';' || b == b'*' || b == b'\r' || b == b'\n')
    {
        return false;
    }
    let allowed_scheme = origin.starts_with("https://")
        || origin.starts_with("wss://")
        || origin.starts_with("http://127.0.0.1")
        || origin.starts_with("ws://127.0.0.1");
    if !allowed_scheme {
        return false;
    }
    // Reject trailing path/query delimiters in origin entries.
    if let Some((_, rest)) = origin.split_once("://") {
        !rest.is_empty() && !rest.contains('/') && !rest.contains('?') && !rest.contains('#')
    } else {
        false
    }
}

/// Builds the Dedicated Worker CSP header scoped strictly to validated relay origins.
pub fn worker_csp(relay_origins: &[&str]) -> Result<String, WebErrorCode> {
    let mut csp = String::from("default-src 'none'; connect-src 'self'");
    for &origin in relay_origins {
        if !is_valid_relay_origin(origin) {
            return Err(WebErrorCode::RelayConnectBlocked);
        }
        csp.push(' ');
        csp.push_str(origin);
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
        || url
            .bytes()
            .any(|b| b.is_ascii_whitespace() || b == b';' || b == b'*' || b == b'\r' || b == b'\n')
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
                .is_some_and(|rest| rest.starts_with('/'))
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
        if !self.active_tracks.contains(&track_id) {
            self.active_tracks.push(track_id);
        }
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
    let effective_queued = queued.max(control.saturating_add(bulk));
    format!(
        "<span class=\"pn-dtn-hud\" data-transport=\"{label}\">[BLE:{label}] q={effective_queued} ctrl={control} bulk={bulk} tomb={tombstones}</span>"
    )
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
    }
}
