//! Bounded pure-Rust JSON parser for `SrxShaderPack` (`EnvelopeV1`) metadata.

use std::collections::BTreeSet;

use crate::sanitize::is_unsafe_ui_char;

use super::{
    MAX_ENVELOPE_JSON_BYTES, MAX_ENVELOPE_JSON_DEPTH, ShaderCostReceipt, ShaderPackError,
    ShaderPackManifestView, ShaderProfileTier, ShaderTargetKind, validate_shader_pack_manifest,
};

fn is_unsafe_metadata_char(c: char) -> bool {
    is_unsafe_ui_char(c) || c == '\u{202F}'
}

fn is_unsafe_payload_char(c: char) -> bool {
    if matches!(c, '\n' | '\r' | '\t') {
        return false;
    }
    is_unsafe_ui_char(c) || c == '\u{202F}'
}

fn decoded_base64_len(encoded: &str) -> Result<usize, ShaderPackError> {
    let mut non_ws: Vec<u8> = Vec::with_capacity(encoded.len());
    for b in encoded.bytes() {
        if matches!(b, b' ' | b'\t' | b'\r' | b'\n') {
            continue;
        }
        non_ws.push(b);
    }
    if non_ws.is_empty() {
        return Ok(0);
    }
    if !non_ws.len().is_multiple_of(4) {
        return Err(ShaderPackError::InvalidJson(
            "invalid base64 payload length",
        ));
    }
    let padding = match non_ws.as_slice() {
        [.., b'=', b'='] => 2usize,
        [.., b'='] => 1usize,
        _ => 0usize,
    };
    let data_len = non_ws.len() - padding;
    if !non_ws[..data_len]
        .iter()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/'))
    {
        return Err(ShaderPackError::InvalidJson("invalid base64 character"));
    }
    Ok((non_ws.len() / 4) * 3 - padding)
}

/// Parses and validates a canonical `sn-shader` `EnvelopeV1` JSON document.
pub fn parse_envelope_v1_metadata(json: &str) -> Result<ShaderPackManifestView, ShaderPackError> {
    if json.len() > MAX_ENVELOPE_JSON_BYTES {
        return Err(ShaderPackError::EnvelopeTooLarge {
            len: json.len(),
            max: MAX_ENVELOPE_JSON_BYTES,
        });
    }
    let mut parser = EnvelopeJsonParser::new(json);
    parser.skip_ws();
    let root = parser.parse_root_object()?;
    parser.skip_ws();
    if !parser.is_eof() {
        return Err(ShaderPackError::TrailingGarbage);
    }
    let view = root.into_manifest_view()?;
    validate_shader_pack_manifest(&view)?;
    Ok(view)
}

#[derive(Default)]
struct RawCostFields {
    source_bytes: Option<u32>,
    weighted_ir_ops: Option<u32>,
    texture_samples: Option<u32>,
    uniform_bytes: Option<u32>,
    local_bytes: Option<u32>,
    payload_bytes: Option<u32>,
    max_loop_trip: Option<u32>,
}

impl RawCostFields {
    fn set_field(slot: &mut Option<u32>, value: u32) -> Result<(), ShaderPackError> {
        if slot.is_some() {
            return Err(ShaderPackError::DuplicateKey);
        }
        *slot = Some(value);
        Ok(())
    }

    fn is_cost_key(key: &str) -> bool {
        matches!(
            key,
            "source_bytes"
                | "weighted_ir_ops"
                | "texture_samples"
                | "uniform_bytes"
                | "local_bytes"
                | "payload_bytes"
                | "max_loop_trip"
        )
    }

    fn apply_key(
        &mut self,
        key: &str,
        parser: &mut EnvelopeJsonParser<'_>,
    ) -> Result<bool, ShaderPackError> {
        let (slot, field): (&mut Option<u32>, &'static str) = match key {
            "source_bytes" => (&mut self.source_bytes, "source_bytes"),
            "weighted_ir_ops" => (&mut self.weighted_ir_ops, "weighted_ir_ops"),
            "texture_samples" => (&mut self.texture_samples, "texture_samples"),
            "uniform_bytes" => (&mut self.uniform_bytes, "uniform_bytes"),
            "local_bytes" => (&mut self.local_bytes, "local_bytes"),
            "payload_bytes" => (&mut self.payload_bytes, "payload_bytes"),
            "max_loop_trip" => (&mut self.max_loop_trip, "max_loop_trip"),
            _ => return Ok(false),
        };
        let value = parser.parse_u32_field(field)?;
        Self::set_field(slot, value)?;
        Ok(true)
    }

    fn into_receipt(
        self,
        derived_payload_bytes: Option<u32>,
    ) -> Result<ShaderCostReceipt, ShaderPackError> {
        let payload_bytes = match (self.payload_bytes, derived_payload_bytes) {
            (Some(declared), Some(derived)) => {
                if declared != derived {
                    return Err(ShaderPackError::InvalidJson(
                        "cost_receipt.payload_bytes does not match payload length",
                    ));
                }
                declared
            }
            (Some(declared), None) => declared,
            (None, Some(derived)) => derived,
            (None, None) => return Err(ShaderPackError::MissingField("payload_bytes")),
        };
        Ok(ShaderCostReceipt {
            source_bytes: self
                .source_bytes
                .ok_or(ShaderPackError::MissingField("source_bytes"))?,
            weighted_ir_ops: self
                .weighted_ir_ops
                .ok_or(ShaderPackError::MissingField("weighted_ir_ops"))?,
            texture_samples: self
                .texture_samples
                .ok_or(ShaderPackError::MissingField("texture_samples"))?,
            uniform_bytes: self
                .uniform_bytes
                .ok_or(ShaderPackError::MissingField("uniform_bytes"))?,
            local_bytes: self
                .local_bytes
                .ok_or(ShaderPackError::MissingField("local_bytes"))?,
            payload_bytes,
            max_loop_trip: self
                .max_loop_trip
                .ok_or(ShaderPackError::MissingField("max_loop_trip"))?,
        })
    }
}

#[derive(Default)]
struct RawManifestFields {
    schema_ver: Option<u32>,
    profile_tier: Option<ShaderProfileTier>,
    target_kind: Option<ShaderTargetKind>,
    no_fast_math: Option<bool>,
    source_blake3: Option<String>,
    payload_blake3: Option<String>,
    payload_utf8_len: Option<u32>,
    payload_b64_len: Option<u32>,
    cost_receipt_seen: bool,
    cost: RawCostFields,
}

impl RawManifestFields {
    fn into_manifest_view(self) -> Result<ShaderPackManifestView, ShaderPackError> {
        if !self.cost_receipt_seen {
            return Err(ShaderPackError::MissingField("cost_receipt"));
        }
        let derived_payload_bytes = match (self.payload_utf8_len, self.payload_b64_len) {
            (Some(_), Some(_)) => {
                return Err(ShaderPackError::InvalidJson(
                    "cannot specify both payload_utf8 and payload_b64",
                ));
            }
            (Some(len), None) | (None, Some(len)) => Some(len),
            (None, None) => None,
        };
        Ok(ShaderPackManifestView {
            schema_ver: self
                .schema_ver
                .ok_or(ShaderPackError::MissingField("schema_ver"))?,
            profile_tier: self
                .profile_tier
                .ok_or(ShaderPackError::MissingField("profile_tier"))?,
            target_kind: self
                .target_kind
                .ok_or(ShaderPackError::MissingField("target"))?,
            no_fast_math: self
                .no_fast_math
                .ok_or(ShaderPackError::MissingField("no_fast_math"))?,
            source_blake3: self
                .source_blake3
                .ok_or(ShaderPackError::MissingField("source_blake3"))?,
            payload_blake3: self
                .payload_blake3
                .ok_or(ShaderPackError::MissingField("payload_blake3"))?,
            cost: self.cost.into_receipt(derived_payload_bytes)?,
        })
    }
}

fn parse_profile_tier(raw: &str) -> Result<ShaderProfileTier, ShaderPackError> {
    match raw {
        "Layer0BgV1" | "layer0_bg_v1" => Ok(ShaderProfileTier::Layer0BgV1),
        "BuiltinPostFxV1" | "builtin_post_fx_v1" => Ok(ShaderProfileTier::BuiltinPostFxV1),
        _ => Err(ShaderPackError::InvalidProfileTier),
    }
}

fn parse_target_kind(raw: &str) -> Result<ShaderTargetKind, ShaderPackError> {
    match raw {
        "wgsl" => Ok(ShaderTargetKind::Wgsl),
        "msl" => Ok(ShaderTargetKind::Msl),
        "hlsl" => Ok(ShaderTargetKind::HlslSm5),
        "spv" => Ok(ShaderTargetKind::Spirv),
        _ => Err(ShaderPackError::InvalidTargetKind),
    }
}

struct EnvelopeJsonParser<'a> {
    src: &'a str,
    bytes: &'a [u8],
    pos: usize,
    depth: usize,
}

impl<'a> EnvelopeJsonParser<'a> {
    fn new(src: &'a str) -> Self {
        Self {
            src,
            bytes: src.as_bytes(),
            pos: 0,
            depth: 0,
        }
    }

    fn is_eof(&self) -> bool {
        self.pos >= self.bytes.len()
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn skip_ws(&mut self) {
        while let Some(b) = self.peek() {
            if matches!(b, b' ' | b'\t' | b'\n' | b'\r') {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn expect_byte(&mut self, expected: u8, err: &'static str) -> Result<(), ShaderPackError> {
        if self.peek() == Some(expected) {
            self.pos += 1;
            Ok(())
        } else {
            Err(ShaderPackError::InvalidJson(err))
        }
    }

    fn enter_container(&mut self) -> Result<(), ShaderPackError> {
        self.depth += 1;
        if self.depth > MAX_ENVELOPE_JSON_DEPTH {
            return Err(ShaderPackError::NestingDepthExceeded {
                max: MAX_ENVELOPE_JSON_DEPTH,
            });
        }
        Ok(())
    }

    fn leave_container(&mut self) {
        self.depth = self.depth.saturating_sub(1);
    }

    fn parse_object<F>(
        &mut self,
        expected_err: &'static str,
        mut on_kv: F,
    ) -> Result<(), ShaderPackError>
    where
        F: FnMut(&mut Self, &str) -> Result<(), ShaderPackError>,
    {
        self.expect_byte(b'{', expected_err)?;
        self.enter_container()?;
        let mut seen = BTreeSet::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            self.leave_container();
            return Ok(());
        }
        loop {
            self.skip_ws();
            let key = self.parse_string(false)?;
            if !seen.insert(key.clone()) {
                return Err(ShaderPackError::DuplicateKey);
            }
            self.skip_ws();
            self.expect_byte(b':', "expected colon after object key")?;
            self.skip_ws();
            on_kv(self, key.as_str())?;
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    break;
                }
                _ => return Err(ShaderPackError::InvalidJson("expected ',' or '}'")),
            }
        }
        self.leave_container();
        Ok(())
    }

    fn parse_root_object(&mut self) -> Result<RawManifestFields, ShaderPackError> {
        let mut fields = RawManifestFields::default();
        self.parse_object("expected root object", |p, key| match key {
            "schema_ver" => {
                fields.schema_ver = Some(p.parse_u32_field("schema_ver")?);
                Ok(())
            }
            "profile_tier" => {
                let s = p.parse_string_field("profile_tier", false)?;
                fields.profile_tier = Some(parse_profile_tier(&s)?);
                Ok(())
            }
            "target" => {
                let s = p.parse_string_field("target", false)?;
                fields.target_kind = Some(parse_target_kind(&s)?);
                Ok(())
            }
            "no_fast_math" => {
                fields.no_fast_math = Some(p.parse_bool_field("no_fast_math")?);
                Ok(())
            }
            "source_blake3" => {
                fields.source_blake3 = Some(p.parse_string_field("source_blake3", false)?);
                Ok(())
            }
            "payload_blake3" => {
                fields.payload_blake3 = Some(p.parse_string_field("payload_blake3", false)?);
                Ok(())
            }
            "payload_utf8" => {
                let s = p.parse_string_field("payload_utf8", true)?;
                let len = u32::try_from(s.len())
                    .map_err(|_| ShaderPackError::IntegerOverflow("payload_utf8"))?;
                fields.payload_utf8_len = Some(len);
                Ok(())
            }
            "payload_b64" => {
                let s = p.parse_string_field("payload_b64", true)?;
                let decoded = decoded_base64_len(&s)?;
                let len = u32::try_from(decoded)
                    .map_err(|_| ShaderPackError::IntegerOverflow("payload_b64"))?;
                fields.payload_b64_len = Some(len);
                Ok(())
            }
            "cost_receipt" => {
                fields.cost_receipt_seen = true;
                p.parse_cost_object(&mut fields.cost)
            }
            other if RawCostFields::is_cost_key(other) => Err(ShaderPackError::InvalidJson(
                "cost fields must be nested inside cost_receipt",
            )),
            _ => p.skip_value(),
        })?;
        Ok(fields)
    }

    fn parse_cost_object(&mut self, cost: &mut RawCostFields) -> Result<(), ShaderPackError> {
        if self.peek() != Some(b'{') {
            return Err(ShaderPackError::InvalidFieldType("cost_receipt"));
        }
        self.parse_object("expected cost_receipt object", |p, key| {
            if !cost.apply_key(key, p)? {
                p.skip_value()?;
            }
            Ok(())
        })
    }

    fn parse_string_field(
        &mut self,
        field: &'static str,
        allow_multiline_ws: bool,
    ) -> Result<String, ShaderPackError> {
        if self.peek() != Some(b'"') {
            return Err(ShaderPackError::InvalidFieldType(field));
        }
        self.parse_string(allow_multiline_ws)
    }

    fn parse_bool_field(&mut self, field: &'static str) -> Result<bool, ShaderPackError> {
        if self.src[self.pos..].starts_with("true") {
            self.pos += 4;
            Ok(true)
        } else if self.src[self.pos..].starts_with("false") {
            self.pos += 5;
            Ok(false)
        } else {
            Err(ShaderPackError::InvalidFieldType(field))
        }
    }

    fn parse_u32_field(&mut self, field: &'static str) -> Result<u32, ShaderPackError> {
        let Some(first) = self.peek() else {
            return Err(ShaderPackError::InvalidFieldType(field));
        };
        if !first.is_ascii_digit() && first != b'-' {
            return Err(ShaderPackError::InvalidFieldType(field));
        }
        let raw = self.scan_number()?;
        if raw.starts_with('-') || raw.contains(['.', 'e', 'E']) {
            return Err(ShaderPackError::InvalidFieldType(field));
        }
        raw.parse::<u32>()
            .map_err(|_| ShaderPackError::IntegerOverflow(field))
    }

    fn parse_string(&mut self, allow_multiline_ws: bool) -> Result<String, ShaderPackError> {
        self.expect_byte(b'"', "expected string quote")?;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            match b {
                b'"' => {
                    self.pos += 1;
                    return Ok(out);
                }
                b'\\' => {
                    self.pos += 1;
                    let ch = self.parse_escape()?;
                    let unsafe_ch = if allow_multiline_ws {
                        is_unsafe_payload_char(ch)
                    } else {
                        is_unsafe_metadata_char(ch)
                    };
                    if unsafe_ch {
                        return Err(ShaderPackError::UnsafeUnicode);
                    }
                    out.push(ch);
                }
                0x00..=0x1F | 0x7F => return Err(ShaderPackError::UnsafeUnicode),
                0x20..=0x7E => {
                    out.push(b as char);
                    self.pos += 1;
                }
                _ => {
                    let ch = self.src[self.pos..]
                        .chars()
                        .next()
                        .ok_or(ShaderPackError::InvalidJson("truncated UTF-8"))?;
                    let unsafe_ch = if allow_multiline_ws {
                        is_unsafe_payload_char(ch)
                    } else {
                        is_unsafe_metadata_char(ch)
                    };
                    if unsafe_ch {
                        return Err(ShaderPackError::UnsafeUnicode);
                    }
                    out.push(ch);
                    self.pos += ch.len_utf8();
                }
            }
        }
        Err(ShaderPackError::InvalidJson("unterminated string"))
    }

    fn parse_escape(&mut self) -> Result<char, ShaderPackError> {
        let Some(esc) = self.peek() else {
            return Err(ShaderPackError::InvalidEscape);
        };
        self.pos += 1;
        match esc {
            b'"' => Ok('"'),
            b'\\' => Ok('\\'),
            b'/' => Ok('/'),
            b'b' => Ok('\u{0008}'),
            b'f' => Ok('\u{000C}'),
            b'n' => Ok('\n'),
            b'r' => Ok('\r'),
            b't' => Ok('\t'),
            b'u' => self.parse_unicode_escape(),
            _ => Err(ShaderPackError::InvalidEscape),
        }
    }

    fn parse_unicode_escape(&mut self) -> Result<char, ShaderPackError> {
        let first = self.parse_hex4()?;
        if (0xD800..=0xDBFF).contains(&first) {
            if self.bytes.get(self.pos) != Some(&b'\\')
                || self.bytes.get(self.pos + 1) != Some(&b'u')
            {
                return Err(ShaderPackError::InvalidEscape);
            }
            self.pos += 2;
            let second = self.parse_hex4()?;
            if !(0xDC00..=0xDFFF).contains(&second) {
                return Err(ShaderPackError::InvalidEscape);
            }
            let high = u32::from(first - 0xD800);
            let low = u32::from(second - 0xDC00);
            let scalar = 0x10000 + ((high << 10) | low);
            char::from_u32(scalar).ok_or(ShaderPackError::InvalidEscape)
        } else if (0xDC00..=0xDFFF).contains(&first) {
            Err(ShaderPackError::InvalidEscape)
        } else {
            char::from_u32(u32::from(first)).ok_or(ShaderPackError::InvalidEscape)
        }
    }

    fn parse_hex4(&mut self) -> Result<u16, ShaderPackError> {
        let end = self
            .pos
            .checked_add(4)
            .ok_or(ShaderPackError::InvalidEscape)?;
        let slice = self
            .src
            .get(self.pos..end)
            .ok_or(ShaderPackError::InvalidEscape)?;
        if !slice.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(ShaderPackError::InvalidEscape);
        }
        self.pos = end;
        u16::from_str_radix(slice, 16).map_err(|_| ShaderPackError::InvalidEscape)
    }

    fn scan_number(&mut self) -> Result<&'a str, ShaderPackError> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        match self.peek() {
            Some(b'0') => self.pos += 1,
            Some(b'1'..=b'9') => {
                self.pos += 1;
                while matches!(self.peek(), Some(b'0'..=b'9')) {
                    self.pos += 1;
                }
            }
            _ => return Err(ShaderPackError::InvalidJson("expected digit in number")),
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(ShaderPackError::InvalidJson("expected fraction digit"));
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(ShaderPackError::InvalidJson("expected exponent digit"));
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        let raw = &self.src[start..self.pos];
        let parsed = raw
            .parse::<f64>()
            .map_err(|_| ShaderPackError::NonFiniteNumber)?;
        if !parsed.is_finite() {
            return Err(ShaderPackError::NonFiniteNumber);
        }
        Ok(raw)
    }

    fn skip_value(&mut self) -> Result<(), ShaderPackError> {
        match self.peek() {
            Some(b'"') => {
                let _ = self.parse_string(false)?;
                Ok(())
            }
            Some(b'{') => self.parse_object("expected object", |p, _| p.skip_value()),
            Some(b'[') => self.skip_array(),
            Some(b't') => self.expect_keyword("true"),
            Some(b'f') => self.expect_keyword("false"),
            Some(b'n') => self.expect_keyword("null"),
            Some(b'-' | b'0'..=b'9') => {
                let _ = self.scan_number()?;
                Ok(())
            }
            Some(b'N' | b'I') => Err(ShaderPackError::NonFiniteNumber),
            _ => Err(ShaderPackError::InvalidJson("unexpected JSON token")),
        }
    }

    fn expect_keyword(&mut self, kw: &str) -> Result<(), ShaderPackError> {
        if self.src[self.pos..].starts_with(kw) {
            self.pos += kw.len();
            Ok(())
        } else {
            Err(ShaderPackError::InvalidJson("invalid keyword token"))
        }
    }

    fn skip_array(&mut self) -> Result<(), ShaderPackError> {
        self.pos += 1;
        self.enter_container()?;
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            self.leave_container();
            return Ok(());
        }
        loop {
            self.skip_ws();
            self.skip_value()?;
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    break;
                }
                _ => return Err(ShaderPackError::InvalidJson("expected ',' or ']'")),
            }
        }
        self.leave_container();
        Ok(())
    }
}
