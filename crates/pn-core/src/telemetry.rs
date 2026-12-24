//! `UiTelemetrySink`, `K-INV-12` secret scrubbing, pinned startup records, and bounded ring.

use std::collections::VecDeque;

/// Default maximum ring buffer size (`4 MiB`).
pub const DEFAULT_RING_MAX_BYTES: usize = 4 * 1024 * 1024;

/// Initial unthrottled device-lost record burst before `1/s` rate limiting.
pub const DEVICE_LOST_BURST_LIMIT: u32 = 3;

/// Rate-limit window for device-lost records after the initial burst (`1,000 ms`).
pub const DEVICE_LOST_RATE_LIMIT_MS: u64 = 1_000;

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

/// Redacts common credential patterns before telemetry persistence (`K-INV-12`).
#[must_use]
pub fn scrub_k_inv_12(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.char_indices().peekable();
    let bytes = input.as_bytes();

    while let Some((idx, ch)) = chars.next() {
        let rest = &input[idx..];

        // Redact "Bearer <token>" (case-insensitive).
        if starts_with_ignore_ascii_case(rest, "bearer ") && at_word_boundary(bytes, idx) {
            out.push_str(&rest[..7]);
            out.push_str("[REDACTED]");
            let skip_len = 7 + rest[7..]
                .find(|c: char| c.is_whitespace() || c == ',' || c == ';' || c == '"' || c == '\'')
                .unwrap_or(rest.len() - 7);
            advance_past(&mut chars, idx + skip_len);
            continue;
        }

        // Redact key=value secret fields (case-insensitive key prefix).
        if let Some(key_len) = match_secret_kv(rest)
            && at_word_boundary(bytes, idx)
        {
            out.push_str(&rest[..key_len]);
            out.push_str("[REDACTED]");
            let val = &rest[key_len..];
            let val_len = val
                .find(|c: char| c.is_whitespace() || c == '&' || c == ',' || c == ';' || c == '"')
                .unwrap_or(val.len());
            advance_past(&mut chars, idx + key_len + val_len);
            continue;
        }

        // Redact prefixed API tokens (`sk-`, `ghp_`, `AKIA`).
        if (rest.starts_with("sk-") || rest.starts_with("ghp_") || rest.starts_with("AKIA"))
            && at_word_boundary(bytes, idx)
        {
            let tok_len = rest
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.'))
                .unwrap_or(rest.len());
            if tok_len >= 8 {
                out.push_str("[REDACTED]");
                advance_past(&mut chars, idx + tok_len);
                continue;
            }
        }

        out.push(ch);
    }

    out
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

fn match_secret_kv(rest: &str) -> Option<usize> {
    for prefix in ["password=", "token=", "secret=", "api_key="] {
        if starts_with_ignore_ascii_case(rest, prefix) {
            return Some(prefix.len());
        }
    }
    None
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
}

impl UiTelemetrySink for RingTelemetrySink {
    fn record(&mut self, mut event: UiTelemetryEvent) {
        event.adapter_name = scrub_k_inv_12(&event.adapter_name);
        event.note = scrub_k_inv_12(&event.note);

        if event.is_startup && self.pinned_startup.is_none() {
            self.pinned_startup = Some(event);
            return;
        }

        if event.device_lost_events > 0 {
            if self.device_lost_seen >= DEVICE_LOST_BURST_LIMIT
                && let Some(last_ms) = self.last_device_lost_ms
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
        assert!(scrubbed.contains("BEARER [REDACTED]"));
        assert!(scrubbed.contains("Password=[REDACTED]"));
        assert!(scrubbed.contains("API_KEY=[REDACTED]"));
        assert!(scrubbed.contains("caf\u{00e9}"));

        let mut large = "a".repeat(65_536);
        large.push_str(" token=secret999 tail");
        let large_scrubbed = scrub_k_inv_12(&large);
        assert!(!large_scrubbed.contains("secret999"));
        assert!(large_scrubbed.ends_with(" token=[REDACTED] tail"));
    }
}
