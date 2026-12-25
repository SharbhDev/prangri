//! Logical `ui-state.v1.json` store with schema validation and `.bak` rotation (`VER-SURF-29`).

use core::fmt;
use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use pn_sbc::WorkspaceKind;

/// Current supported `ui-state.v1.json` schema version.
pub const UI_STATE_SCHEMA_VERSION: u32 = 1;
const MAX_UI_STATE_BYTES: u64 = 256 * 1024;
const MAX_JSON_DEPTH: usize = 64;

#[cfg(unix)]
const fn unix_o_nofollow() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios"
    ))]
    {
        0x0100
    }
    #[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
    {
        0o100000
    }
    #[cfg(all(
        target_os = "linux",
        not(any(target_arch = "aarch64", target_arch = "arm"))
    ))]
    {
        0x2_0000
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios",
        target_os = "linux"
    )))]
    {
        0
    }
}

#[cfg(unix)]
const fn unix_o_nonblock() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios"
    ))]
    {
        0x0004
    }
    #[cfg(target_os = "linux")]
    {
        0x0800
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios",
        target_os = "linux"
    )))]
    {
        0
    }
}

fn reject_symlink_or_nonfile(path: &Path) -> Result<(), io::Error> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if meta.file_type().is_symlink() || !meta.file_type().is_file() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "ui-state path must be a regular non-symlink file",
                ));
            }
            Ok(())
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(err),
    }
}

fn read_state_utf8_capped(path: &Path, max_bytes: u64) -> Result<String, io::Error> {
    let meta = fs::symlink_metadata(path)?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "ui-state path must be a regular non-symlink file",
        ));
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(unix_o_nofollow() | unix_o_nonblock());
    }
    let file = opts.open(path)?;
    let fmeta = file.metadata()?;
    if !fmeta.file_type().is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "ui-state path is not a regular file",
        ));
    }
    if fmeta.len() > max_bytes {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("ui-state file exceeds {max_bytes} byte limit"),
        ));
    }
    let mut buf = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut buf)?;
    if (buf.len() as u64) > max_bytes {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("ui-state file exceeds {max_bytes} byte limit"),
        ));
    }
    String::from_utf8(buf).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

/// Logical surface state persisted across UI backend swaps.
#[derive(Clone, Debug, PartialEq)]
pub struct UiStateRecord {
    pub schema_ver: u32,
    pub repo_root_hash: String,
    pub mode: WorkspaceKind,
    pub left_rail_open: bool,
    pub split_ratios: Vec<f32>,
}

impl Default for UiStateRecord {
    fn default() -> Self {
        Self {
            schema_ver: UI_STATE_SCHEMA_VERSION,
            repo_root_hash: String::new(),
            mode: WorkspaceKind::IdeFull,
            left_rail_open: true,
            split_ratios: vec![0.2, 0.5, 0.3],
        }
    }
}

/// Errors returned by [`decode_ui_state_json`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StateDecodeError {
    /// Input is not a valid JSON object matching expected token syntax.
    InvalidJson,
    /// A required field is missing.
    MissingField(&'static str),
    /// `schema_ver` is zero or newer than [`UI_STATE_SCHEMA_VERSION`].
    UnsupportedSchemaVersion(u32),
    /// Field holds an invalid or non-finite value.
    InvalidValue(&'static str),
}

impl fmt::Display for StateDecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidJson => f.write_str("invalid ui-state JSON"),
            Self::MissingField(name) => write!(f, "missing ui-state field {name}"),
            Self::UnsupportedSchemaVersion(ver) => {
                write!(f, "unsupported ui-state schema version {ver}")
            }
            Self::InvalidValue(name) => write!(f, "invalid value for ui-state field {name}"),
        }
    }
}

impl core::error::Error for StateDecodeError {}

/// Encodes [`UiStateRecord`] into canonical zero-dependency JSON.
#[must_use]
pub fn encode_ui_state_json(state: &UiStateRecord) -> String {
    let mode_str = match state.mode {
        WorkspaceKind::ThreadFirst => "thread_first",
        WorkspaceKind::IdeFull => "ide_full",
    };
    let mut ratios = String::new();
    for (idx, r) in state.split_ratios.iter().enumerate() {
        if idx > 0 {
            ratios.push(',');
        }
        let clamped = if r.is_finite() {
            r.clamp(0.05, 0.95)
        } else {
            0.5
        };
        ratios.push_str(&format!("{clamped:.4}"));
    }
    let escaped_hash = escape_json_str(&state.repo_root_hash);
    format!(
        "{{\"schema_ver\":{},\"repo_root_hash\":\"{escaped_hash}\",\"mode\":\"{mode_str}\",\"left_rail_open\":{},\"split_ratios\":[{ratios}]}}",
        state.schema_ver, state.left_rail_open
    )
}

/// Decodes and validates [`UiStateRecord`] from strict JSON without third-party crates.
pub fn decode_ui_state_json(raw: &str) -> Result<UiStateRecord, StateDecodeError> {
    let mut p = JsonParser::new(raw);
    p.skip_ws();
    p.expect_byte(b'{')?;
    p.skip_ws();

    let mut schema_ver: Option<u32> = None;
    let mut repo_root_hash: Option<String> = None;
    let mut mode: Option<WorkspaceKind> = None;
    let mut left_rail_open: Option<bool> = None;
    let mut split_ratios: Option<Vec<f32>> = None;

    if p.peek_byte() == Some(b'}') {
        return Err(StateDecodeError::MissingField("schema_ver"));
    }

    loop {
        p.skip_ws();
        let key = p.parse_string()?;
        p.skip_ws();
        p.expect_byte(b':')?;
        p.skip_ws();

        match key.as_str() {
            "schema_ver" => {
                let n = p.parse_u32("schema_ver")?;
                schema_ver = Some(n);
            }
            "repo_root_hash" => {
                repo_root_hash = Some(p.parse_string()?);
            }
            "mode" => {
                let val = p.parse_string()?;
                let parsed = match val.as_str() {
                    "thread_first" => WorkspaceKind::ThreadFirst,
                    "ide_full" => WorkspaceKind::IdeFull,
                    _ => return Err(StateDecodeError::InvalidValue("mode")),
                };
                mode = Some(parsed);
            }
            "left_rail_open" => {
                left_rail_open = Some(p.parse_bool("left_rail_open")?);
            }
            "split_ratios" => {
                split_ratios = Some(p.parse_f32_array("split_ratios")?);
            }
            _ => {
                p.skip_value(0)?;
            }
        }

        p.skip_ws();
        match p.peek_byte() {
            Some(b',') => {
                let _ = p.next_byte();
            }
            Some(b'}') => {
                let _ = p.next_byte();
                break;
            }
            _ => return Err(StateDecodeError::InvalidJson),
        }
    }

    p.skip_ws();
    if p.peek_byte().is_some() {
        return Err(StateDecodeError::InvalidJson);
    }

    let ver = schema_ver.ok_or(StateDecodeError::MissingField("schema_ver"))?;
    if ver == 0 || ver > UI_STATE_SCHEMA_VERSION {
        return Err(StateDecodeError::UnsupportedSchemaVersion(ver));
    }

    Ok(UiStateRecord {
        schema_ver: ver,
        repo_root_hash: repo_root_hash.ok_or(StateDecodeError::MissingField("repo_root_hash"))?,
        mode: mode.ok_or(StateDecodeError::MissingField("mode"))?,
        left_rail_open: left_rail_open.ok_or(StateDecodeError::MissingField("left_rail_open"))?,
        split_ratios: split_ratios.ok_or(StateDecodeError::MissingField("split_ratios"))?,
    })
}

/// Atomic file store implementing `.bak` rotation on decode failure or schema skew.
pub struct UiStateStore;

impl UiStateStore {
    /// Loads `path`, or rotates corrupt/unsupported files to `<path>.bak` and returns defaults.
    pub fn load_or_rotate(path: &Path) -> Result<(UiStateRecord, bool), io::Error> {
        let raw = match read_state_utf8_capped(path, MAX_UI_STATE_BYTES) {
            Ok(s) => s,
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                return Ok((UiStateRecord::default(), false));
            }
            Err(err) => return Err(err),
        };

        match decode_ui_state_json(&raw) {
            Ok(rec) => Ok((rec, false)),
            Err(_) => {
                let bak = sibling_with_suffix(path, ".bak");
                reject_symlink_or_nonfile(&bak)?;
                fs::rename(path, bak)?;
                Ok((UiStateRecord::default(), true))
            }
        }
    }

    /// Persists `state` atomically via a unique sibling temp file with `O_NOFOLLOW | O_NONBLOCK`.
    pub fn save_atomic(path: &Path, state: &UiStateRecord) -> Result<(), io::Error> {
        static TMP_SEQ: AtomicU64 = AtomicU64::new(0);
        reject_symlink_or_nonfile(path)?;
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let fname = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("ui-state");
        let pid = std::process::id();
        let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp = parent.join(format!(".{fname}.tmp.{pid}.{seq}"));

        let encoded = encode_ui_state_json(state);
        let mut opts = OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.custom_flags(unix_o_nofollow() | unix_o_nonblock());
        }
        let mut file = opts.open(&tmp)?;
        if let Err(err) = file
            .write_all(encoded.as_bytes())
            .and_then(|()| file.sync_all())
        {
            drop(file);
            let _ = fs::remove_file(&tmp);
            return Err(err);
        }
        drop(file);

        if let Err(err) = reject_symlink_or_nonfile(path) {
            let _ = fs::remove_file(&tmp);
            return Err(err);
        }
        if let Err(err) = fs::rename(&tmp, path) {
            let _ = fs::remove_file(&tmp);
            return Err(err);
        }
        Ok(())
    }
}

fn sibling_with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut os = path.as_os_str().to_os_string();
    os.push(suffix);
    PathBuf::from(os)
}

fn escape_json_str(s: &str) -> String {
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

#[cfg(test)]
mod json_escape_tests {
    use super::escape_json_str;

    #[test]
    fn escapes_rfc8259_c0_control_characters() {
        assert_eq!(
            escape_json_str("a\x00b\x08c\x0cd\x1be\nf\rg\th\"\\"),
            r#"a\u0000b\bc\fd\u001be\nf\rg\th\"\\"#
        );
    }
}

pub struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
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

    pub fn parse_string(&mut self) -> Result<String, StateDecodeError> {
        self.expect_byte(b'"')?;
        let mut out = String::new();
        while let Some(b) = self.next_byte() {
            match b {
                b'"' => return Ok(out),
                b'\\' => match self.next_byte() {
                    Some(b'"') => out.push('"'),
                    Some(b'\\') => out.push('\\'),
                    Some(b'/') => out.push('/'),
                    Some(b'n') => out.push('\n'),
                    Some(b'r') => out.push('\r'),
                    Some(b't') => out.push('\t'),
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
                    out.push(ch);
                    self.pos = start + len;
                }
            }
        }
        Err(StateDecodeError::InvalidJson)
    }

    pub fn parse_bool(&mut self, field: &'static str) -> Result<bool, StateDecodeError> {
        let rest = &self.bytes[self.pos..];
        if rest.starts_with(b"true") {
            self.pos += 4;
            Ok(true)
        } else if rest.starts_with(b"false") {
            self.pos += 5;
            Ok(false)
        } else {
            Err(StateDecodeError::InvalidValue(field))
        }
    }

    fn parse_number_token(&mut self) -> Result<&'a str, StateDecodeError> {
        let start = self.pos;
        while matches!(
            self.peek_byte(),
            Some(b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')
        ) {
            self.pos += 1;
        }
        if self.pos == start {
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

    fn parse_f32_array(&mut self, field: &'static str) -> Result<Vec<f32>, StateDecodeError> {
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
            if !val.is_finite() {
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
        if depth >= MAX_JSON_DEPTH {
            return Err(StateDecodeError::InvalidJson);
        }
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
                loop {
                    self.skip_ws();
                    let _ = self.parse_string()?;
                    self.skip_ws();
                    self.expect_byte(b':')?;
                    self.skip_value(depth + 1)?;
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
                    self.skip_value(depth + 1)?;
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
                if self.bytes[self.pos..].starts_with(b"null") {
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

#[cfg(test)]
mod hardening_tests {
    use super::*;

    #[test]
    fn rejects_deeply_nested_unknown_json_and_oversize_state_file() {
        let mut nested = String::from(
            "{\"schema_ver\":1,\"repo_root_hash\":\"abc\",\"mode\":\"ide_full\",\"left_rail_open\":true,\"split_ratios\":[0.5],\"extra\":",
        );
        for _ in 0..80 {
            nested.push('[');
        }
        for _ in 0..80 {
            nested.push(']');
        }
        nested.push('}');
        assert_eq!(
            decode_ui_state_json(&nested),
            Err(StateDecodeError::InvalidJson)
        );

        static SEQ: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "pn-platform-state-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        assert!(fs::create_dir_all(&dir).is_ok());
        let state_path = dir.join("ui-state.v1.json");
        let rec = UiStateRecord::default();
        assert!(UiStateStore::save_atomic(&state_path, &rec).is_ok());
        assert_eq!(
            UiStateStore::load_or_rotate(&state_path).ok(),
            Some((rec, false))
        );

        let big = "a".repeat((MAX_UI_STATE_BYTES as usize) + 32);
        assert!(fs::write(&state_path, big).is_ok());
        assert!(UiStateStore::load_or_rotate(&state_path).is_err());

        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let real = dir.join("real.json");
            assert!(fs::write(&real, "{}").is_ok());
            let link = dir.join("link.json");
            assert!(symlink(&real, &link).is_ok());
            assert!(UiStateStore::load_or_rotate(&link).is_err());
            assert!(UiStateStore::save_atomic(&link, &UiStateRecord::default()).is_err());
        }
        let _ = fs::remove_dir_all(&dir);
    }
}
