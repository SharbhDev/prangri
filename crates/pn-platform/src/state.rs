//! Logical `ui-state.v1.json` store with schema validation and `.bak` rotation (`VER-SURF-29`).

use core::fmt;
use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use pn_sbc::WorkspaceKind;

mod json;

pub use json::JsonParser;
use json::escape_json_str;

/// Current supported `ui-state.v1.json` schema version.
pub const UI_STATE_SCHEMA_VERSION: u32 = 1;
const MAX_UI_STATE_BYTES: u64 = 256 * 1024;
const MAX_JSON_DEPTH: usize = 64;
const MAX_JSON_STRING_BYTES: usize = 64 * 1024;
const MAX_SKIP_NODES: usize = 4_096;
const MAX_UI_STATE_KEYS: usize = 256;
const MAX_SPLIT_RATIOS: usize = 64;
const MAX_REPO_ROOT_HASH_LEN: usize = 256;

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
    #[cfg(all(
        target_os = "linux",
        any(
            target_arch = "aarch64",
            target_arch = "arm",
            target_arch = "powerpc",
            target_arch = "powerpc64"
        )
    ))]
    {
        0o100000
    }
    #[cfg(all(
        target_os = "linux",
        not(any(
            target_arch = "aarch64",
            target_arch = "arm",
            target_arch = "powerpc",
            target_arch = "powerpc64"
        ))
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
    #[cfg(miri)]
    {
        0
    }
    #[cfg(all(
        not(miri),
        any(
            target_os = "macos",
            target_os = "freebsd",
            target_os = "openbsd",
            target_os = "netbsd",
            target_os = "ios"
        )
    ))]
    {
        0x0004
    }
    #[cfg(all(
        not(miri),
        target_os = "linux",
        not(any(
            target_arch = "mips",
            target_arch = "mips64",
            target_arch = "sparc",
            target_arch = "sparc64"
        ))
    ))]
    {
        0x0800
    }
    #[cfg(all(
        not(miri),
        target_os = "linux",
        any(target_arch = "mips", target_arch = "mips64")
    ))]
    {
        0x0080
    }
    #[cfg(all(
        not(miri),
        target_os = "linux",
        any(target_arch = "sparc", target_arch = "sparc64")
    ))]
    {
        0x4000
    }
    #[cfg(all(
        not(miri),
        not(any(
            target_os = "macos",
            target_os = "freebsd",
            target_os = "openbsd",
            target_os = "netbsd",
            target_os = "ios",
            target_os = "linux"
        ))
    ))]
    {
        0
    }
}

fn is_system_root_symlink(path: &Path) -> bool {
    #[cfg(target_os = "macos")]
    {
        matches!(path.to_str(), Some("/var" | "/tmp" | "/etc"))
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = path;
        false
    }
}

fn is_symlink_or_reparse(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt as _;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        meta.file_type().is_symlink()
            || (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0)
    }
    #[cfg(not(windows))]
    {
        meta.file_type().is_symlink()
    }
}

fn reject_symlink_parent(path: &Path) -> Result<(), io::Error> {
    for ancestor in path.ancestors().skip(1) {
        if ancestor.as_os_str().is_empty() || is_system_root_symlink(ancestor) {
            continue;
        }
        match fs::symlink_metadata(ancestor) {
            Ok(meta) => {
                if is_symlink_or_reparse(&meta) || !meta.file_type().is_dir() {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        "ui-state ancestor must be a real non-symlink directory",
                    ));
                }
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => continue,
            Err(err) => return Err(err),
        }
    }
    Ok(())
}

fn reject_symlink_or_nonfile(path: &Path) -> Result<(), io::Error> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if is_symlink_or_reparse(&meta) || !meta.file_type().is_file() {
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

fn read_state_bytes_capped(path: &Path, max_bytes: u64) -> Result<Vec<u8>, io::Error> {
    reject_symlink_parent(path)?;
    let meta = fs::symlink_metadata(path)?;
    if is_symlink_or_reparse(&meta) || !meta.file_type().is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "ui-state path must be a regular non-symlink file",
        ));
    }
    if meta.len() > max_bytes {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("ui-state file exceeds {max_bytes} byte limit"),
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
    if is_symlink_or_reparse(&fmeta) || !fmeta.file_type().is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "ui-state path is not a regular file",
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if fmeta.dev() != meta.dev() || fmeta.ino() != meta.ino() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "ui-state file identity changed between stat and open",
            ));
        }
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
    Ok(buf)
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

fn truncate_utf8(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let mut end = max_bytes;
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

/// Encodes [`UiStateRecord`] into canonical zero-dependency JSON.
#[must_use]
pub fn encode_ui_state_json(state: &UiStateRecord) -> String {
    let mode_str = match state.mode {
        WorkspaceKind::ThreadFirst => "thread_first",
        WorkspaceKind::IdeFull => "ide_full",
    };
    let mut ratios = String::new();
    for (idx, r) in state.split_ratios.iter().take(MAX_SPLIT_RATIOS).enumerate() {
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
    let bounded_hash = truncate_utf8(&state.repo_root_hash, MAX_REPO_ROOT_HASH_LEN);
    let escaped_hash = escape_json_str(bounded_hash);
    format!(
        "{{\"schema_ver\":{},\"repo_root_hash\":\"{escaped_hash}\",\"mode\":\"{mode_str}\",\"left_rail_open\":{},\"split_ratios\":[{ratios}]}}",
        state.schema_ver, state.left_rail_open
    )
}

/// Decodes and validates [`UiStateRecord`] from strict JSON without third-party crates.
pub fn decode_ui_state_json(raw: &str) -> Result<UiStateRecord, StateDecodeError> {
    if raw.len() > MAX_UI_STATE_BYTES as usize {
        return Err(StateDecodeError::InvalidJson);
    }
    let mut p = JsonParser::new(raw);
    p.skip_ws();
    p.expect_byte(b'{')?;
    p.skip_ws();

    let mut schema_ver: Option<u32> = None;
    let mut repo_root_hash: Option<String> = None;
    let mut mode: Option<WorkspaceKind> = None;
    let mut left_rail_open: Option<bool> = None;
    let mut split_ratios: Option<Vec<f32>> = None;
    let mut seen_keys = BTreeSet::new();

    if p.peek_byte() == Some(b'}') {
        return Err(StateDecodeError::MissingField("schema_ver"));
    }

    loop {
        p.skip_ws();
        let key = p.parse_string()?;
        if seen_keys.len() >= MAX_UI_STATE_KEYS || !seen_keys.insert(key.clone()) {
            return Err(StateDecodeError::InvalidJson);
        }
        p.skip_ws();
        p.expect_byte(b':')?;
        p.skip_ws();

        match key.as_str() {
            "schema_ver" => {
                if schema_ver.is_some() {
                    return Err(StateDecodeError::InvalidJson);
                }
                let n = p.parse_u32("schema_ver")?;
                schema_ver = Some(n);
            }
            "repo_root_hash" => {
                if repo_root_hash.is_some() {
                    return Err(StateDecodeError::InvalidJson);
                }
                let val = p.parse_string()?;
                if val.len() > MAX_REPO_ROOT_HASH_LEN {
                    return Err(StateDecodeError::InvalidValue("repo_root_hash"));
                }
                repo_root_hash = Some(val);
            }
            "mode" => {
                if mode.is_some() {
                    return Err(StateDecodeError::InvalidJson);
                }
                let val = p.parse_string()?;
                let parsed = match val.as_str() {
                    "thread_first" => WorkspaceKind::ThreadFirst,
                    "ide_full" => WorkspaceKind::IdeFull,
                    _ => return Err(StateDecodeError::InvalidValue("mode")),
                };
                mode = Some(parsed);
            }
            "left_rail_open" => {
                if left_rail_open.is_some() {
                    return Err(StateDecodeError::InvalidJson);
                }
                left_rail_open = Some(p.parse_bool("left_rail_open")?);
            }
            "split_ratios" => {
                if split_ratios.is_some() {
                    return Err(StateDecodeError::InvalidJson);
                }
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
        let bytes = match read_state_bytes_capped(path, MAX_UI_STATE_BYTES) {
            Ok(b) => b,
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                return Ok((UiStateRecord::default(), false));
            }
            Err(err) => return Err(err),
        };

        let decoded = core::str::from_utf8(&bytes)
            .ok()
            .and_then(|raw| decode_ui_state_json(raw).ok());
        match decoded {
            Some(rec) => Ok((rec, false)),
            None => {
                let bak = sibling_with_suffix(path, ".bak");
                reject_symlink_parent(path)?;
                reject_symlink_or_nonfile(path)?;
                reject_symlink_or_nonfile(&bak)?;
                fs::rename(path, bak)?;
                Ok((UiStateRecord::default(), true))
            }
        }
    }

    /// Persists `state` atomically via a unique sibling temp file with `O_NOFOLLOW | O_NONBLOCK`.
    pub fn save_atomic(path: &Path, state: &UiStateRecord) -> Result<(), io::Error> {
        static TMP_SEQ: AtomicU64 = AtomicU64::new(0);
        reject_symlink_parent(path)?;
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
        let encoded = encode_ui_state_json(state);
        let mut opened = None;
        for _ in 0..64u32 {
            let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
            let tmp = parent.join(format!(".{fname}.tmp.{pid}.{seq}"));
            let mut opts = OpenOptions::new();
            opts.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                opts.mode(0o600)
                    .custom_flags(unix_o_nofollow() | unix_o_nonblock());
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
                "failed allocating unique ui-state temp file",
            ));
        };
        let write_res = (|| -> io::Result<()> {
            let fmeta = file.metadata()?;
            if is_symlink_or_reparse(&fmeta) || !fmeta.file_type().is_file() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "ui-state temp file is not regular",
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

        if let Err(err) = reject_symlink_parent(path).and_then(|()| reject_symlink_or_nonfile(path))
        {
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

#[cfg(test)]
mod json_escape_tests;

#[cfg(test)]
mod hardening_tests;
