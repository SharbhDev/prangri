//! Legacy URL, RFC 8259, JSON-LD, and script policy checks.

use super::*;

pub(super) fn check_legacy_sharbhdev_urls(rel: &str, content: &str) -> Result<(), SiteError> {
    let lower = content.to_ascii_lowercase();
    if lower.contains("sharbhdev.github.io") {
        return Err(SiteError::SecurityViolation(format!(
            "{rel}: legacy host 'sharbhdev.github.io' detected; use 'tantrh.github.io'."
        )));
    }
    if rel.starts_with("docs/adr/") || rel.starts_with("docs/design/gui/") {
        return Ok(());
    }
    if rel == "llms-full.txt" {
        for section in content.split("\n<!-- source: ") {
            if section.starts_with("adr/") || section.starts_with("design/gui.md") {
                continue;
            }
            if section
                .to_ascii_lowercase()
                .contains("github.com/sharbhdev")
            {
                return Err(SiteError::SecurityViolation(format!(
                    "{rel}: legacy org URL 'github.com/sharbhdev' detected outside historical ADR sections."
                )));
            }
        }
        return Ok(());
    }
    if lower.contains("github.com/sharbhdev") {
        return Err(SiteError::SecurityViolation(format!(
            "{rel}: legacy org URL 'github.com/sharbhdev' detected; use 'github.com/Tantrh'."
        )));
    }
    Ok(())
}

/// Zero-dependency strict RFC 8259 JSON syntax validator (depth-bounded).
pub(super) fn validate_json_rfc8259(input: &str) -> bool {
    struct Parser<'a> {
        bytes: &'a [u8],
        pos: usize,
        depth: usize,
    }
    impl<'a> Parser<'a> {
        fn skip_ws(&mut self) {
            while let Some(&b) = self.bytes.get(self.pos) {
                if matches!(b, b' ' | b'\t' | b'\r' | b'\n') {
                    self.pos += 1;
                } else {
                    break;
                }
            }
        }
        fn parse_value(&mut self) -> bool {
            self.skip_ws();
            if self.depth > 32 {
                return false;
            }
            match self.bytes.get(self.pos) {
                Some(b'{') => self.parse_object(),
                Some(b'[') => self.parse_array(),
                Some(b'"') => self.parse_string(),
                Some(b't') => self.expect(b"true"),
                Some(b'f') => self.expect(b"false"),
                Some(b'n') => self.expect(b"null"),
                Some(b'-' | b'0'..=b'9') => self.parse_number(),
                _ => false,
            }
        }
        fn expect(&mut self, lit: &[u8]) -> bool {
            if self.bytes.get(self.pos..self.pos + lit.len()) == Some(lit) {
                self.pos += lit.len();
                true
            } else {
                false
            }
        }
        fn parse_string(&mut self) -> bool {
            if self.bytes.get(self.pos) != Some(&b'"') {
                return false;
            }
            self.pos += 1;
            while let Some(&b) = self.bytes.get(self.pos) {
                self.pos += 1;
                match b {
                    b'"' => return true,
                    b'\\' => {
                        let Some(&esc) = self.bytes.get(self.pos) else {
                            return false;
                        };
                        self.pos += 1;
                        if esc == b'u' {
                            let Some(hex) = self.bytes.get(self.pos..self.pos + 4) else {
                                return false;
                            };
                            if !hex.iter().all(u8::is_ascii_hexdigit) {
                                return false;
                            }
                            self.pos += 4;
                        } else if !matches!(
                            esc,
                            b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't'
                        ) {
                            return false;
                        }
                    }
                    0x00..=0x1f => return false,
                    _ => {}
                }
            }
            false
        }
        fn parse_number(&mut self) -> bool {
            if self.bytes.get(self.pos) == Some(&b'-') {
                self.pos += 1;
            }
            match self.bytes.get(self.pos) {
                Some(b'0') => self.pos += 1,
                Some(b'1'..=b'9') => {
                    self.pos += 1;
                    while matches!(self.bytes.get(self.pos), Some(b'0'..=b'9')) {
                        self.pos += 1;
                    }
                }
                _ => return false,
            }
            if self.bytes.get(self.pos) == Some(&b'.') {
                self.pos += 1;
                if !matches!(self.bytes.get(self.pos), Some(b'0'..=b'9')) {
                    return false;
                }
                while matches!(self.bytes.get(self.pos), Some(b'0'..=b'9')) {
                    self.pos += 1;
                }
            }
            if matches!(self.bytes.get(self.pos), Some(b'e' | b'E')) {
                self.pos += 1;
                if matches!(self.bytes.get(self.pos), Some(b'+' | b'-')) {
                    self.pos += 1;
                }
                if !matches!(self.bytes.get(self.pos), Some(b'0'..=b'9')) {
                    return false;
                }
                while matches!(self.bytes.get(self.pos), Some(b'0'..=b'9')) {
                    self.pos += 1;
                }
            }
            true
        }
        fn parse_array(&mut self) -> bool {
            self.pos += 1;
            self.depth += 1;
            self.skip_ws();
            if self.bytes.get(self.pos) == Some(&b']') {
                self.pos += 1;
                self.depth -= 1;
                return true;
            }
            loop {
                if !self.parse_value() {
                    return false;
                }
                self.skip_ws();
                match self.bytes.get(self.pos) {
                    Some(b',') => self.pos += 1,
                    Some(b']') => {
                        self.pos += 1;
                        self.depth -= 1;
                        return true;
                    }
                    _ => return false,
                }
            }
        }
        fn parse_object(&mut self) -> bool {
            self.pos += 1;
            self.depth += 1;
            self.skip_ws();
            if self.bytes.get(self.pos) == Some(&b'}') {
                self.pos += 1;
                self.depth -= 1;
                return true;
            }
            loop {
                self.skip_ws();
                if !self.parse_string() {
                    return false;
                }
                self.skip_ws();
                if self.bytes.get(self.pos) != Some(&b':') {
                    return false;
                }
                self.pos += 1;
                if !self.parse_value() {
                    return false;
                }
                self.skip_ws();
                match self.bytes.get(self.pos) {
                    Some(b',') => self.pos += 1,
                    Some(b'}') => {
                        self.pos += 1;
                        self.depth -= 1;
                        return true;
                    }
                    _ => return false,
                }
            }
        }
    }
    let mut p = Parser {
        bytes: input.as_bytes(),
        pos: 0,
        depth: 0,
    };
    p.skip_ws();
    if p.bytes.get(p.pos) != Some(&b'{') {
        return false;
    }
    if !p.parse_object() {
        return false;
    }
    p.skip_ws();
    p.pos == p.bytes.len()
}

/// Validates and strips inert `<script type="application/ld+json">` blocks strictly inside `<head>`.
pub fn strip_and_verify_json_ld(path: &Path, html: &str) -> Result<String, SiteError> {
    const OPEN: &str = "<script type=\"application/ld+json\">";
    const CLOSE: &str = "</script>";
    let lower = html.to_ascii_lowercase();
    let head_end = lower.find("</head>");
    let mut out = String::with_capacity(html.len());
    let mut offset = 0usize;
    while let Some(rel) = lower[offset..].find(OPEN) {
        let start = offset + rel;
        if let Some(end_idx) = head_end
            && start >= end_idx
        {
            return Err(SiteError::SecurityViolation(format!(
                "{}: application/ld+json block must reside strictly inside <head>.",
                path.display()
            )));
        }
        let body_start = start + OPEN.len();
        let Some(close_rel) = lower[body_start..].find(CLOSE) else {
            return Err(SiteError::SecurityViolation(format!(
                "{}: unclosed application/ld+json <script> tag.",
                path.display()
            )));
        };
        let body = html[body_start..body_start + close_rel].trim();
        let body_low = body.to_ascii_lowercase();
        if body.is_empty()
            || !validate_json_rfc8259(body)
            || body.contains('<')
            || !body.contains("\"@context\"")
            || !body.contains("https://schema.org")
            || body_low.contains("javascript:")
            || body_low.contains("vbscript:")
            || body_low.contains("data:text/html")
        {
            return Err(SiteError::SecurityViolation(format!(
                "{}: invalid application/ld+json payload.",
                path.display()
            )));
        }
        out.push_str(&html[offset..start]);
        offset = body_start + close_rel + CLOSE.len();
    }
    out.push_str(&html[offset..]);
    Ok(out)
}

/// Permit `<script>` on Tier-1 routes strictly when it is an inert `application/ld+json` block.
pub fn verify_tier1_no_executable_scripts(path: &Path, html: &str) -> Result<(), SiteError> {
    let no_ld = strip_and_verify_json_ld(path, html)?;
    if no_ld.to_ascii_lowercase().contains("<script") {
        return Err(SiteError::SecurityViolation(format!(
            "{}: forbidden executable or non-canonical <script> tag detected.",
            path.display()
        )));
    }
    Ok(())
}
