//! Wayland text-input-v3 wire codec and socket path validation.

use super::*;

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

pub(super) fn read_u32_le(bytes: &[u8], cursor: &mut usize) -> Result<u32, OsLeafError> {
    let end = cursor.checked_add(4).ok_or(OsLeafError::FrameTooShort)?;
    let slice = bytes.get(*cursor..end).ok_or(OsLeafError::FrameTooShort)?;
    let arr: [u8; 4] = slice.try_into().map_err(|_| OsLeafError::FrameTooShort)?;
    *cursor = end;
    Ok(u32::from_le_bytes(arr))
}

pub(super) fn read_wayland_string(bytes: &[u8], cursor: &mut usize) -> Result<String, OsLeafError> {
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

pub(super) fn push_wayland_string(out: &mut Vec<u8>, text: &str) -> Result<(), OsLeafError> {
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

pub(super) fn has_invalid_path_chars(path: &str) -> bool {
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
