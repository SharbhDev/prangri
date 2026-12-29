//! Pure-Rust zero-dependency `ADR-0006` OS leaf contract for CJK IME,
//! UTF-16 surrogate validation, `1x`-DPI grid fitting, and editable `AccessKit` throttling.
//!
//! This module contains zero `unsafe` code and mirrors `probes/os-leaf/protocol_spike.c`
//! so live OS backends (macOS AppKit/CoreText, Linux Wayland, Windows TSF) plug into
//! one audited contract inside `pn-ffi`.

pub use crate::os_fidelity::*;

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

/// Decoded Wayland `zwp_text_input_v3` compositor-to-client event frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WaylandTi3WireEvent {
    Enter {
        surface_id: u32,
    },
    Leave {
        surface_id: u32,
    },
    PreeditString {
        text: String,
        cursor_begin: i32,
        cursor_end: i32,
    },
    CommitString {
        text: String,
    },
    Done {
        serial: u32,
    },
}

fn read_u32_le(bytes: &[u8], cursor: &mut usize) -> Result<u32, OsLeafError> {
    let end = cursor.checked_add(4).ok_or(OsLeafError::FrameTooShort)?;
    let slice = bytes.get(*cursor..end).ok_or(OsLeafError::FrameTooShort)?;
    let arr: [u8; 4] = slice.try_into().map_err(|_| OsLeafError::FrameTooShort)?;
    *cursor = end;
    Ok(u32::from_le_bytes(arr))
}

fn read_wayland_string(bytes: &[u8], cursor: &mut usize) -> Result<String, OsLeafError> {
    let raw_len = read_u32_le(bytes, cursor)? as usize;
    if raw_len == 0 {
        return Ok(String::new());
    }
    if raw_len > MAX_WIRE_STRING_BYTES {
        return Err(OsLeafError::StringTooLong(raw_len));
    }
    let padded = (raw_len + 3) & !3;
    let payload_end = cursor
        .checked_add(raw_len)
        .ok_or(OsLeafError::FrameTooShort)?;
    let end = cursor
        .checked_add(padded)
        .ok_or(OsLeafError::FrameTooShort)?;
    let payload = bytes
        .get(*cursor..payload_end)
        .ok_or(OsLeafError::FrameTooShort)?;
    if bytes.len() < end {
        return Err(OsLeafError::FrameTooShort);
    }
    *cursor = end;
    if payload.last() != Some(&0) {
        return Err(OsLeafError::MissingNulTerminator);
    }
    let text_bytes = &payload[..raw_len - 1];
    if text_bytes.contains(&0) {
        return Err(OsLeafError::InvalidUtf8);
    }
    std::str::from_utf8(text_bytes)
        .map(str::to_owned)
        .map_err(|_| OsLeafError::InvalidUtf8)
}

/// Decodes one little-endian Wayland `zwp_text_input_v3` wire event frame fail-closed.
pub fn decode_wayland_ti3_frame(bytes: &[u8]) -> Result<WaylandTi3WireEvent, OsLeafError> {
    if bytes.len() < 8 {
        return Err(OsLeafError::FrameTooShort);
    }
    let mut cursor = 0usize;
    let object_id = read_u32_le(bytes, &mut cursor)?;
    if object_id == 0 {
        return Err(OsLeafError::InvalidObjectId);
    }
    let word1 = read_u32_le(bytes, &mut cursor)?;
    let opcode = (word1 & 0xFFFF) as u16;
    let msg_len = (word1 >> 16) as usize;
    if msg_len < 8 || msg_len != bytes.len() || !msg_len.is_multiple_of(4) {
        return Err(OsLeafError::DeclaredLengthMismatch);
    }
    let ev = match opcode {
        0 => WaylandTi3WireEvent::Enter {
            surface_id: read_u32_le(bytes, &mut cursor)?,
        },
        1 => WaylandTi3WireEvent::Leave {
            surface_id: read_u32_le(bytes, &mut cursor)?,
        },
        2 => {
            let text = read_wayland_string(bytes, &mut cursor)?;
            let cursor_begin = read_u32_le(bytes, &mut cursor)? as i32;
            let cursor_end = read_u32_le(bytes, &mut cursor)? as i32;
            validate_preedit_cursor(&text, cursor_begin, cursor_end)?;
            WaylandTi3WireEvent::PreeditString {
                text,
                cursor_begin,
                cursor_end,
            }
        }
        3 => WaylandTi3WireEvent::CommitString {
            text: read_wayland_string(bytes, &mut cursor)?,
        },
        5 => WaylandTi3WireEvent::Done {
            serial: read_u32_le(bytes, &mut cursor)?,
        },
        other => return Err(OsLeafError::UnknownOpcode(other)),
    };
    if cursor != msg_len {
        return Err(OsLeafError::DeclaredLengthMismatch);
    }
    Ok(ev)
}

/// Client-to-compositor Wayland `zwp_text_input_v3` wire request (`opcodes 0..=7`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WaylandTi3WireRequest {
    Destroy,
    Enable,
    Disable,
    SetSurroundingText {
        text: String,
        cursor: i32,
        anchor: i32,
    },
    SetTextChangeCause {
        cause: u32,
    },
    SetContentType {
        hint: u32,
        purpose: u32,
    },
    SetCursorRectangle {
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    },
    Commit,
}

fn push_wayland_string(out: &mut Vec<u8>, text: &str) -> Result<(), OsLeafError> {
    if text.as_bytes().contains(&0) {
        return Err(OsLeafError::EmbeddedNul);
    }
    let raw_len = text
        .len()
        .checked_add(1)
        .ok_or(OsLeafError::StringTooLong(usize::MAX))?;
    if raw_len > MAX_WIRE_STRING_BYTES {
        return Err(OsLeafError::StringTooLong(raw_len));
    }
    let padded = (raw_len + 3) & !3;
    out.extend_from_slice(&(raw_len as u32).to_le_bytes());
    out.extend_from_slice(text.as_bytes());
    out.push(0);
    let pad_bytes = padded - raw_len;
    out.resize(out.len() + pad_bytes, 0);
    Ok(())
}

/// Encodes one little-endian Wayland `zwp_text_input_v3` client request frame fail-closed.
pub fn encode_wayland_ti3_request(
    object_id: u32,
    req: &WaylandTi3WireRequest,
) -> Result<Vec<u8>, OsLeafError> {
    if object_id == 0 {
        return Err(OsLeafError::InvalidObjectId);
    }
    let mut payload = Vec::new();
    let opcode: u16 = match req {
        WaylandTi3WireRequest::Destroy => 0,
        WaylandTi3WireRequest::Enable => 1,
        WaylandTi3WireRequest::Disable => 2,
        WaylandTi3WireRequest::SetSurroundingText {
            text,
            cursor,
            anchor,
        } => {
            if *cursor < 0 || *anchor < 0 {
                return Err(OsLeafError::OutOfBounds {
                    offset: usize::MAX,
                    len: text.len(),
                });
            }
            let cur = *cursor as usize;
            let anc = *anchor as usize;
            if cur > text.len() || !text.is_char_boundary(cur) {
                return Err(OsLeafError::OutOfBounds {
                    offset: cur,
                    len: text.len(),
                });
            }
            if anc > text.len() || !text.is_char_boundary(anc) {
                return Err(OsLeafError::OutOfBounds {
                    offset: anc,
                    len: text.len(),
                });
            }
            push_wayland_string(&mut payload, text)?;
            payload.extend_from_slice(&cursor.to_le_bytes());
            payload.extend_from_slice(&anchor.to_le_bytes());
            3
        }
        WaylandTi3WireRequest::SetTextChangeCause { cause } => {
            if *cause > 1 {
                return Err(OsLeafError::InvalidEnumValue(*cause));
            }
            payload.extend_from_slice(&cause.to_le_bytes());
            4
        }
        WaylandTi3WireRequest::SetContentType { hint, purpose } => {
            if *hint & !MAX_WAYLAND_CONTENT_HINT_MASK != 0 {
                return Err(OsLeafError::InvalidEnumValue(*hint));
            }
            if *purpose > MAX_WAYLAND_CONTENT_PURPOSE {
                return Err(OsLeafError::InvalidEnumValue(*purpose));
            }
            payload.extend_from_slice(&hint.to_le_bytes());
            payload.extend_from_slice(&purpose.to_le_bytes());
            5
        }
        WaylandTi3WireRequest::SetCursorRectangle {
            x,
            y,
            width,
            height,
        } => {
            if *width < 0 || *height < 0 {
                return Err(OsLeafError::InvalidGeometry);
            }
            payload.extend_from_slice(&x.to_le_bytes());
            payload.extend_from_slice(&y.to_le_bytes());
            payload.extend_from_slice(&width.to_le_bytes());
            payload.extend_from_slice(&height.to_le_bytes());
            6
        }
        WaylandTi3WireRequest::Commit => 7,
    };

    let total_len = 8usize
        .checked_add(payload.len())
        .ok_or(OsLeafError::DeclaredLengthMismatch)?;
    if total_len > usize::from(u16::MAX) || !total_len.is_multiple_of(4) {
        return Err(OsLeafError::DeclaredLengthMismatch);
    }
    let word1 = u32::from(opcode) | ((total_len as u32) << 16);
    let mut frame = Vec::with_capacity(total_len);
    frame.extend_from_slice(&object_id.to_le_bytes());
    frame.extend_from_slice(&word1.to_le_bytes());
    frame.extend_from_slice(&payload);
    Ok(frame)
}

fn has_invalid_path_chars(path: &str) -> bool {
    path.is_empty()
        || path.chars().any(|c| {
            c == '\0'
                || c.is_control()
                || c.is_whitespace()
                || c == '\\'
                || is_invisible_or_bidi_char(c)
        })
        || path.split('/').any(|seg| seg == "..")
}

/// Resolves and validates the Wayland compositor Unix socket path fail-closed.
pub fn resolve_wayland_socket_path(
    xdg_runtime_dir: Option<&str>,
    wayland_display: Option<&str>,
) -> Result<String, OsLeafError> {
    let display = wayland_display.unwrap_or("wayland-0");
    if has_invalid_path_chars(display) {
        return Err(OsLeafError::InvalidSocketPath);
    }
    let resolved = if display.starts_with('/') {
        if display == "/" || display.ends_with('/') {
            return Err(OsLeafError::InvalidSocketPath);
        }
        display.to_owned()
    } else {
        if display.contains('/') || display == "." {
            return Err(OsLeafError::InvalidSocketPath);
        }
        let runtime_dir = xdg_runtime_dir.ok_or(OsLeafError::InvalidSocketPath)?;
        if has_invalid_path_chars(runtime_dir) || !runtime_dir.starts_with('/') {
            return Err(OsLeafError::InvalidSocketPath);
        }
        let trimmed = runtime_dir.trim_end_matches('/');
        if trimmed.is_empty() {
            return Err(OsLeafError::InvalidSocketPath);
        }
        format!("{trimmed}/{display}")
    };
    if resolved.len() > MAX_UNIX_SUN_PATH_BYTES || has_invalid_path_chars(&resolved) {
        return Err(OsLeafError::InvalidSocketPath);
    }
    Ok(resolved)
}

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

/// Windows `IMM`/`TSF` UTF-16 composition bridge enforcing `ADR-0006` surrogate and Vim invariants.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowsTsfComposition {
    ime_enabled: bool,
    composing: bool,
    preedit: String,
    committed: String,
    caret_utf16: usize,
    buffer_rev: u64,
}

impl WindowsTsfComposition {
    /// Creates a new Windows TSF composition state machine.
    #[must_use]
    pub const fn new(ime_enabled: bool) -> Self {
        Self {
            ime_enabled,
            composing: false,
            preedit: String::new(),
            committed: String::new(),
            caret_utf16: 0,
            buffer_rev: 0,
        }
    }

    #[must_use]
    pub const fn ime_enabled(&self) -> bool {
        self.ime_enabled
    }

    #[must_use]
    pub const fn is_composing(&self) -> bool {
        self.composing
    }

    #[must_use]
    pub fn preedit(&self) -> &str {
        &self.preedit
    }

    #[must_use]
    pub fn committed(&self) -> &str {
        &self.committed
    }

    #[must_use]
    pub const fn caret_utf16(&self) -> usize {
        self.caret_utf16
    }

    #[must_use]
    pub const fn buffer_rev(&self) -> u64 {
        self.buffer_rev
    }

    /// Toggles IME mode (disabling in Vim Normal mode drops active composition without commit).
    pub fn set_ime_enabled(&mut self, enabled: bool) {
        self.ime_enabled = enabled;
        if !enabled {
            self.cancel_composition();
        }
    }

    /// Starts a composition session only when IME is enabled.
    pub fn start_composition(&mut self) -> bool {
        if !self.ime_enabled {
            return false;
        }
        self.composing = true;
        self.preedit.clear();
        self.caret_utf16 = 0;
        true
    }

    /// Updates composition from UTF-16 code units, rejecting unpaired/split surrogates.
    pub fn update_composition_utf16(
        &mut self,
        units: &[u16],
        caret_utf16: usize,
    ) -> Result<(), OsLeafError> {
        if !self.ime_enabled {
            return Err(OsLeafError::OutOfBounds {
                offset: caret_utf16,
                len: 0,
            });
        }
        if units.len() > MAX_WIRE_STRING_BYTES {
            return Err(OsLeafError::StringTooLong(units.len()));
        }
        let decoded = String::from_utf16(units).map_err(|_| OsLeafError::InvalidUtf8)?;
        if caret_utf16 > units.len() {
            return Err(OsLeafError::OutOfBounds {
                offset: caret_utf16,
                len: units.len(),
            });
        }
        if utf16_to_utf8_offset(&decoded, caret_utf16).is_none() {
            return Err(OsLeafError::SplitSurrogate(caret_utf16));
        }
        self.composing = true;
        self.preedit = decoded;
        self.caret_utf16 = caret_utf16;
        Ok(())
    }

    /// Commits active preedit text, advancing `buffer_rev` once.
    pub fn commit_composition(&mut self) -> bool {
        if !self.ime_enabled || !self.composing {
            return false;
        }
        self.committed.push_str(&self.preedit);
        self.preedit.clear();
        self.composing = false;
        self.caret_utf16 = self.committed.encode_utf16().count();
        self.buffer_rev = self.buffer_rev.saturating_add(1);
        true
    }

    /// Drops active composition without mutating `committed` or `buffer_rev`.
    pub fn cancel_composition(&mut self) {
        self.preedit.clear();
        self.composing = false;
        self.caret_utf16 = self.committed.encode_utf16().count();
    }

    /// Returns the integer caret rectangle for the active composition or committed buffer.
    #[must_use]
    pub fn caret_rect(&self, cell_w: i32, cell_h: i32) -> OsCaretRect {
        let text = if self.composing {
            self.preedit.as_str()
        } else {
            self.committed.as_str()
        };
        nstext_first_rect(text, self.caret_utf16, 0, cell_w, cell_h)
    }

    /// Applies one typed Windows `TSF` event; returns `Ok(true)` only on commit.
    pub fn apply_event(&mut self, ev: &WindowsTsfEvent) -> Result<bool, OsLeafError> {
        match ev {
            WindowsTsfEvent::StartComposition => {
                let _ = self.start_composition();
                Ok(false)
            }
            WindowsTsfEvent::UpdateCompositionUtf16 { units, caret_utf16 } => {
                self.update_composition_utf16(units, *caret_utf16)?;
                Ok(false)
            }
            WindowsTsfEvent::CommitComposition => Ok(self.commit_composition()),
            WindowsTsfEvent::CancelComposition => {
                self.cancel_composition();
                Ok(false)
            }
            WindowsTsfEvent::SetImeEnabled(enabled) => {
                self.set_ime_enabled(*enabled);
                Ok(false)
            }
        }
    }
}

/// Typed event dispatched into [`WindowsTsfComposition::apply_event`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WindowsTsfEvent {
    StartComposition,
    UpdateCompositionUtf16 { units: Vec<u16>, caret_utf16: usize },
    CommitComposition,
    CancelComposition,
    SetImeEnabled(bool),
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

impl OsImeLeaf for WindowsTsfComposition {
    fn set_ime_enabled(&mut self, enabled: bool) {
        self.set_ime_enabled(enabled);
    }

    fn is_ime_enabled(&self) -> bool {
        self.ime_enabled()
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
        self.caret_rect(cell_w, cell_h)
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

fn validate_preedit_cursor(
    text: &str,
    cursor_begin: i32,
    cursor_end: i32,
) -> Result<(), OsLeafError> {
    if cursor_begin == -1 && cursor_end == -1 {
        return Ok(());
    }
    let len = text.len();
    let Ok(begin) = usize::try_from(cursor_begin) else {
        return Err(OsLeafError::OutOfBounds { offset: 0, len });
    };
    let Ok(end) = usize::try_from(cursor_end) else {
        return Err(OsLeafError::OutOfBounds { offset: begin, len });
    };
    if begin > len {
        return Err(OsLeafError::OutOfBounds { offset: begin, len });
    }
    if end > len || begin > end {
        return Err(OsLeafError::OutOfBounds { offset: end, len });
    }
    if !text.is_char_boundary(begin) || !text.is_char_boundary(end) {
        return Err(OsLeafError::InvalidUtf8);
    }
    Ok(())
}

/// Bounded streaming frame reassembler for little-endian Wayland `zwp_text_input_v3` messages.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WaylandWireFrameBuffer {
    buf: Vec<u8>,
}

impl WaylandWireFrameBuffer {
    /// Creates an empty Wayland wire frame buffer.
    #[must_use]
    pub const fn new() -> Self {
        Self { buf: Vec::new() }
    }

    /// Returns the number of unconsumed bytes currently buffered.
    #[must_use]
    pub fn buffered_len(&self) -> usize {
        self.buf.len()
    }

    /// Clears all buffered bytes.
    pub fn clear(&mut self) {
        self.buf.clear();
    }

    /// Appends received wire bytes, failing closed without mutation if the buffer bound is exceeded.
    pub fn push_bytes(&mut self, chunk: &[u8]) -> Result<(), OsLeafError> {
        let next_len = self
            .buf
            .len()
            .checked_add(chunk.len())
            .ok_or(OsLeafError::BufferOverflow)?;
        if next_len > MAX_WIRE_BUFFER_BYTES {
            return Err(OsLeafError::BufferOverflow);
        }
        self.buf.extend_from_slice(chunk);
        Ok(())
    }

    /// Extracts the next complete Wayland wire frame when available.
    ///
    /// Clears the buffer and returns [`OsLeafError::DeclaredLengthMismatch`] on invalid headers.
    pub fn next_frame(&mut self) -> Result<Option<Vec<u8>>, OsLeafError> {
        let Some(word1_bytes) = self.buf.get(4..8) else {
            return Ok(None);
        };
        let Ok(word1_arr): Result<[u8; 4], _> = word1_bytes.try_into() else {
            return Ok(None);
        };
        let word1 = u32::from_le_bytes(word1_arr);
        let declared_len = (word1 >> 16) as usize;
        if declared_len < 8
            || !declared_len.is_multiple_of(4)
            || declared_len > MAX_WIRE_FRAME_BYTES
        {
            self.buf.clear();
            return Err(OsLeafError::DeclaredLengthMismatch);
        }
        if self.buf.len() < declared_len {
            return Ok(None);
        }
        let frame = self.buf.drain(..declared_len).collect();
        Ok(Some(frame))
    }
}

/// Client-side Wayland `zwp_text_input_v3` session combining outbound framing and inbound reassembly.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaylandTi3ClientSession {
    object_id: u32,
    state: WaylandTextInputV3,
    rx: WaylandWireFrameBuffer,
    tx_queue: Vec<Vec<u8>>,
    commit_serial: u32,
}

impl WaylandTi3ClientSession {
    /// Creates a new client session for a non-zero Wayland `zwp_text_input_v3` object ID.
    pub fn new(object_id: u32, enabled: bool, initial_serial: u32) -> Result<Self, OsLeafError> {
        if object_id == 0 {
            return Err(OsLeafError::InvalidObjectId);
        }
        Ok(Self {
            object_id,
            state: WaylandTextInputV3::new(enabled, initial_serial),
            rx: WaylandWireFrameBuffer::new(),
            tx_queue: Vec::new(),
            commit_serial: 0,
        })
    }

    /// Returns the Wayland object ID bound to this session.
    #[must_use]
    pub const fn object_id(&self) -> u32 {
        self.object_id
    }

    /// Returns the number of client `commit` requests queued by this session.
    #[must_use]
    pub const fn commit_serial(&self) -> u32 {
        self.commit_serial
    }

    /// Returns the number of outbound frames currently waiting to flush.
    #[must_use]
    pub fn pending_outbound_frames(&self) -> usize {
        self.tx_queue.len()
    }

    /// Returns the number of unconsumed inbound wire bytes currently buffered.
    #[must_use]
    pub fn buffered_rx_len(&self) -> usize {
        self.rx.buffered_len()
    }

    /// Returns the underlying double-buffered [`WaylandTextInputV3`] state machine.
    #[must_use]
    pub const fn state(&self) -> &WaylandTextInputV3 {
        &self.state
    }

    fn queue_batch(&mut self, reqs: &[WaylandTi3WireRequest]) -> Result<(), OsLeafError> {
        let next_count = self
            .tx_queue
            .len()
            .checked_add(reqs.len())
            .ok_or(OsLeafError::BufferOverflow)?;
        if next_count > MAX_OUTBOUND_QUEUE_FRAMES {
            return Err(OsLeafError::BufferOverflow);
        }
        let mut encoded = Vec::with_capacity(reqs.len());
        for req in reqs {
            encoded.push(encode_wayland_ti3_request(self.object_id, req)?);
        }
        for req in reqs {
            match req {
                WaylandTi3WireRequest::Enable => self.state.set_enabled(true),
                WaylandTi3WireRequest::Disable => self.state.set_enabled(false),
                WaylandTi3WireRequest::Commit => {
                    self.commit_serial = self.commit_serial.wrapping_add(1);
                }
                _ => {}
            }
        }
        self.tx_queue.extend(encoded);
        Ok(())
    }

    /// Encodes and queues one client `zwp_text_input_v3` request fail-closed.
    pub fn queue_request(&mut self, req: &WaylandTi3WireRequest) -> Result<(), OsLeafError> {
        self.queue_batch(core::slice::from_ref(req))
    }

    /// Atomically queues `enable` followed by `commit`.
    pub fn enable_and_commit(&mut self) -> Result<(), OsLeafError> {
        self.queue_batch(&[WaylandTi3WireRequest::Enable, WaylandTi3WireRequest::Commit])
    }

    /// Atomically queues `disable` followed by `commit`, clearing active preedit for Vim Normal mode.
    pub fn disable_and_commit(&mut self) -> Result<(), OsLeafError> {
        self.queue_batch(&[
            WaylandTi3WireRequest::Disable,
            WaylandTi3WireRequest::Commit,
        ])
    }

    /// Atomically queues `set_surrounding_text`, `set_cursor_rectangle`, and `commit`.
    pub fn sync_surrounding_and_caret(
        &mut self,
        text: &str,
        cursor: i32,
        anchor: i32,
        caret: OsCaretRect,
    ) -> Result<(), OsLeafError> {
        self.queue_batch(&[
            WaylandTi3WireRequest::SetSurroundingText {
                text: text.to_owned(),
                cursor,
                anchor,
            },
            WaylandTi3WireRequest::SetCursorRectangle {
                x: caret.x,
                y: caret.y,
                width: caret.w,
                height: caret.h,
            },
            WaylandTi3WireRequest::Commit,
        ])
    }

    /// Returns a flattened copy of queued outbound frames without draining the queue.
    #[must_use]
    pub fn peek_outbound_bytes(&self) -> Vec<u8> {
        let total = self.tx_queue.iter().map(Vec::len).sum();
        let mut out = Vec::with_capacity(total);
        for frame in &self.tx_queue {
            out.extend_from_slice(frame);
        }
        out
    }

    /// Drains and flattens all queued outbound frames in FIFO order.
    pub fn take_outbound_bytes(&mut self) -> Vec<u8> {
        let total = self.tx_queue.iter().map(Vec::len).sum();
        let mut out = Vec::with_capacity(total);
        for frame in self.tx_queue.drain(..) {
            out.extend_from_slice(&frame);
        }
        out
    }

    /// Feeds incoming compositor bytes through the reassembler, decoder, and state machine.
    ///
    /// Clears the receive buffer fail-closed if any frame fails to decode.
    pub fn ingest_wire_bytes(
        &mut self,
        chunk: &[u8],
    ) -> Result<Vec<WaylandTi3WireEvent>, OsLeafError> {
        self.rx.push_bytes(chunk)?;
        let mut events = Vec::new();
        while let Some(frame) = self.rx.next_frame()? {
            let ev = match decode_wayland_ti3_frame(&frame) {
                Ok(ev) => ev,
                Err(err) => {
                    self.rx.clear();
                    return Err(err);
                }
            };
            let _ = self.state.apply_wire_event(&ev);
            events.push(ev);
        }
        Ok(events)
    }
}

impl OsImeLeaf for WaylandTi3ClientSession {
    fn set_ime_enabled(&mut self, enabled: bool) {
        self.state.set_enabled(enabled);
    }

    fn is_ime_enabled(&self) -> bool {
        self.state.enabled()
    }

    fn preedit(&self) -> &str {
        self.state.preedit()
    }

    fn committed(&self) -> &str {
        self.state.committed()
    }

    fn buffer_rev(&self) -> u64 {
        self.state.buffer_rev()
    }

    fn caret_rect(&self, cell_w: i32, cell_h: i32) -> OsCaretRect {
        self.state.caret_rect(cell_w, cell_h)
    }
}

/// Safe `std::os::unix::net::UnixStream` transport wrapping [`WaylandTi3ClientSession`].
#[cfg(unix)]
pub struct WaylandTi3UnixTransport {
    stream: std::os::unix::net::UnixStream,
    session: WaylandTi3ClientSession,
}

#[cfg(unix)]
impl WaylandTi3UnixTransport {
    const DEFAULT_TIMEOUT: std::time::Duration = std::time::Duration::from_millis(250);

    /// Validates `socket_path`, initializes the client session, and connects to the Unix socket.
    pub fn connect_path(
        socket_path: &str,
        object_id: u32,
        enabled: bool,
        initial_serial: u32,
    ) -> Result<Self, OsLeafError> {
        let validated = resolve_wayland_socket_path(None, Some(socket_path))?;
        let session = WaylandTi3ClientSession::new(object_id, enabled, initial_serial)?;
        let stream = std::os::unix::net::UnixStream::connect(&validated)
            .map_err(|err| OsLeafError::Io(err.kind()))?;
        stream
            .set_read_timeout(Some(Self::DEFAULT_TIMEOUT))
            .map_err(|err| OsLeafError::Io(err.kind()))?;
        stream
            .set_write_timeout(Some(Self::DEFAULT_TIMEOUT))
            .map_err(|err| OsLeafError::Io(err.kind()))?;
        Ok(Self { stream, session })
    }

    /// Resolves the socket path from Wayland environment variables and connects.
    pub fn connect_env(
        xdg_runtime_dir: Option<&str>,
        wayland_display: Option<&str>,
        object_id: u32,
        enabled: bool,
        initial_serial: u32,
    ) -> Result<Self, OsLeafError> {
        let path = resolve_wayland_socket_path(xdg_runtime_dir, wayland_display)?;
        Self::connect_path(&path, object_id, enabled, initial_serial)
    }

    /// Updates both read and write socket timeouts.
    pub fn set_timeouts(
        &mut self,
        timeout: Option<std::time::Duration>,
    ) -> Result<(), OsLeafError> {
        self.stream
            .set_read_timeout(timeout)
            .map_err(|err| OsLeafError::Io(err.kind()))?;
        self.stream
            .set_write_timeout(timeout)
            .map_err(|err| OsLeafError::Io(err.kind()))?;
        Ok(())
    }

    /// Returns an immutable reference to the underlying [`WaylandTi3ClientSession`].
    #[must_use]
    pub const fn session(&self) -> &WaylandTi3ClientSession {
        &self.session
    }

    /// Returns a mutable reference to the underlying [`WaylandTi3ClientSession`].
    pub fn session_mut(&mut self) -> &mut WaylandTi3ClientSession {
        &mut self.session
    }

    /// Writes all queued outbound frames to the socket, draining only on full write success.
    pub fn flush_outbound(&mut self) -> Result<usize, OsLeafError> {
        use std::io::Write;

        let bytes = self.session.peek_outbound_bytes();
        if bytes.is_empty() {
            return Ok(0);
        }
        self.stream
            .write_all(&bytes)
            .map_err(|err| OsLeafError::Io(err.kind()))?;
        let _ = self.session.take_outbound_bytes();
        Ok(bytes.len())
    }

    /// Reads one chunk from the Unix socket and feeds it into the session state machine.
    pub fn poll_once(&mut self) -> Result<Vec<WaylandTi3WireEvent>, OsLeafError> {
        use std::io::Read;

        let mut buf = [0u8; 4096];
        match self.stream.read(&mut buf) {
            Ok(0) => Err(OsLeafError::Io(std::io::ErrorKind::UnexpectedEof)),
            Ok(n) => self.session.ingest_wire_bytes(&buf[..n]),
            Err(err)
                if matches!(
                    err.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                Ok(Vec::new())
            }
            Err(err) => Err(OsLeafError::Io(err.kind())),
        }
    }
}

/// UTF-16 character range mirroring AppKit's `NSRange` for `NSTextInputClient`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NsRange {
    pub location: usize,
    pub length: usize,
}

impl NsRange {
    /// Returns the exclusive UTF-16 end offset, or `None` on overflow.
    #[must_use]
    pub const fn end(&self) -> Option<usize> {
        self.location.checked_add(self.length)
    }
}

/// Typed event dispatched into [`MacOsTextInputClient::apply_event`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MacOsTextInputEvent {
    SetMarkedText {
        text: String,
        selected_range: NsRange,
    },
    InsertText {
        text: String,
    },
    UnmarkText,
    SetImeEnabled(bool),
}

/// Safe Rust macOS `NSTextInputClient` state machine mirroring `probes/os-leaf/macos_spike.m`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MacOsTextInputClient {
    ime_enabled: bool,
    committed: String,
    marked: String,
    marked_range: Option<NsRange>,
    selected_range: NsRange,
    buffer_rev: u64,
}

impl MacOsTextInputClient {
    /// Creates a new macOS text input client with the given IME enable state.
    #[must_use]
    pub const fn new(ime_enabled: bool) -> Self {
        Self {
            ime_enabled,
            committed: String::new(),
            marked: String::new(),
            marked_range: None,
            selected_range: NsRange {
                location: 0,
                length: 0,
            },
            buffer_rev: 0,
        }
    }

    /// Reports whether active uncommitted marked (`preedit`) text is present.
    #[must_use]
    pub const fn has_marked_text(&self) -> bool {
        self.marked_range.is_some()
    }

    /// Returns the active marked range inside UTF-16 coordinates, if any.
    #[must_use]
    pub const fn marked_range(&self) -> Option<NsRange> {
        self.marked_range
    }

    /// Returns the active UTF-16 selection range.
    #[must_use]
    pub const fn selected_range(&self) -> NsRange {
        self.selected_range
    }

    /// Enables or disables IME composition, clearing active marked text when disabled.
    pub fn set_ime_enabled(&mut self, enabled: bool) {
        self.ime_enabled = enabled;
        if !enabled {
            self.marked.clear();
            self.marked_range = None;
        }
    }

    /// Stages marked (`preedit`) text with fail-closed UTF-16 surrogate validation.
    ///
    /// Never increments `buffer_rev`; rejects invalid ranges without mutating active state.
    pub fn set_marked_text(
        &mut self,
        text: impl Into<String>,
        selected_range: NsRange,
    ) -> Result<(), OsLeafError> {
        if !self.ime_enabled {
            self.marked.clear();
            self.marked_range = None;
            return Ok(());
        }
        let text = text.into();
        if text.len() > MAX_WIRE_STRING_BYTES {
            return Err(OsLeafError::StringTooLong(text.len()));
        }
        let utf16_len = text.encode_utf16().count();
        if selected_range.location > utf16_len {
            return Err(OsLeafError::OutOfBounds {
                offset: selected_range.location,
                len: utf16_len,
            });
        }
        if utf16_to_utf8_offset(&text, selected_range.location).is_none() {
            return Err(OsLeafError::SplitSurrogate(selected_range.location));
        }
        let Some(end) = selected_range.end() else {
            return Err(OsLeafError::OutOfBounds {
                offset: usize::MAX,
                len: utf16_len,
            });
        };
        if end > utf16_len {
            return Err(OsLeafError::OutOfBounds {
                offset: end,
                len: utf16_len,
            });
        }
        if utf16_to_utf8_offset(&text, end).is_none() {
            return Err(OsLeafError::SplitSurrogate(end));
        }
        self.marked = text;
        self.marked_range = if utf16_len == 0 {
            None
        } else {
            Some(NsRange {
                location: self.committed.encode_utf16().count(),
                length: utf16_len,
            })
        };
        self.selected_range = selected_range;
        Ok(())
    }

    /// Clears active marked text without mutating `committed` or `buffer_rev`.
    pub fn unmark_text(&mut self) {
        self.marked.clear();
        self.marked_range = None;
    }

    /// Commits text into the document buffer and increments `buffer_rev` once.
    pub fn insert_text(&mut self, text: impl Into<String>) -> bool {
        if !self.ime_enabled {
            self.marked.clear();
            self.marked_range = None;
            return false;
        }
        let s = text.into();
        self.committed.push_str(&s);
        self.marked.clear();
        self.marked_range = None;
        self.selected_range = NsRange {
            location: self.committed.encode_utf16().count(),
            length: 0,
        };
        self.buffer_rev = self.buffer_rev.saturating_add(1);
        true
    }

    /// Computes `NSTextInputClient::firstRectForCharacterRange` with surrogate guarding.
    #[must_use]
    pub fn first_rect_for_character_range(
        &self,
        range: NsRange,
        cell_w: i32,
        cell_h: i32,
    ) -> OsCaretRect {
        nstext_first_rect(
            &self.committed,
            range.location,
            range.length,
            cell_w,
            cell_h,
        )
    }

    /// Returns the committed substring for a validated UTF-16 range, or `None` fail-closed.
    #[must_use]
    pub fn attributed_substring_for_proposed_range(&self, range: NsRange) -> Option<&str> {
        let end = range.end()?;
        let b0 = utf16_to_utf8_offset(&self.committed, range.location)?;
        let b1 = utf16_to_utf8_offset(&self.committed, end)?;
        self.committed.get(b0..b1)
    }

    /// Dispatches one typed macOS text input event; returns `Ok(true)` only on commit.
    pub fn apply_event(&mut self, ev: &MacOsTextInputEvent) -> Result<bool, OsLeafError> {
        match ev {
            MacOsTextInputEvent::SetMarkedText {
                text,
                selected_range,
            } => {
                self.set_marked_text(text.clone(), *selected_range)?;
                Ok(false)
            }
            MacOsTextInputEvent::InsertText { text } => Ok(self.insert_text(text.clone())),
            MacOsTextInputEvent::UnmarkText => {
                self.unmark_text();
                Ok(false)
            }
            MacOsTextInputEvent::SetImeEnabled(enabled) => {
                self.set_ime_enabled(*enabled);
                Ok(false)
            }
        }
    }
}

impl OsImeLeaf for MacOsTextInputClient {
    fn set_ime_enabled(&mut self, enabled: bool) {
        self.set_ime_enabled(enabled);
    }

    fn is_ime_enabled(&self) -> bool {
        self.ime_enabled
    }

    fn preedit(&self) -> &str {
        &self.marked
    }

    fn committed(&self) -> &str {
        &self.committed
    }

    fn buffer_rev(&self) -> u64 {
        self.buffer_rev
    }

    fn caret_rect(&self, cell_w: i32, cell_h: i32) -> OsCaretRect {
        let text = if !self.marked.is_empty() {
            self.marked.as_str()
        } else {
            self.committed.as_str()
        };
        let end_utf16 = text.encode_utf16().count();
        nstext_first_rect(text, end_utf16, 0, cell_w, cell_h)
    }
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
mod hardening_tests {
    use super::*;

    fn wl_frame(opcode: u16, payload: &[u8]) -> Vec<u8> {
        let total = 8 + payload.len();
        let mut out = Vec::with_capacity(total);
        out.extend_from_slice(&1u32.to_le_bytes());
        out.extend_from_slice(&(((total as u32) << 16) | u32::from(opcode)).to_le_bytes());
        out.extend_from_slice(payload);
        out
    }

    fn wl_str(raw: &[u8]) -> Vec<u8> {
        let len = raw.len() as u32;
        let padded = (raw.len() + 3) & !3;
        let mut out = Vec::with_capacity(4 + padded);
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(raw);
        out.resize(4 + padded, 0);
        out
    }

    #[test]
    fn decode_wayland_rejects_embedded_nul_and_invalid_preedit_cursors() {
        let nul_payload = wl_str(b"ok\0hidden\0");
        assert_eq!(
            decode_wayland_ti3_frame(&wl_frame(3, &nul_payload)),
            Err(OsLeafError::InvalidUtf8)
        );

        // Out-of-bounds cursor
        let mut oob = wl_str(b"hi\0");
        oob.extend_from_slice(&0i32.to_le_bytes());
        oob.extend_from_slice(&99i32.to_le_bytes());
        assert!(matches!(
            decode_wayland_ti3_frame(&wl_frame(2, &oob)),
            Err(OsLeafError::OutOfBounds { .. })
        ));

        // Inverted cursor (begin > end)
        let mut inv = wl_str(b"hi\0");
        inv.extend_from_slice(&2i32.to_le_bytes());
        inv.extend_from_slice(&1i32.to_le_bytes());
        assert!(matches!(
            decode_wayland_ti3_frame(&wl_frame(2, &inv)),
            Err(OsLeafError::OutOfBounds { .. })
        ));

        // Mid-UTF-8 char boundary on 3-byte kanji
        let mut mid = wl_str("日\0".as_bytes());
        mid.extend_from_slice(&1i32.to_le_bytes());
        mid.extend_from_slice(&3i32.to_le_bytes());
        assert_eq!(
            decode_wayland_ti3_frame(&wl_frame(2, &mid)),
            Err(OsLeafError::InvalidUtf8)
        );

        // Hidden cursor (-1, -1) remains valid per Wayland spec
        let mut hidden = wl_str(b"hi\0");
        hidden.extend_from_slice(&(-1i32).to_le_bytes());
        hidden.extend_from_slice(&(-1i32).to_le_bytes());
        assert!(decode_wayland_ti3_frame(&wl_frame(2, &hidden)).is_ok());

        // Non-finite scale factors fail closed
        assert!(!Dpi1xGridHint::should_smooth_fonts(f32::INFINITY));
        assert!(!Dpi1xGridHint::should_smooth_fonts(f32::NAN));
    }

    #[test]
    fn pn_assure_03_invisibles_rejected_in_wayland_path_and_stripped_in_a11y_label() {
        let bad_chars = [
            '\u{034F}', '\u{115F}', '\u{17B4}', '\u{206A}', '\u{3164}', '\u{FE0F}', '\u{FFA0}',
            '\u{FFF9}',
        ];
        for ch in bad_chars {
            let disp = format!("wayland{ch}0");
            assert_eq!(
                resolve_wayland_socket_path(Some("/run/user/1000"), Some(&disp)),
                Err(OsLeafError::InvalidSocketPath),
                "expected U+{:04X} rejected in wayland_display",
                ch as u32
            );
            let dir = format!("/run/user/1000{ch}");
            assert_eq!(
                resolve_wayland_socket_path(Some(&dir), Some("wayland-0")),
                Err(OsLeafError::InvalidSocketPath),
                "expected U+{:04X} rejected in xdg_runtime_dir",
                ch as u32
            );
        }
        let mixed = "o\u{034F}\u{115F}\u{17B4}\u{206A}\u{3164}\u{FE0F}\u{FFA0}\u{FFF9}k";
        let mut mixed_throttle = EditableA11yThrottle::new(1, mixed);
        let mixed_snap = mixed_throttle.build_snapshot(1_000, true, "hi", 1, false);
        assert_eq!(mixed_snap.as_ref().map(|s| s.label.as_str()), Some("ok"));

        let oversized = format!("{}ok", "\u{206A}".repeat(3_000));
        let mut throttle = EditableA11yThrottle::new(2, oversized);
        let snap = throttle.build_snapshot(1_000, true, "hi", 1, false);
        assert!(snap.is_none());
    }
}
