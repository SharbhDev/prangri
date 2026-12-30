//! Pure-Rust zero-dependency `ADR-0006` OS leaf contract for CJK IME,
//! UTF-16 surrogate validation, `1x`-DPI grid fitting, and editable `AccessKit` throttling.
//!
//! This module contains zero `unsafe` code and mirrors `probes/os-leaf/protocol_spike.c`
//! so live OS backends (macOS AppKit/CoreText, Linux Wayland, Windows TSF) plug into
//! one audited contract inside `pn-ffi`.

pub use crate::os_fidelity::*;

mod macos;
mod wayland_session;
mod wayland_wire;
mod windows_tsf;

pub use macos::{MacOsTextInputClient, MacOsTextInputEvent, NsRange};
#[cfg(unix)]
pub use wayland_session::WaylandTi3UnixTransport;
use wayland_session::validate_preedit_cursor;
pub use wayland_session::{WaylandTi3ClientSession, WaylandWireFrameBuffer};
pub use wayland_wire::{
    WaylandTi3WireEvent, WaylandTi3WireRequest, decode_wayland_ti3_frame,
    encode_wayland_ti3_request, resolve_wayland_socket_path,
};
pub use windows_tsf::{WindowsTsfComposition, WindowsTsfEvent};

/// Minimum vertical stem luminance peak accepted for `1x`-DPI grid-fitted glyphs.
pub const MIN_1X_STEM_PEAK: u8 = 200;

/// Minimum interval in milliseconds between coalesced stream `AccessKit` updates (`<= 15 Hz`).
pub const MIN_STREAM_INTERVAL_MS: u64 = 67;

/// Maximum UTF-8 byte length retained for an [`EditableA11yThrottle`] label.
pub const MAX_A11Y_LABEL_BYTES: usize = 256;

const MAX_RAW_A11Y_LABEL_BYTES: usize = 4_096;

/// Wayland `zwp_text_input_v3::content_hint` valid bitmask (`0x1..=0x200`).
const MAX_WAYLAND_CONTENT_HINT_MASK: u32 = 0x03FF;

/// Wayland `zwp_text_input_v3::content_purpose` max enum value (`terminal = 13`).
const MAX_WAYLAND_CONTENT_PURPOSE: u32 = 13;

fn truncate_utf8(raw: &str, max_bytes: usize) -> &str {
    if raw.len() <= max_bytes {
        return raw;
    }
    let mut end = max_bytes;
    while !raw.is_char_boundary(end) {
        end -= 1;
    }
    &raw[..end]
}

fn is_invisible_or_bidi_char(ch: char) -> bool {
    matches!(
        ch,
        '\u{00AD}'
            | '\u{034F}'
            | '\u{0600}'..='\u{0605}'
            | '\u{061C}'
            | '\u{06DD}'
            | '\u{070F}'
            | '\u{0890}'..='\u{0891}'
            | '\u{08E2}'
            | '\u{115F}'..='\u{1160}'
            | '\u{17B4}'..='\u{17B5}'
            | '\u{180B}'..='\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{3164}'
            | '\u{FE00}'..='\u{FE0F}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{FFF9}'..='\u{FFFB}'
            | '\u{1BCA0}'..='\u{1BCA3}'
            | '\u{1D173}'..='\u{1D17A}'
            | '\u{E0000}'..='\u{E007F}'
            | '\u{E0100}'..='\u{E01EF}'
    )
}

fn sanitize_throttle_label(raw: &str) -> String {
    let bounded = truncate_utf8(raw, MAX_RAW_A11Y_LABEL_BYTES);
    let mut out = String::with_capacity(bounded.len().min(MAX_A11Y_LABEL_BYTES));
    for ch in bounded.chars() {
        let mapped = match ch {
            '\t' | '\r' | '\n' => Some(' '),
            c if c.is_control() || is_invisible_or_bidi_char(c) => None,
            c => Some(c),
        };
        if let Some(c) = mapped {
            if out.len().saturating_add(c.len_utf8()) > MAX_A11Y_LABEL_BYTES {
                break;
            }
            out.push(c);
        }
    }
    out
}

/// Maximum wire string payload accepted by the Wayland `zwp_text_input_v3` decoder.
pub const MAX_WIRE_STRING_BYTES: usize = 4096;

/// Maximum byte length allowed for a Unix domain socket path (`sun_path` minus NUL).
pub const MAX_UNIX_SUN_PATH_BYTES: usize = 107;

/// Maximum byte length allowed for one framed Wayland `zwp_text_input_v3` wire message.
pub const MAX_WIRE_FRAME_BYTES: usize = 8192;

/// Maximum buffered byte length retained in [`WaylandWireFrameBuffer`].
pub const MAX_WIRE_BUFFER_BYTES: usize = 65_536;

/// Maximum queued outbound frames retained in [`WaylandTi3ClientSession`].
pub const MAX_OUTBOUND_QUEUE_FRAMES: usize = 64;

/// Fail-closed error returned by Wayland wire decoding and Windows TSF UTF-16 bridges.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OsLeafError {
    FrameTooShort,
    DeclaredLengthMismatch,
    UnknownOpcode(u16),
    StringTooLong(usize),
    MissingNulTerminator,
    InvalidUtf8,
    SplitSurrogate(usize),
    OutOfBounds { offset: usize, len: usize },
    InvalidObjectId,
    EmbeddedNul,
    InvalidGeometry,
    InvalidEnumValue(u32),
    InvalidSocketPath,
    BufferOverflow,
    Io(std::io::ErrorKind),
}

impl core::fmt::Display for OsLeafError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::FrameTooShort => f.write_str("wire frame shorter than 8-byte Wayland header"),
            Self::DeclaredLengthMismatch => {
                f.write_str("wire frame declared length does not match buffer or 4-byte alignment")
            }
            Self::UnknownOpcode(op) => write!(f, "unknown zwp_text_input_v3 opcode {op}"),
            Self::StringTooLong(n) => {
                write!(
                    f,
                    "wire string length {n} exceeds MAX_WIRE_STRING_BYTES ({MAX_WIRE_STRING_BYTES})"
                )
            }
            Self::MissingNulTerminator => f.write_str("wire string missing trailing NUL byte"),
            Self::InvalidUtf8 => f.write_str("invalid UTF-8 or unpaired UTF-16 surrogate sequence"),
            Self::SplitSurrogate(off) => {
                write!(f, "UTF-16 offset {off} splits a surrogate pair")
            }
            Self::OutOfBounds { offset, len } => {
                write!(f, "UTF-16 offset {offset} exceeds length {len}")
            }
            Self::InvalidObjectId => f.write_str("Wayland object_id must be non-zero"),
            Self::EmbeddedNul => f.write_str("Wayland wire string contains an embedded NUL byte"),
            Self::InvalidGeometry => f.write_str("cursor rectangle width and height must be >= 0"),
            Self::InvalidEnumValue(v) => {
                write!(f, "invalid zwp_text_input_v3 enum value {v}")
            }
            Self::InvalidSocketPath => f.write_str("invalid Wayland socket path configuration"),
            Self::BufferOverflow => {
                f.write_str("Wayland wire buffer or outbound queue exceeded bound")
            }
            Self::Io(kind) => write!(f, "Wayland Unix socket I/O failure: {kind:?}"),
        }
    }
}

impl core::error::Error for OsLeafError {}

/// Headless state machine matching Wayland `zwp_text_input_v3` double-buffered commit rules.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WaylandTextInputV3 {
    enabled: bool,
    active_serial: u32,
    buffer_rev: u64,
    preedit: String,
    committed: String,
    pending_preedit: Option<String>,
    pending_commit: Option<String>,
}

impl WaylandTextInputV3 {
    /// Creates an input state machine with an initial serial and enabled flag.
    #[must_use]
    pub const fn new(enabled: bool, active_serial: u32) -> Self {
        Self {
            enabled,
            active_serial,
            buffer_rev: 0,
            preedit: String::new(),
            committed: String::new(),
            pending_preedit: None,
            pending_commit: None,
        }
    }

    /// Returns whether IME input is active (`false` in Vim Normal mode).
    #[must_use]
    pub const fn enabled(&self) -> bool {
        self.enabled
    }

    /// Returns the last accepted Wayland serial.
    #[must_use]
    pub const fn active_serial(&self) -> u32 {
        self.active_serial
    }

    /// Returns the document revision (never incremented during `preedit`).
    #[must_use]
    pub const fn buffer_rev(&self) -> u64 {
        self.buffer_rev
    }

    /// Returns the active uncommitted `preedit` text.
    #[must_use]
    pub fn preedit(&self) -> &str {
        &self.preedit
    }

    /// Returns all committed UTF-8 text.
    #[must_use]
    pub fn committed(&self) -> &str {
        &self.committed
    }

    /// Enables or disables IME composition (clearing active `preedit` when disabled).
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if !enabled {
            self.preedit.clear();
            self.pending_preedit = None;
            self.pending_commit = None;
        }
    }

    /// Stages a pending `preedit_string` event until `done(serial)`.
    pub fn set_preedit(&mut self, text: impl Into<String>) {
        self.pending_preedit = Some(text.into());
    }

    /// Stages a pending `commit_string` event until `done(serial)`.
    pub fn set_commit(&mut self, text: impl Into<String>) {
        self.pending_commit = Some(text.into());
    }

    /// Commits pending double-buffered state on `done(serial)`.
    ///
    /// Returns `false` and clears pending state if the serial is stale or IME is disabled.
    pub fn done(&mut self, serial: u32) -> bool {
        if serial <= self.active_serial {
            self.pending_preedit = None;
            self.pending_commit = None;
            return false;
        }
        self.active_serial = serial;
        if !self.enabled {
            self.preedit.clear();
            self.pending_preedit = None;
            self.pending_commit = None;
            return false;
        }
        if let Some(pending) = self.pending_preedit.take() {
            self.preedit = pending;
        }
        if let Some(commit) = self.pending_commit.take() {
            self.committed.push_str(&commit);
            self.buffer_rev = self.buffer_rev.saturating_add(1);
            self.preedit.clear();
        }
        true
    }

    /// Applies one decoded wire event; returns `true` when `done(serial)` committed state.
    pub fn apply_wire_event(&mut self, ev: &WaylandTi3WireEvent) -> bool {
        match ev {
            WaylandTi3WireEvent::Enter { .. } => false,
            WaylandTi3WireEvent::Leave { .. } => {
                self.preedit.clear();
                self.pending_preedit = None;
                self.pending_commit = None;
                false
            }
            WaylandTi3WireEvent::PreeditString { text, .. } => {
                self.set_preedit(text.clone());
                false
            }
            WaylandTi3WireEvent::CommitString { text } => {
                self.set_commit(text.clone());
                false
            }
            WaylandTi3WireEvent::Done { serial } => self.done(*serial),
        }
    }
}

/// Unified first-party OS IME leaf contract shared across Wayland and Windows backends.
pub trait OsImeLeaf {
    fn set_ime_enabled(&mut self, enabled: bool);
    fn is_ime_enabled(&self) -> bool;
    fn preedit(&self) -> &str;
    fn committed(&self) -> &str;
    fn buffer_rev(&self) -> u64;
    fn caret_rect(&self, cell_w: i32, cell_h: i32) -> OsCaretRect;
}

impl OsImeLeaf for WaylandTextInputV3 {
    fn set_ime_enabled(&mut self, enabled: bool) {
        self.set_enabled(enabled);
    }

    fn is_ime_enabled(&self) -> bool {
        self.enabled()
    }

    fn preedit(&self) -> &str {
        self.preedit()
    }

    fn committed(&self) -> &str {
        self.committed()
    }

    fn buffer_rev(&self) -> u64 {
        self.buffer_rev()
    }

    fn caret_rect(&self, cell_w: i32, cell_h: i32) -> OsCaretRect {
        let text = if !self.preedit.is_empty() {
            self.preedit.as_str()
        } else {
            self.committed.as_str()
        };
        let end_utf16 = text.encode_utf16().count();
        nstext_first_rect(text, end_utf16, 0, cell_w, cell_h)
    }
}

/// Integer OS caret rectangle returned for `NSTextInputClient` / `TSF` geometry queries.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OsCaretRect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl OsCaretRect {
    /// Returns the empty zero rectangle (`NSZeroRect`) used on fail-closed rejection.
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            x: 0,
            y: 0,
            w: 0,
            h: 0,
        }
    }
}

/// Converts a UTF-16 code-unit offset inside `text` to a UTF-8 byte offset.
///
/// Fails closed with `None` if `target_utf16` lands inside a surrogate pair or out of bounds.
#[must_use]
pub fn utf16_to_utf8_offset(text: &str, target_utf16: usize) -> Option<usize> {
    let mut u16_pos = 0usize;
    for (byte_idx, ch) in text.char_indices() {
        if u16_pos == target_utf16 {
            return Some(byte_idx);
        }
        let step = ch.len_utf16();
        if target_utf16 > u16_pos && target_utf16 < u16_pos + step {
            return None;
        }
        u16_pos = u16_pos.saturating_add(step);
    }
    if target_utf16 == u16_pos {
        Some(text.len())
    } else {
        None
    }
}

/// Computes `NSTextInputClient::firstRectForCharacterRange` geometry with surrogate guarding.
///
/// Returns [`OsCaretRect::empty`] if either range endpoint splits a surrogate pair or overflows.
#[must_use]
pub fn nstext_first_rect(
    text: &str,
    loc_utf16: usize,
    len_utf16: usize,
    cell_w: i32,
    cell_h: i32,
) -> OsCaretRect {
    if cell_w <= 0 || cell_h <= 0 {
        return OsCaretRect::empty();
    }
    let Some(end_utf16) = loc_utf16.checked_add(len_utf16) else {
        return OsCaretRect::empty();
    };
    let (Some(b0), Some(b1)) = (
        utf16_to_utf8_offset(text, loc_utf16),
        utf16_to_utf8_offset(text, end_utf16),
    ) else {
        return OsCaretRect::empty();
    };
    if b1 < b0 {
        return OsCaretRect::empty();
    }
    let x = i32::try_from(loc_utf16)
        .unwrap_or(i32::MAX)
        .saturating_mul(cell_w);
    let w = if len_utf16 == 0 {
        2
    } else {
        i32::try_from(len_utf16)
            .unwrap_or(i32::MAX)
            .saturating_mul(cell_w)
    };
    OsCaretRect {
        x,
        y: 0,
        w,
        h: cell_h,
    }
}

/// `1x`-DPI integer grid-fitting policy from `ADR-0006`.
pub struct Dpi1xGridHint;

impl Dpi1xGridHint {
    /// Minimum vertical stem luminance peak (`200/255`).
    pub const MIN_STEM_PEAK: u8 = MIN_1X_STEM_PEAK;

    /// Disables subpixel font smoothing at `<= 1.0x` display scale.
    #[must_use]
    pub fn should_smooth_fonts(scale_factor: f32) -> bool {
        scale_factor.is_finite() && scale_factor > 1.0
    }

    /// Snaps a baseline coordinate to the nearest integer pixel at `1x` scale.
    #[must_use]
    pub fn snap_baseline_1x(baseline: f32) -> i32 {
        if !baseline.is_finite() {
            return 0;
        }
        const MIN_I32_F32: f32 = i32::MIN as f32;
        const MAX_I32_F32: f32 = i32::MAX as f32;
        baseline.round().clamp(MIN_I32_F32, MAX_I32_F32) as i32
    }

    /// Returns `true` when the vertical stem peak satisfies the `ADR-0006` crispness floor.
    #[must_use]
    pub const fn validate_stem_peak(peak: u8) -> bool {
        peak >= MIN_1X_STEM_PEAK
    }
}

/// Editable `AccessKit` update coalescer (`0 ms` direct input, `>= 67 ms` stream updates).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditableA11yThrottle {
    node_id: u64,
    label: String,
    has_stream: bool,
    last_stream_ms: u64,
    commits: u32,
}

impl EditableA11yThrottle {
    /// Creates an editable accessibility throttle for one node.
    #[must_use]
    pub fn new(node_id: u64, label: impl Into<String>) -> Self {
        let raw_label = label.into();
        Self {
            node_id,
            label: sanitize_throttle_label(&raw_label),
            has_stream: false,
            last_stream_ms: 0,
            commits: 0,
        }
    }

    /// Returns total flushed `AccessKit` commits.
    #[must_use]
    pub const fn commits(&self) -> u32 {
        self.commits
    }

    /// Flushes direct user input at `0 ms` when `node_id != 0` and `label` is non-empty.
    pub fn push_interactive_input(&mut self, _now_ms: u64) -> bool {
        if self.node_id == 0 || self.label.is_empty() {
            return false;
        }
        self.commits = self.commits.saturating_add(1);
        true
    }

    /// Coalesces streaming updates so consecutive flushes stay at least `67 ms` apart (`<= 15 Hz`).
    pub fn push_stream_update(&mut self, now_ms: u64) -> bool {
        if self.node_id == 0 || self.label.is_empty() {
            return false;
        }
        if !self.has_stream
            || now_ms < self.last_stream_ms
            || now_ms >= self.last_stream_ms.saturating_add(MIN_STREAM_INTERVAL_MS)
        {
            self.has_stream = true;
            self.last_stream_ms = now_ms;
            self.commits = self.commits.saturating_add(1);
            return true;
        }
        false
    }

    /// Validates UTF-16 caret alignment fail-closed and emits a snapshot when flushed.
    pub fn build_snapshot(
        &mut self,
        now_ms: u64,
        interactive: bool,
        text: &str,
        caret_utf16: usize,
        preedit_active: bool,
    ) -> Option<EditableA11ySnapshot> {
        let caret_utf8_byte = utf16_to_utf8_offset(text, caret_utf16)?;
        let flushed = if interactive {
            self.push_interactive_input(now_ms)
        } else {
            self.push_stream_update(now_ms)
        };
        if !flushed {
            return None;
        }
        Some(EditableA11ySnapshot {
            node_id: self.node_id,
            label: self.label.clone(),
            text_len_bytes: text.len(),
            caret_utf8_byte,
            preedit_active,
            commit_seq: self.commits,
        })
    }
}

/// Surrogate-guarded editable accessibility snapshot emitted by [`EditableA11yThrottle`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditableA11ySnapshot {
    pub node_id: u64,
    pub label: String,
    pub text_len_bytes: usize,
    pub caret_utf8_byte: usize,
    pub preedit_active: bool,
    pub commit_seq: u32,
}

/// Unified 3-OS `ADR-0006` leaf bridge combining IME composition, `1x`-DPI policy, and `AccessKit`.
#[derive(Clone, Debug, PartialEq)]
pub struct OsLeafBridge<L: OsImeLeaf> {
    leaf: L,
    a11y: EditableA11yThrottle,
    scale_factor: f32,
}

impl<L: OsImeLeaf> OsLeafBridge<L> {
    /// Creates a new unified bridge wrapping one OS IME leaf backend.
    #[must_use]
    pub fn new(leaf: L, node_id: u64, label: impl Into<String>, scale_factor: f32) -> Self {
        Self {
            leaf,
            a11y: EditableA11yThrottle::new(node_id, label),
            scale_factor,
        }
    }

    /// Borrows the underlying OS IME leaf backend.
    #[must_use]
    pub const fn leaf(&self) -> &L {
        &self.leaf
    }

    /// Mutably borrows the underlying OS IME leaf backend.
    pub fn leaf_mut(&mut self) -> &mut L {
        &mut self.leaf
    }

    /// Borrows the editable `AccessKit` update coalescer.
    #[must_use]
    pub const fn a11y(&self) -> &EditableA11yThrottle {
        &self.a11y
    }

    /// Returns the active display scale factor.
    #[must_use]
    pub const fn scale_factor(&self) -> f32 {
        self.scale_factor
    }

    /// Updates the active display scale factor.
    pub fn set_scale_factor(&mut self, scale_factor: f32) {
        self.scale_factor = scale_factor;
    }

    /// Disables subpixel font smoothing at `<= 1.0x` display scale or non-finite inputs.
    #[must_use]
    pub fn should_smooth_fonts(&self) -> bool {
        Dpi1xGridHint::should_smooth_fonts(self.scale_factor)
    }

    /// Snaps a baseline coordinate to integer pixels, returning `0` for non-finite values.
    #[must_use]
    pub fn snap_baseline(&self, baseline: f32) -> i32 {
        if !baseline.is_finite() {
            return 0;
        }
        Dpi1xGridHint::snap_baseline_1x(baseline)
    }

    /// Returns the integer caret rectangle from the wrapped OS IME leaf.
    #[must_use]
    pub fn caret_rect(&self, cell_w: i32, cell_h: i32) -> OsCaretRect {
        self.leaf.caret_rect(cell_w, cell_h)
    }

    /// Emits a surrogate-guarded `AccessKit` snapshot honoring `0 ms` input and `<= 15 Hz` stream caps.
    pub fn emit_a11y_snapshot(
        &mut self,
        now_ms: u64,
        interactive: bool,
    ) -> Option<EditableA11ySnapshot> {
        let preedit_active = !self.leaf.preedit().is_empty();
        let text = if preedit_active {
            self.leaf.preedit()
        } else {
            self.leaf.committed()
        };
        let caret_utf16 = text.encode_utf16().count();
        self.a11y
            .build_snapshot(now_ms, interactive, text, caret_utf16, preedit_active)
    }
}

#[cfg(test)]
mod hardening_tests;
