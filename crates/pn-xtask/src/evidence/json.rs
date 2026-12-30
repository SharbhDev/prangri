//! Strict, bounded JSON reader for evidence records.
//!
//! It accepts the subset that the SBC probes emit and rejects everything else fail-closed:
//! non-negative integers only, no duplicate keys, no control characters in strings.

use std::collections::BTreeMap;

const MAX_DEPTH: usize = 8;

pub(super) type Object = BTreeMap<String, Value>;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Value {
    Null,
    Bool(bool),
    Int(u64),
    Str(String),
    Array(Vec<Value>),
    Object(Object),
}

struct Reader<'a> {
    rest: &'a str,
}

impl Reader<'_> {
    fn skip_space(&mut self) {
        self.rest = self.rest.trim_start_matches([' ', '\t', '\r', '\n']);
    }

    fn eat(&mut self, token: &str) -> bool {
        self.skip_space();
        match self.rest.strip_prefix(token) {
            Some(tail) => {
                self.rest = tail;
                true
            }
            None => false,
        }
    }

    fn expect(&mut self, token: &str) -> Result<(), String> {
        if self.eat(token) {
            Ok(())
        } else {
            Err(format!("invalid JSON: expected '{token}'"))
        }
    }

    fn next_char(&mut self) -> Result<char, String> {
        let mut chars = self.rest.chars();
        let c = chars.next().ok_or("invalid JSON: unexpected end")?;
        self.rest = chars.as_str();
        Ok(c)
    }

    fn value(&mut self, depth: usize) -> Result<Value, String> {
        if depth > MAX_DEPTH {
            return Err(format!("invalid JSON: nested deeper than {MAX_DEPTH}"));
        }
        if self.eat("{") {
            return self.object(depth);
        }
        if self.eat("[") {
            return self.array(depth);
        }
        if self.rest.starts_with('"') {
            return self.string().map(Value::Str);
        }
        for (word, value) in [
            ("true", Value::Bool(true)),
            ("false", Value::Bool(false)),
            ("null", Value::Null),
        ] {
            if self.eat(word) {
                return Ok(value);
            }
        }
        self.integer()
    }

    fn integer(&mut self) -> Result<Value, String> {
        let end = self
            .rest
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(self.rest.len());
        let (digits, tail) = self.rest.split_at(end);
        if digits.is_empty() || (digits.len() > 1 && digits.starts_with('0')) {
            return Err("invalid JSON: expected a value or a non-negative integer".to_owned());
        }
        if tail.starts_with(['.', 'e', 'E']) {
            return Err("invalid JSON: only non-negative integers are accepted".to_owned());
        }
        self.rest = tail;
        digits
            .parse()
            .map(Value::Int)
            .map_err(|_| "invalid JSON: integer out of range".to_owned())
    }

    fn string(&mut self) -> Result<String, String> {
        self.expect("\"")?;
        let mut out = String::new();
        loop {
            let mut c = self.next_char()?;
            if c == '"' {
                return Ok(out);
            }
            if c == '\\' {
                c = self.escape()?;
            }
            if c.is_control() {
                return Err("invalid JSON: control character in string".to_owned());
            }
            out.push(c);
        }
    }

    fn escape(&mut self) -> Result<char, String> {
        Ok(match self.next_char()? {
            c @ ('"' | '\\' | '/') => c,
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            'b' => '\u{8}',
            'f' => '\u{c}',
            'u' => {
                let hex = self
                    .rest
                    .get(..4)
                    .filter(|h| h.bytes().all(|b| b.is_ascii_hexdigit()))
                    .ok_or("invalid JSON: bad \\u escape")?;
                let code = u32::from_str_radix(hex, 16).map_err(|e| e.to_string())?;
                self.rest = &self.rest[4..];
                char::from_u32(code).ok_or("invalid JSON: surrogate escape")?
            }
            _ => return Err("invalid JSON: unknown escape".to_owned()),
        })
    }

    fn object(&mut self, depth: usize) -> Result<Value, String> {
        let mut out = Object::new();
        if self.eat("}") {
            return Ok(Value::Object(out));
        }
        loop {
            self.skip_space();
            let key = self.string()?;
            self.expect(":")?;
            let value = self.value(depth + 1)?;
            if out.insert(key.clone(), value).is_some() {
                return Err(format!("invalid JSON: duplicate key '{key}'"));
            }
            if self.eat("}") {
                return Ok(Value::Object(out));
            }
            self.expect(",")?;
        }
    }

    fn array(&mut self, depth: usize) -> Result<Value, String> {
        let mut out = Vec::new();
        if self.eat("]") {
            return Ok(Value::Array(out));
        }
        loop {
            out.push(self.value(depth + 1)?);
            if self.eat("]") {
                return Ok(Value::Array(out));
            }
            self.expect(",")?;
        }
    }
}

pub(super) fn parse(raw: &str) -> Result<Value, String> {
    let mut reader = Reader { rest: raw };
    reader.skip_space();
    let value = reader.value(0)?;
    reader.skip_space();
    if reader.rest.is_empty() {
        Ok(value)
    } else {
        Err("invalid JSON: trailing content".to_owned())
    }
}
