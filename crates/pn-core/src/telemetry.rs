//! `UiTelemetrySink`, `K-INV-12` secret scrubbing, pinned startup records, and bounded ring.

use std::collections::VecDeque;

/// Default maximum ring buffer size (`4 MiB`).
pub const DEFAULT_RING_MAX_BYTES: usize = 4 * 1024 * 1024;

/// Initial unthrottled device-lost record burst before `1/s` rate limiting.
pub const DEVICE_LOST_BURST_LIMIT: u32 = 3;

/// Rate-limit window for device-lost records after the initial burst (`1,000 ms`).
pub const DEVICE_LOST_RATE_LIMIT_MS: u64 = 1_000;

/// Maximum UTF-8 byte length retained for `adapter_name` and `note` inside [`RingTelemetrySink`].
pub const MAX_TELEMETRY_TEXT_BYTES: usize = 1_024;

/// Maximum raw UTF-8 byte prefix scanned when sanitizing telemetry text fields.
pub const MAX_TELEMETRY_RAW_SCAN_BYTES: usize = MAX_TELEMETRY_TEXT_BYTES * 4;

fn truncate_utf8(text: &str, max_bytes: usize) -> &str {
    if text.len() <= max_bytes {
        return text;
    }
    let mut end = max_bytes;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// Desktop graphics backend identifiers matching `design/renderer.md`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GpuBackend {
    Metal,
    DirectX,
    Vulkan,
    VulkanLavapipe,
    Warp,
    Cpu,
}

/// Web renderer backend identifiers kept separate from desktop [`GpuBackend`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WebRenderBackend {
    WebGpu,
    Canvas2dFallback,
}

/// Reason recorded when `srx-web` falls back from `WebGPU` to `Canvas2D`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WebGpuFallbackReason {
    NoNavigatorGpu,
    AdapterInitFailed,
    DeviceLostTwice,
    UserForced,
}

/// Scrubbed metadata event recorded via [`UiTelemetrySink`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiTelemetryEvent {
    pub backend: GpuBackend,
    pub adapter_name: String,
    pub is_software_fallback: bool,
    pub device_lost_events: u32,
    pub web_gpu_fallback_reason: Option<WebGpuFallbackReason>,
    pub frame_p99_us: u32,
    pub untouched_pane_repaints: u32,
    pub timestamp_ms: u64,
    pub is_startup: bool,
    pub note: String,
}

impl UiTelemetryEvent {
    fn approx_size_bytes(&self) -> usize {
        64usize
            .saturating_add(self.adapter_name.len())
            .saturating_add(self.note.len())
    }
}

/// Reason recorded when a shell marks a frame dirty instead of staying `0 Hz` dormant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DirtyReason {
    #[default]
    Clean,
    Input,
    Scroll,
    Resize,
    Overlay,
    Theme,
    Stream,
    Recovery,
}

/// Bounded security and rejection counters retained on [`RingTelemetrySink`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SecurityCounters {
    pub safety_modal_esc_blocks: u64,
    pub overlay_errors: u64,
    pub sanitized_payload_count: u64,
    pub stale_handle_rejects: u64,
    pub display_list_cap_hits: u64,
    pub clip_overflows: u64,
    pub layout_cap_hits: u64,
    pub inv_gui_02_drops: u64,
    pub modal_cooldown_rejections: u64,
}

const REDACTED_MARKER: &str = "[REDACTED:secret]";

const SECRET_KEYS: &[&str] = &[
    "password",
    "token",
    "secret",
    "api_key",
    "apikey",
    "access_token",
    "auth_token",
    "private_key",
];

const TOKEN_PREFIXES: &[&str] = &[
    "sk-", "ghp_", "gho_", "ghs_", "glpat-", "xoxb-", "AIza", "AKIA",
];

/// Redacts common credential patterns linearly with zero regex allocations (`K-INV-12`).
#[must_use]
pub fn scrub_k_inv_12(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.char_indices().peekable();
    let bytes = input.as_bytes();

    while let Some((idx, ch)) = chars.next() {
        let rest = &input[idx..];

        // Redact PEM private key blocks in one pass; redact to EOF if unclosed.
        if let Some(skip_len) = match_pem_private_key_block(rest) {
            out.push_str(REDACTED_MARKER);
            advance_past(&mut chars, idx + skip_len);
            continue;
        }

        // Redact URL userinfo credentials (`://user:pass@`).
        if let Some(skip_len) = match_url_userinfo(rest) {
            out.push_str("://");
            out.push_str(REDACTED_MARKER);
            out.push('@');
            advance_past(&mut chars, idx + skip_len);
            continue;
        }

        // Redact "Authorization: <value>" headers (case-insensitive).
        if starts_with_ignore_ascii_case(rest, "authorization:") && at_word_boundary(bytes, idx) {
            let mut prefix_len = "authorization:".len();
            while matches!(rest.as_bytes().get(prefix_len), Some(b' ' | b'\t')) {
                prefix_len += 1;
            }
            out.push_str(&rest[..prefix_len]);
            out.push_str(REDACTED_MARKER);
            let val_end = rest[prefix_len..]
                .find(['\r', '\n', ',', ';', '"', '\''])
                .unwrap_or(rest.len() - prefix_len);
            advance_past(&mut chars, idx + prefix_len + val_end);
            continue;
        }

        // Redact "Bearer <token>" (case-insensitive, tolerating spaces/tabs).
        if starts_with_ignore_ascii_case(rest, "bearer")
            && matches!(rest.as_bytes().get(6), Some(b' ' | b'\t'))
            && at_word_boundary(bytes, idx)
        {
            let mut prefix_len = 6usize;
            while matches!(rest.as_bytes().get(prefix_len), Some(b' ' | b'\t')) {
                prefix_len += 1;
            }
            out.push_str(&rest[..prefix_len]);
            out.push_str(REDACTED_MARKER);
            let skip_len = prefix_len
                + rest[prefix_len..]
                    .find(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '"' | '\'' | '}'))
                    .unwrap_or(rest.len() - prefix_len);
            advance_past(&mut chars, idx + skip_len);
            continue;
        }

        // Redact JSON quoted key-value secrets (`"token":"..."`).
        if ch == '"'
            && let Some((prefix_len, skip_len)) = match_json_quoted_secret(rest)
        {
            out.push_str(&rest[..prefix_len]);
            out.push_str(REDACTED_MARKER);
            advance_past(&mut chars, idx + skip_len);
            continue;
        }

        // Redact key=value or key:value secret fields (case-insensitive key prefix).
        if let Some((prefix_len, skip_len)) = match_secret_kv(rest)
            && at_word_boundary(bytes, idx)
        {
            out.push_str(&rest[..prefix_len]);
            out.push_str(REDACTED_MARKER);
            advance_past(&mut chars, idx + skip_len);
            continue;
        }

        // Redact prefixed API tokens (`sk-`, `ghp_`, `gho_`, `ghs_`, `glpat-`, `xoxb-`, `AIza`).
        if TOKEN_PREFIXES.iter().any(|p| rest.starts_with(p)) && at_word_boundary(bytes, idx) {
            let tok_len = rest
                .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')))
                .unwrap_or(rest.len());
            if tok_len >= 8 {
                out.push_str(REDACTED_MARKER);
                advance_past(&mut chars, idx + tok_len);
                continue;
            }
        }

        // Redact JWT tokens (`eyJ<header>.<payload>.<sig>`).
        if rest.starts_with("eyJ")
            && at_word_boundary(bytes, idx)
            && let Some(jwt_len) = match_jwt(rest)
        {
            out.push_str(REDACTED_MARKER);
            advance_past(&mut chars, idx + jwt_len);
            continue;
        }

        out.push(ch);
    }

    out
}

fn match_pem_private_key_block(rest: &str) -> Option<usize> {
    if !rest.starts_with("-----BEGIN ") {
        return None;
    }
    let header_limit = rest.find('\n').unwrap_or(rest.len()).min(80);
    let header = truncate_utf8(rest, header_limit);
    let header_end = header.len();
    if !header.contains("PRIVATE KEY-----") {
        return None;
    }
    let after_begin = header.find("-----").map_or(header_end, |p| {
        header[p + 5..]
            .find("-----")
            .map_or(header_end, |q| p + 5 + q + 5)
    });
    let body = &rest[after_begin..];
    if let Some(end_pos) = body.find("-----END ") {
        let end_tail = &body[end_pos..];
        let line_limit = end_tail.find('\n').unwrap_or(end_tail.len()).min(80);
        let end_line = truncate_utf8(end_tail, line_limit);
        if end_line.contains("PRIVATE KEY-----") {
            let marker_end = end_line
                .find("PRIVATE KEY-----")
                .map_or(end_line.len(), |p| p + "PRIVATE KEY-----".len());
            return Some(after_begin + end_pos + marker_end);
        }
    }
    // Unclosed PEM private key block: redact to EOF without backtracking.
    Some(rest.len())
}

fn match_url_userinfo(rest: &str) -> Option<usize> {
    if !rest.starts_with("://") {
        return None;
    }
    let authority = &rest[3..];
    let mut saw_colon = false;
    let mut last_at_with_colon: Option<usize> = None;
    for (offset, b) in authority.bytes().enumerate() {
        match b {
            b'@' => {
                if saw_colon && offset > 0 {
                    last_at_with_colon = Some(3 + offset + 1);
                }
            }
            b':' => saw_colon = true,
            b'/' | b'?' | b'#' | b'"' | b'\'' | b' ' | b'\t' | b'\r' | b'\n' => break,
            _ => {}
        }
    }
    last_at_with_colon
}

fn match_json_quoted_secret(rest: &str) -> Option<(usize, usize)> {
    let bytes = rest.as_bytes();
    if bytes.first() != Some(&b'"') {
        return None;
    }
    let after_quote = &rest[1..];
    for key in SECRET_KEYS {
        if starts_with_ignore_ascii_case(after_quote, key)
            && after_quote.as_bytes().get(key.len()) == Some(&b'"')
        {
            let mut pos = 1 + key.len() + 1;
            while matches!(bytes.get(pos), Some(b' ' | b'\t')) {
                pos += 1;
            }
            if bytes.get(pos) != Some(&b':') {
                return None;
            }
            pos += 1;
            while matches!(bytes.get(pos), Some(b' ' | b'\t')) {
                pos += 1;
            }
            if bytes.get(pos) == Some(&b'"') {
                let prefix_len = pos + 1;
                let val = &rest[prefix_len..];
                let mut i = 0usize;
                let vb = val.as_bytes();
                while i < vb.len() {
                    if vb[i] == b'\\' {
                        i = i.saturating_add(2);
                        continue;
                    }
                    if vb[i] == b'"' {
                        return Some((prefix_len, prefix_len + i));
                    }
                    i += 1;
                }
                return Some((prefix_len, rest.len()));
            }
            let val_len = rest[pos..]
                .find(|c: char| c.is_whitespace() || matches!(c, ',' | '}' | ']'))
                .unwrap_or(rest.len() - pos);
            if val_len > 0 {
                return Some((pos, pos + val_len));
            }
            return None;
        }
    }
    None
}

fn match_secret_kv(rest: &str) -> Option<(usize, usize)> {
    let bytes = rest.as_bytes();
    for key in SECRET_KEYS {
        if !starts_with_ignore_ascii_case(rest, key) {
            continue;
        }
        let mut pos = key.len();
        while matches!(bytes.get(pos), Some(b' ' | b'\t')) {
            pos += 1;
        }
        let sep = *bytes.get(pos)?;
        if sep != b'=' && sep != b':' {
            continue;
        }
        let mut prefix_len = pos + 1;
        while matches!(bytes.get(prefix_len), Some(b' ' | b'\t')) {
            prefix_len += 1;
        }
        if let Some(&quote) = bytes.get(prefix_len)
            && (quote == b'"' || quote == b'\'')
        {
            let inner = prefix_len + 1;
            let vb = &bytes[inner..];
            let mut i = 0usize;
            while i < vb.len() {
                if vb[i] == b'\\' {
                    i = i.saturating_add(2);
                    continue;
                }
                if vb[i] == quote {
                    return Some((inner, inner + i));
                }
                i += 1;
            }
            return Some((inner, rest.len()));
        }
        let val_len = rest[prefix_len..]
            .find(|c: char| c.is_whitespace() || matches!(c, '&' | ',' | ';' | '"' | '\'' | '}'))
            .unwrap_or(rest.len() - prefix_len);
        return Some((prefix_len, prefix_len + val_len));
    }
    None
}

fn match_jwt(rest: &str) -> Option<usize> {
    let mut dots = 0u8;
    let mut len = 0usize;
    for b in rest.bytes() {
        if b == b'.' {
            dots = dots.saturating_add(1);
            len += 1;
        } else if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'=') {
            len += 1;
        } else {
            break;
        }
    }
    if dots == 2 && len >= 16 {
        Some(len)
    } else {
        None
    }
}

fn at_word_boundary(bytes: &[u8], idx: usize) -> bool {
    if idx == 0 {
        return true;
    }
    let prev = bytes[idx - 1];
    !(prev.is_ascii_alphanumeric() || prev == b'_')
}

fn starts_with_ignore_ascii_case(haystack: &str, needle: &str) -> bool {
    haystack
        .as_bytes()
        .get(..needle.len())
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(needle.as_bytes()))
}

fn advance_past(chars: &mut core::iter::Peekable<core::str::CharIndices<'_>>, target_idx: usize) {
    while let Some(&(next_idx, _)) = chars.peek() {
        if next_idx < target_idx {
            let _ = chars.next();
        } else {
            break;
        }
    }
}

/// Sink accepting scrubbed UI metadata telemetry events.
pub trait UiTelemetrySink {
    fn record(&mut self, event: UiTelemetryEvent);
}

/// Bounded in-memory telemetry ring with a pinned startup record and `1/s` device-lost throttling.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RingTelemetrySink {
    max_bytes: usize,
    pinned_startup: Option<UiTelemetryEvent>,
    events: VecDeque<UiTelemetryEvent>,
    approx_bytes: usize,
    device_lost_seen: u32,
    last_device_lost_ms: Option<u64>,
    dropped_rate_limited: u64,
    security_counters: SecurityCounters,
    last_dirty_reason: DirtyReason,
    dirty_source_widget_id: u64,
}

impl Default for RingTelemetrySink {
    fn default() -> Self {
        Self::new(DEFAULT_RING_MAX_BYTES)
    }
}

impl RingTelemetrySink {
    /// Creates a bounded telemetry ring enforcing `max_bytes` for rotating entries.
    #[must_use]
    pub fn new(max_bytes: usize) -> Self {
        Self {
            max_bytes,
            pinned_startup: None,
            events: VecDeque::new(),
            approx_bytes: 0,
            device_lost_seen: 0,
            last_device_lost_ms: None,
            dropped_rate_limited: 0,
            security_counters: SecurityCounters::default(),
            last_dirty_reason: DirtyReason::Clean,
            dirty_source_widget_id: 0,
        }
    }

    /// Returns the pinned startup event, never evicted by ring rotation.
    #[must_use]
    pub const fn pinned_startup(&self) -> Option<&UiTelemetryEvent> {
        self.pinned_startup.as_ref()
    }

    /// Borrows rotating telemetry events in insertion order.
    #[must_use]
    pub const fn events(&self) -> &VecDeque<UiTelemetryEvent> {
        &self.events
    }

    /// Returns approximate byte usage of rotating entries.
    #[must_use]
    pub const fn approx_bytes(&self) -> usize {
        self.approx_bytes
    }

    /// Returns the count of device-lost events dropped by the `1/s` rate limit.
    #[must_use]
    pub const fn dropped_rate_limited(&self) -> u64 {
        self.dropped_rate_limited
    }

    /// Returns accumulated bounded security and rejection counters.
    #[must_use]
    pub const fn security_counters(&self) -> SecurityCounters {
        self.security_counters
    }

    /// Increments the counter of blocked `Escape` presses on a `SafetyModal`.
    pub fn record_safety_modal_esc_block(&mut self) {
        self.security_counters.safety_modal_esc_blocks = self
            .security_counters
            .safety_modal_esc_blocks
            .saturating_add(1);
    }

    /// Increments the counter of rejected overlay push/state errors.
    pub fn record_overlay_error(&mut self) {
        self.security_counters.overlay_errors =
            self.security_counters.overlay_errors.saturating_add(1);
    }

    /// Increments the counter of sanitized untrusted payloads.
    pub fn record_sanitized_payload(&mut self) {
        self.security_counters.sanitized_payload_count = self
            .security_counters
            .sanitized_payload_count
            .saturating_add(1);
    }

    /// Increments the counter of rejected stale handle operations.
    pub fn record_stale_handle_reject(&mut self) {
        self.security_counters.stale_handle_rejects = self
            .security_counters
            .stale_handle_rejects
            .saturating_add(1);
    }

    /// Increments the counter of display-list capacity ceiling hits.
    pub fn record_display_list_cap_hit(&mut self) {
        self.security_counters.display_list_cap_hits = self
            .security_counters
            .display_list_cap_hits
            .saturating_add(1);
    }

    /// Increments the counter of clip stack overflow rejections.
    pub fn record_clip_overflow(&mut self) {
        self.security_counters.clip_overflows =
            self.security_counters.clip_overflows.saturating_add(1);
    }

    /// Increments the counter of layout tree capacity hits.
    pub fn record_layout_cap_hit(&mut self) {
        self.security_counters.layout_cap_hits =
            self.security_counters.layout_cap_hits.saturating_add(1);
    }

    /// Adds `count` dropped characters or payloads flagged by `INV-GUI-02`.
    pub fn record_inv_gui_02_drop(&mut self, count: u64) {
        self.security_counters.inv_gui_02_drops = self
            .security_counters
            .inv_gui_02_drops
            .saturating_add(count);
    }

    /// Increments the counter of premature `SafetyModal` confirms blocked by the `300 ms` cooldown.
    pub fn record_modal_cooldown_rejection(&mut self) {
        self.security_counters.modal_cooldown_rejections = self
            .security_counters
            .modal_cooldown_rejections
            .saturating_add(1);
    }

    /// Records the most recent frame dirty reason and offending widget ID.
    pub fn record_dirty_source(&mut self, reason: DirtyReason, widget_id: u64) {
        self.last_dirty_reason = reason;
        self.dirty_source_widget_id = widget_id;
    }

    /// Returns the most recent frame dirty reason.
    #[must_use]
    pub const fn last_dirty_reason(&self) -> DirtyReason {
        self.last_dirty_reason
    }

    /// Returns the widget ID associated with the most recent dirty transition.
    #[must_use]
    pub const fn dirty_source_widget_id(&self) -> u64 {
        self.dirty_source_widget_id
    }
}

impl UiTelemetrySink for RingTelemetrySink {
    fn record(&mut self, mut event: UiTelemetryEvent) {
        event.adapter_name = crate::sanitize::sanitize_bounded_ui_text(
            &event.adapter_name,
            MAX_TELEMETRY_TEXT_BYTES,
        );
        event.note =
            crate::sanitize::sanitize_bounded_ui_text(&event.note, MAX_TELEMETRY_TEXT_BYTES);

        if event.is_startup && self.pinned_startup.is_none() {
            self.pinned_startup = Some(event);
            return;
        }

        if event.device_lost_events > 0 {
            if self.device_lost_seen >= DEVICE_LOST_BURST_LIMIT
                && let Some(last_ms) = self.last_device_lost_ms
                && event.timestamp_ms >= last_ms
                && event.timestamp_ms < last_ms.saturating_add(DEVICE_LOST_RATE_LIMIT_MS)
            {
                self.dropped_rate_limited = self.dropped_rate_limited.saturating_add(1);
                return;
            }
            self.device_lost_seen = self.device_lost_seen.saturating_add(1);
            self.last_device_lost_ms = Some(event.timestamp_ms);
        }

        let size = event.approx_size_bytes();
        if size > self.max_bytes {
            return;
        }
        while self.approx_bytes.saturating_add(size) > self.max_bytes {
            if let Some(evicted) = self.events.pop_front() {
                self.approx_bytes = self
                    .approx_bytes
                    .saturating_sub(evicted.approx_size_bytes());
            } else {
                break;
            }
        }
        self.approx_bytes = self.approx_bytes.saturating_add(size);
        self.events.push_back(event);
    }
}

#[cfg(test)]
mod scrub_tests {
    use super::scrub_k_inv_12;

    #[test]
    fn scrubs_case_insensitive_secrets_and_utf8_in_linear_time() {
        let sample = "caf\u{00e9} BEARER tok123, Password=hunter2; API_KEY=xyz sk-abcdef123456 ok";
        let scrubbed = scrub_k_inv_12(sample);
        assert!(!scrubbed.contains("tok123"));
        assert!(!scrubbed.contains("hunter2"));
        assert!(!scrubbed.contains("xyz"));
        assert!(!scrubbed.contains("sk-abcdef123456"));
        assert!(scrubbed.contains("BEARER [REDACTED:secret]"));
        assert!(scrubbed.contains("Password=[REDACTED:secret]"));
        assert!(scrubbed.contains("API_KEY=[REDACTED:secret]"));
        assert!(scrubbed.contains("caf\u{00e9}"));

        let mut large = "a".repeat(65_536);
        large.push_str(" token=secret999 tail");
        let large_scrubbed = scrub_k_inv_12(&large);
        assert!(!large_scrubbed.contains("secret999"));
        assert!(large_scrubbed.ends_with(" token=[REDACTED:secret] tail"));
    }

    #[test]
    fn scrubs_extended_patterns_and_unclosed_pem_to_eof() {
        let extended = concat!(
            r#"{"token":"json_sec_123"} "#,
            "Authorization: Basic dXNlcjpwYXNz\n",
            "gho_12345678 ghs_87654321 glpat-abcdef12 xoxb-99999999 AIzaSyDummyKey ",
            "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.dozjgNryP4J3jVmNHl0w5N_XgL0n3I9PlFUP0THsR8U ",
            "https://alice:s3cr3t@example.com/path ",
            "secret:colonval ",
            "-----BEGIN RSA PRIVATE KEY-----\nMIIE\n-----END RSA PRIVATE KEY----- after"
        );
        let out = scrub_k_inv_12(extended);
        for leak in [
            "json_sec_123",
            "dXNlcjpwYXNz",
            "gho_12345678",
            "ghs_87654321",
            "glpat-abcdef12",
            "xoxb-99999999",
            "AIzaSyDummyKey",
            "eyJhbGciOiJIUzI1NiJ9",
            "s3cr3t",
            "colonval",
            "MIIE",
        ] {
            assert!(!out.contains(leak), "leaked {leak} in: {out}");
        }
        assert!(out.contains(r#""token":"[REDACTED:secret]""#));
        assert!(out.contains("Authorization: [REDACTED:secret]"));
        assert!(out.contains("https://[REDACTED:secret]@example.com/path"));
        assert!(out.ends_with("[REDACTED:secret] after"));

        let unclosed = "before -----BEGIN PRIVATE KEY-----\nUNCLOSED_BODY_DATA_98765";
        let unclosed_out = scrub_k_inv_12(unclosed);
        assert_eq!(unclosed_out, "before [REDACTED:secret]");
    }

    #[test]
    fn scrubs_pem_multibyte_boundary_quoted_kv_spaced_bearer_and_at_in_userinfo() {
        // Multi-byte UTF-8 straddling byte 80 in PEM BEGIN/END lines must not panic.
        let mut pem_begin_utf8 = String::from("-----BEGIN ");
        pem_begin_utf8.push_str(&"a".repeat(68));
        pem_begin_utf8.push('é');
        pem_begin_utf8.push_str("tail");
        assert_eq!(scrub_k_inv_12(&pem_begin_utf8), pem_begin_utf8);

        let mut pem_end_utf8 = String::from("-----BEGIN PRIVATE KEY-----\nSECRET_BODY\n-----END ");
        pem_end_utf8.push_str(&"b".repeat(70));
        pem_end_utf8.push('é');
        pem_end_utf8.push_str("PRIVATE KEY-----");
        let pem_end_out = scrub_k_inv_12(&pem_end_utf8);
        assert!(!pem_end_out.contains("SECRET_BODY"));
        assert_eq!(pem_end_out, "[REDACTED:secret]");

        // Single-quoted, escaped-quote, spaced kv, multi-space/tab Bearer, and '@' in URL pass.
        let tricky = concat!(
            "password='hunter2' ",
            r#"token="abc\"def" "#,
            "api_key = sp_val_1 ",
            "secret= sp_val_2 ",
            "Bearer  multi_space_tok ",
            "Bearer\ttab_tok ",
            "https://alice:p@ss@example.com/v1 ",
            "secret prose stays intact"
        );
        let out = scrub_k_inv_12(tricky);
        for leak in [
            "hunter2",
            "abc",
            "def",
            "sp_val_1",
            "sp_val_2",
            "multi_space_tok",
            "tab_tok",
            "p@ss",
        ] {
            assert!(!out.contains(leak), "leaked {leak} in: {out}");
        }
        assert!(out.contains("password='[REDACTED:secret]'"));
        assert!(out.contains(r#"token="[REDACTED:secret]""#));
        assert!(out.contains("api_key = [REDACTED:secret]"));
        assert!(out.contains("secret= [REDACTED:secret]"));
        assert!(out.contains("Bearer  [REDACTED:secret]"));
        assert!(out.contains("Bearer\t[REDACTED:secret]"));
        assert!(out.contains("https://[REDACTED:secret]@example.com/v1"));
        assert!(out.ends_with("secret prose stays intact"));
    }

    #[test]
    fn ring_reanchors_device_lost_rate_limit_on_clock_regression_and_bounds_startup() {
        use super::{
            DEFAULT_RING_MAX_BYTES, DEVICE_LOST_BURST_LIMIT, DEVICE_LOST_RATE_LIMIT_MS, GpuBackend,
            MAX_TELEMETRY_TEXT_BYTES, RingTelemetrySink, UiTelemetryEvent, UiTelemetrySink,
        };

        let mut sink = RingTelemetrySink::new(DEFAULT_RING_MAX_BYTES);
        let huge_utf8 = "é".repeat(2_000);
        sink.record(UiTelemetryEvent {
            backend: GpuBackend::Metal,
            adapter_name: huge_utf8.clone(),
            is_software_fallback: false,
            device_lost_events: 0,
            web_gpu_fallback_reason: None,
            frame_p99_us: 0,
            untouched_pane_repaints: 0,
            timestamp_ms: 0,
            is_startup: true,
            note: huge_utf8,
        });
        let Some(startup) = sink.pinned_startup() else {
            panic!("expected pinned startup event");
        };
        assert!(startup.adapter_name.len() <= MAX_TELEMETRY_TEXT_BYTES);
        assert!(startup.note.len() <= MAX_TELEMETRY_TEXT_BYTES);
        assert_eq!(startup.adapter_name.len() % 2, 0);

        let lost_event = |ts: u64| UiTelemetryEvent {
            backend: GpuBackend::Vulkan,
            adapter_name: "vk".to_owned(),
            is_software_fallback: false,
            device_lost_events: 1,
            web_gpu_fallback_reason: None,
            frame_p99_us: 0,
            untouched_pane_repaints: 0,
            timestamp_ms: ts,
            is_startup: false,
            note: "reset".to_owned(),
        };
        for i in 0..DEVICE_LOST_BURST_LIMIT {
            sink.record(lost_event(10_000 + u64::from(i) * 10));
        }
        sink.record(lost_event(10_100));
        assert_eq!(sink.dropped_rate_limited(), 1);

        // Backward clock jump re-anchors the window instead of dropping indefinitely.
        sink.record(lost_event(500));
        assert_eq!(sink.dropped_rate_limited(), 1);
        sink.record(lost_event(600));
        assert_eq!(sink.dropped_rate_limited(), 2);
        sink.record(lost_event(500 + DEVICE_LOST_RATE_LIMIT_MS));
        assert_eq!(sink.dropped_rate_limited(), 2);
    }

    #[test]
    fn ring_bounds_raw_scan_strips_unsafe_ui_chars_and_redacts_split_secrets() {
        use super::{
            DEFAULT_RING_MAX_BYTES, GpuBackend, MAX_TELEMETRY_TEXT_BYTES, RingTelemetrySink,
            UiTelemetryEvent, UiTelemetrySink,
        };
        use crate::sanitize::is_unsafe_ui_char;

        let mut sink = RingTelemetrySink::new(DEFAULT_RING_MAX_BYTES);
        let mut hostile_note =
            "sk-\u{200B}ringsecret999 pass\u{200C}word=ringpass \x1b[31m\u{202E}".to_owned();
        hostile_note.push_str(&"x".repeat(64 * 1024));
        sink.record(UiTelemetryEvent {
            backend: GpuBackend::Metal,
            adapter_name: "Bea\u{202E}rer adap_tok_42".to_owned(),
            is_software_fallback: false,
            device_lost_events: 0,
            web_gpu_fallback_reason: None,
            frame_p99_us: 0,
            untouched_pane_repaints: 0,
            timestamp_ms: 1,
            is_startup: true,
            note: hostile_note,
        });
        let Some(startup) = sink.pinned_startup() else {
            panic!("expected pinned startup event");
        };
        assert!(startup.adapter_name.len() <= MAX_TELEMETRY_TEXT_BYTES);
        assert!(startup.note.len() <= MAX_TELEMETRY_TEXT_BYTES);
        assert!(!startup.adapter_name.chars().any(is_unsafe_ui_char));
        assert!(!startup.note.chars().any(is_unsafe_ui_char));
        for leak in ["ringsecret999", "ringpass", "adap_tok_42"] {
            assert!(!startup.adapter_name.contains(leak));
            assert!(!startup.note.contains(leak));
        }
    }
}
