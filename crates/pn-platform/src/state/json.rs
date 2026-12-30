//! Bounded JSON parser and string escape for UI state.

use super::*;

pub(super) fn escape_json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\x08' => out.push_str("\\b"),
            '\x0C' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let code = c as u32;
                let _ = core::fmt::Write::write_fmt(&mut out, format_args!("\\u{code:04x}"));
            }
            c => out.push(c),
        }
    }
    out
}

pub struct JsonParser<'a> {
    pub(super) bytes: &'a [u8],
    pub(super) pos: usize,
}

impl<'a> JsonParser<'a> {
    #[must_use]
    pub const fn new(src: &'a str) -> Self {
        Self {
            bytes: src.as_bytes(),
            pos: 0,
        }
    }

    #[must_use]
    pub fn peek_byte(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    pub fn next_byte(&mut self) -> Option<u8> {
        let b = self.bytes.get(self.pos).copied()?;
        self.pos += 1;
        Some(b)
    }

    pub fn skip_ws(&mut self) {
        while matches!(self.peek_byte(), Some(b' ' | b'\n' | b'\r' | b'\t')) {
            self.pos += 1;
        }
    }

    #[must_use]
    pub const fn is_eof(&self) -> bool {
        self.pos >= self.bytes.len()
    }

    pub fn expect_byte(&mut self, expected: u8) -> Result<(), StateDecodeError> {
        if self.next_byte() == Some(expected) {
            Ok(())
        } else {
            Err(StateDecodeError::InvalidJson)
        }
    }

    pub(super) fn parse_hex4(&mut self) -> Result<u16, StateDecodeError> {
        let mut value = 0u16;
        for _ in 0..4 {
            let b = self.next_byte().ok_or(StateDecodeError::InvalidJson)?;
            let digit = match b {
                b'0'..=b'9' => u16::from(b - b'0'),
                b'a'..=b'f' => u16::from(b - b'a') + 10,
                b'A'..=b'F' => u16::from(b - b'A') + 10,
                _ => return Err(StateDecodeError::InvalidJson),
            };
            value = (value << 4) | digit;
        }
        Ok(value)
    }

    pub(super) fn parse_unicode_escape(&mut self) -> Result<char, StateDecodeError> {
        let unit = self.parse_hex4()?;
        if (0xD800..=0xDBFF).contains(&unit) {
            if self.next_byte() != Some(b'\\') || self.next_byte() != Some(b'u') {
                return Err(StateDecodeError::InvalidJson);
            }
            let low = self.parse_hex4()?;
            if !(0xDC00..=0xDFFF).contains(&low) {
                return Err(StateDecodeError::InvalidJson);
            }
            let combined =
                0x1_0000 + ((u32::from(unit) - 0xD800) << 10) + (u32::from(low) - 0xDC00);
            char::from_u32(combined).ok_or(StateDecodeError::InvalidJson)
        } else if (0xDC00..=0xDFFF).contains(&unit) {
            Err(StateDecodeError::InvalidJson)
        } else {
            char::from_u32(u32::from(unit)).ok_or(StateDecodeError::InvalidJson)
        }
    }

    fn push_bounded(out: &mut String, ch: char) -> Result<(), StateDecodeError> {
        if out.len().saturating_add(ch.len_utf8()) > MAX_JSON_STRING_BYTES {
            return Err(StateDecodeError::InvalidJson);
        }
        out.push(ch);
        Ok(())
    }

    pub fn parse_string(&mut self) -> Result<String, StateDecodeError> {
        self.expect_byte(b'"')?;
        let mut out = String::new();
        while let Some(b) = self.next_byte() {
            match b {
                b'"' => return Ok(out),
                b'\\' => match self.next_byte() {
                    Some(b'"') => Self::push_bounded(&mut out, '"')?,
                    Some(b'\\') => Self::push_bounded(&mut out, '\\')?,
                    Some(b'/') => Self::push_bounded(&mut out, '/')?,
                    Some(b'b') => Self::push_bounded(&mut out, '\x08')?,
                    Some(b'f') => Self::push_bounded(&mut out, '\x0C')?,
                    Some(b'n') => Self::push_bounded(&mut out, '\n')?,
                    Some(b'r') => Self::push_bounded(&mut out, '\r')?,
                    Some(b't') => Self::push_bounded(&mut out, '\t')?,
                    Some(b'u') => {
                        let ch = self.parse_unicode_escape()?;
                        Self::push_bounded(&mut out, ch)?;
                    }
                    _ => return Err(StateDecodeError::InvalidJson),
                },
                c if c < 0x20 => return Err(StateDecodeError::InvalidJson),
                _ => {
                    let start = self.pos - 1;
                    let mut len = 1usize;
                    while core::str::from_utf8(&self.bytes[start..start + len]).is_err() {
                        len += 1;
                        if start + len > self.bytes.len() || len > 4 {
                            return Err(StateDecodeError::InvalidJson);
                        }
                    }
                    let ch = core::str::from_utf8(&self.bytes[start..start + len])
                        .ok()
                        .and_then(|s| s.chars().next())
                        .ok_or(StateDecodeError::InvalidJson)?;
                    Self::push_bounded(&mut out, ch)?;
                    self.pos = start + len;
                }
            }
        }
        Err(StateDecodeError::InvalidJson)
    }

    pub(super) const fn is_json_delimiter(b: Option<u8>) -> bool {
        matches!(
            b,
            None | Some(b' ' | b'\n' | b'\r' | b'\t' | b',' | b'}' | b']')
        )
    }

    pub fn parse_bool(&mut self, field: &'static str) -> Result<bool, StateDecodeError> {
        let rest = &self.bytes[self.pos..];
        if rest.starts_with(b"true") && Self::is_json_delimiter(rest.get(4).copied()) {
            self.pos += 4;
            Ok(true)
        } else if rest.starts_with(b"false") && Self::is_json_delimiter(rest.get(5).copied()) {
            self.pos += 5;
            Ok(false)
        } else {
            Err(StateDecodeError::InvalidValue(field))
        }
    }

    pub(super) fn parse_number_token(&mut self) -> Result<&'a str, StateDecodeError> {
        let start = self.pos;
        if self.peek_byte() == Some(b'-') {
            self.pos += 1;
        }
        match self.peek_byte() {
            Some(b'0') => {
                self.pos += 1;
                if matches!(self.peek_byte(), Some(b'0'..=b'9')) {
                    return Err(StateDecodeError::InvalidJson);
                }
            }
            Some(b'1'..=b'9') => {
                self.pos += 1;
                while matches!(self.peek_byte(), Some(b'0'..=b'9')) {
                    self.pos += 1;
                }
            }
            _ => return Err(StateDecodeError::InvalidJson),
        }
        if self.peek_byte() == Some(b'.') {
            self.pos += 1;
            let frac_start = self.pos;
            while matches!(self.peek_byte(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
            if self.pos == frac_start {
                return Err(StateDecodeError::InvalidJson);
            }
        }
        if matches!(self.peek_byte(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek_byte(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            let exp_start = self.pos;
            while matches!(self.peek_byte(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
            if self.pos == exp_start {
                return Err(StateDecodeError::InvalidJson);
            }
        }
        if !Self::is_json_delimiter(self.peek_byte()) {
            return Err(StateDecodeError::InvalidJson);
        }
        core::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| StateDecodeError::InvalidJson)
    }

    pub fn parse_u32(&mut self, field: &'static str) -> Result<u32, StateDecodeError> {
        let tok = self.parse_number_token()?;
        tok.parse::<u32>()
            .map_err(|_| StateDecodeError::InvalidValue(field))
    }

    pub fn parse_u64(&mut self, field: &'static str) -> Result<u64, StateDecodeError> {
        let tok = self.parse_number_token()?;
        tok.parse::<u64>()
            .map_err(|_| StateDecodeError::InvalidValue(field))
    }

    pub(super) fn parse_f32_array(
        &mut self,
        field: &'static str,
    ) -> Result<Vec<f32>, StateDecodeError> {
        self.expect_byte(b'[')?;
        self.skip_ws();
        let mut out = Vec::new();
        if self.peek_byte() == Some(b']') {
            let _ = self.next_byte();
            return Ok(out);
        }
        loop {
            self.skip_ws();
            let tok = self.parse_number_token()?;
            let val = tok
                .parse::<f32>()
                .map_err(|_| StateDecodeError::InvalidValue(field))?;
            if !val.is_finite() || out.len() >= MAX_SPLIT_RATIOS {
                return Err(StateDecodeError::InvalidValue(field));
            }
            out.push(val.clamp(0.05, 0.95));
            self.skip_ws();
            match self.peek_byte() {
                Some(b',') => {
                    let _ = self.next_byte();
                }
                Some(b']') => {
                    let _ = self.next_byte();
                    return Ok(out);
                }
                _ => return Err(StateDecodeError::InvalidJson),
            }
        }
    }

    pub fn skip_value(&mut self, depth: usize) -> Result<(), StateDecodeError> {
        let mut remaining = MAX_SKIP_NODES;
        self.skip_value_bounded(depth, &mut remaining)
    }

    fn skip_value_bounded(
        &mut self,
        depth: usize,
        remaining: &mut usize,
    ) -> Result<(), StateDecodeError> {
        if depth >= MAX_JSON_DEPTH || *remaining == 0 {
            return Err(StateDecodeError::InvalidJson);
        }
        *remaining -= 1;
        self.skip_ws();
        match self.peek_byte() {
            Some(b'"') => {
                let _ = self.parse_string()?;
                Ok(())
            }
            Some(b'{') => {
                let _ = self.next_byte();
                self.skip_ws();
                if self.peek_byte() == Some(b'}') {
                    let _ = self.next_byte();
                    return Ok(());
                }
                let mut seen = BTreeSet::new();
                loop {
                    self.skip_ws();
                    let key = self.parse_string()?;
                    if !seen.insert(key) {
                        return Err(StateDecodeError::InvalidJson);
                    }
                    self.skip_ws();
                    self.expect_byte(b':')?;
                    self.skip_value_bounded(depth + 1, remaining)?;
                    self.skip_ws();
                    match self.peek_byte() {
                        Some(b',') => {
                            let _ = self.next_byte();
                        }
                        Some(b'}') => {
                            let _ = self.next_byte();
                            return Ok(());
                        }
                        _ => return Err(StateDecodeError::InvalidJson),
                    }
                }
            }
            Some(b'[') => {
                let _ = self.next_byte();
                self.skip_ws();
                if self.peek_byte() == Some(b']') {
                    let _ = self.next_byte();
                    return Ok(());
                }
                loop {
                    self.skip_value_bounded(depth + 1, remaining)?;
                    self.skip_ws();
                    match self.peek_byte() {
                        Some(b',') => {
                            let _ = self.next_byte();
                        }
                        Some(b']') => {
                            let _ = self.next_byte();
                            return Ok(());
                        }
                        _ => return Err(StateDecodeError::InvalidJson),
                    }
                }
            }
            Some(b't') => {
                let _ = self.parse_bool("unknown")?;
                Ok(())
            }
            Some(b'f') => {
                let _ = self.parse_bool("unknown")?;
                Ok(())
            }
            Some(b'n') => {
                let rest = &self.bytes[self.pos..];
                if rest.starts_with(b"null") && Self::is_json_delimiter(rest.get(4).copied()) {
                    self.pos += 4;
                    Ok(())
                } else {
                    Err(StateDecodeError::InvalidJson)
                }
            }
            Some(b'0'..=b'9' | b'-') => {
                let _ = self.parse_number_token()?;
                Ok(())
            }
            _ => Err(StateDecodeError::InvalidJson),
        }
    }
}
