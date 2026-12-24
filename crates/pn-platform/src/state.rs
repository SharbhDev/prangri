//! Logical `ui-state.v1.json` store with schema validation and `.bak` rotation (`VER-SURF-29`).

use core::fmt;
use std::fs::{self, OpenOptions};
use std::io::{self, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use pn_sbc::WorkspaceKind;

const MAX_UI_STATE_BYTES: usize = 1024 * 1024;

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[cfg(target_os = "linux")]
const UNIX_O_NOFOLLOW: i32 = 0x20000;
#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const UNIX_O_NOFOLLOW: i32 = 0x0100;
#[cfg(all(
    unix,
    not(any(
        target_os = "linux",
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))
))]
const UNIX_O_NOFOLLOW: i32 = 0;

#[cfg(target_os = "linux")]
const UNIX_O_NONBLOCK: i32 = 0x800;
#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const UNIX_O_NONBLOCK: i32 = 0x0004;
#[cfg(all(
    unix,
    not(any(
        target_os = "linux",
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))
))]
const UNIX_O_NONBLOCK: i32 = 0;

fn check_regular_target_or_missing(path: &Path) -> Result<(), io::Error> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if meta.file_type().is_symlink() || !meta.file_type().is_file() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!(
                        "refusing to access symlink or non-regular path {}",
                        path.display()
                    ),
                ));
            }
            Ok(())
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(err),
    }
}

fn check_parent_dir_not_symlink(path: &Path) -> Result<(), io::Error> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        let meta = fs::symlink_metadata(parent)?;
        if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "refusing to write under symlink or non-directory parent {}",
                    parent.display()
                ),
            ));
        }
    }
    Ok(())
}

fn read_regular_file_capped_nofollow(path: &Path, max_bytes: usize) -> Result<Vec<u8>, io::Error> {
    let pre = fs::symlink_metadata(path)?;
    if pre.file_type().is_symlink() || !pre.file_type().is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "refusing to read symlink or non-regular ui-state path {}",
                path.display()
            ),
        ));
    }
    if pre.len() > max_bytes as u64 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "ui-state file {} exceeds {max_bytes} byte cap ({} bytes)",
                path.display(),
                pre.len()
            ),
        ));
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        opts.custom_flags(UNIX_O_NOFOLLOW | UNIX_O_NONBLOCK);
    }
    let file = opts.open(path)?;
    let post = file.metadata()?;
    if !post.file_type().is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "opened ui-state descriptor {} is not regular",
                path.display()
            ),
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        if pre.dev() != post.dev() || pre.ino() != post.ino() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("ui-state path {} changed while opening", path.display()),
            ));
        }
    }
    if post.len() > max_bytes as u64 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "ui-state file {} exceeds {max_bytes} byte cap ({} bytes)",
                path.display(),
                post.len()
            ),
        ));
    }
    let cap = (max_bytes as u64).saturating_add(1);
    let mut buf = Vec::with_capacity((post.len() as usize).min(max_bytes));
    file.take(cap).read_to_end(&mut buf)?;
    if buf.len() > max_bytes {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "ui-state file {} exceeded {max_bytes} byte cap while reading",
                path.display()
            ),
        ));
    }
    Ok(buf)
}

/// Current supported `ui-state.v1.json` schema version.
pub const UI_STATE_SCHEMA_VERSION: u32 = 1;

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
                p.skip_value()?;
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
        let bytes = match read_regular_file_capped_nofollow(path, MAX_UI_STATE_BYTES) {
            Ok(b) => b,
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                return Ok((UiStateRecord::default(), false));
            }
            Err(err) => return Err(err),
        };
        let raw = String::from_utf8(bytes)
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;

        match decode_ui_state_json(&raw) {
            Ok(rec) => Ok((rec, false)),
            Err(_) => {
                check_parent_dir_not_symlink(path)?;
                let bak = sibling_with_suffix(path, ".bak");
                check_regular_target_or_missing(&bak)?;
                check_regular_target_or_missing(path)?;
                fs::rename(path, bak)?;
                Ok((UiStateRecord::default(), true))
            }
        }
    }

    /// Persists `state` atomically via a unique temporary sibling file and rename.
    pub fn save_atomic(path: &Path, state: &UiStateRecord) -> Result<(), io::Error> {
        check_parent_dir_not_symlink(path)?;
        check_regular_target_or_missing(path)?;
        let encoded = encode_ui_state_json(state);
        let pid = std::process::id();
        let mut opened = None;
        for _ in 0..64u32 {
            let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
            let tmp = sibling_with_suffix(path, &format!(".tmp.{pid}.{seq}"));
            let mut opts = OpenOptions::new();
            opts.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt as _;
                opts.mode(0o600)
                    .custom_flags(UNIX_O_NOFOLLOW | UNIX_O_NONBLOCK);
            }
            match opts.open(&tmp) {
                Ok(file) => {
                    opened = Some((tmp, file));
                    break;
                }
                Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(err) => return Err(err),
            }
        }
        let Some((tmp, mut file)) = opened else {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                format!("failed allocating unique temp file for {}", path.display()),
            ));
        };
        let write_res = (|| -> Result<(), io::Error> {
            let meta = file.metadata()?;
            if !meta.file_type().is_file() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("temp file {} is not regular", tmp.display()),
                ));
            }
            file.write_all(encoded.as_bytes())?;
            file.sync_all()
        })();
        drop(file);
        if let Err(err) = write_res {
            let _ = fs::remove_file(&tmp);
            return Err(err);
        }
        if let Err(err) = check_regular_target_or_missing(path) {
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
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    const fn new(src: &'a str) -> Self {
        Self {
            bytes: src.as_bytes(),
            pos: 0,
        }
    }

    fn peek_byte(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn next_byte(&mut self) -> Option<u8> {
        let b = self.bytes.get(self.pos).copied()?;
        self.pos += 1;
        Some(b)
    }

    fn skip_ws(&mut self) {
        while matches!(self.peek_byte(), Some(b' ' | b'\n' | b'\r' | b'\t')) {
            self.pos += 1;
        }
    }

    fn expect_byte(&mut self, expected: u8) -> Result<(), StateDecodeError> {
        if self.next_byte() == Some(expected) {
            Ok(())
        } else {
            Err(StateDecodeError::InvalidJson)
        }
    }

    fn parse_string(&mut self) -> Result<String, StateDecodeError> {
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

    fn parse_bool(&mut self, field: &'static str) -> Result<bool, StateDecodeError> {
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

    fn parse_u32(&mut self, field: &'static str) -> Result<u32, StateDecodeError> {
        let tok = self.parse_number_token()?;
        tok.parse::<u32>()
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

    fn skip_value(&mut self) -> Result<(), StateDecodeError> {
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
                    self.skip_value()?;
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
                    self.skip_value()?;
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
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "pn-platform-state-{tag}-{}-{nanos}-{seq}",
            std::process::id()
        ))
    }

    #[test]
    fn load_rejects_oversized_state_file() -> Result<(), io::Error> {
        let dir = unique_temp_dir("oversized");
        fs::create_dir_all(&dir)?;
        let path = dir.join("ui-state.v1.json");
        fs::write(&path, vec![b' '; MAX_UI_STATE_BYTES + 1])?;
        let err = UiStateStore::load_or_rotate(&path);
        assert!(err.is_err());
        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlink_state_and_symlink_backup() -> Result<(), io::Error> {
        use std::os::unix::fs::symlink;

        let dir = unique_temp_dir("symlink");
        fs::create_dir_all(&dir)?;
        let victim = dir.join("victim.txt");
        fs::write(&victim, "keep")?;
        let state_link = dir.join("ui-state.v1.json");
        symlink(&victim, &state_link)?;
        assert!(UiStateStore::load_or_rotate(&state_link).is_err());
        assert!(UiStateStore::save_atomic(&state_link, &UiStateRecord::default()).is_err());
        assert_eq!(fs::read_to_string(&victim)?, "keep");

        let _ = fs::remove_file(&state_link);
        fs::write(&state_link, "{corrupt")?;
        let bak_link = sibling_with_suffix(&state_link, ".bak");
        symlink(&victim, &bak_link)?;
        assert!(UiStateStore::load_or_rotate(&state_link).is_err());
        assert_eq!(fs::read_to_string(&victim)?, "keep");
        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }
}
