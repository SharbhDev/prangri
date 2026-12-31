//! Verified optical `SyncFrontier` QR sheet and its strict waterline parser.

/// Verified optical Base45 QR `SyncFrontier` summary sheet (`ADR-0017`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpticalFrontierSheet {
    pub workspace_id: String,
    pub repo_head_short: String,
    pub frame_count: u8,
    pub signature_verified: bool,
    pub airgap_enforced: bool,
}

fn is_windows_reserved_stem(id: &str) -> bool {
    let stem = id
        .split('.')
        .next()
        .unwrap_or(id)
        .trim_end_matches(' ')
        .to_ascii_uppercase();
    matches!(
        stem.as_str(),
        "CON"
            | "CONIN$"
            | "CONOUT$"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

impl OpticalFrontierSheet {
    /// Maximum number of Base45 QR frames accepted for one `SyncFrontier` sheet.
    pub const MAX_FRAME_COUNT: u8 = 8;

    fn is_safe_workspace_byte(b: u8) -> bool {
        b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b':')
    }

    /// Validates fail-closed identifiers, short hex head, and frame count bounds.
    pub fn validate(&self) -> Result<(), &'static str> {
        let ws = self.workspace_id.as_str();
        if ws.is_empty()
            || ws.len() > 64
            || ws == "."
            || ws == ".."
            || ws.starts_with('-')
            || ws.starts_with('.')
            || ws.ends_with('.')
            || ws.contains("..")
            || is_windows_reserved_stem(ws)
        {
            return Err("workspace_id must be 1..=64 safe ASCII bytes");
        }
        if !ws.bytes().all(Self::is_safe_workspace_byte) {
            return Err("workspace_id contains invalid characters");
        }
        let head = self.repo_head_short.as_str();
        if !(4..=64).contains(&head.len())
            || !head.bytes().all(|b| b.is_ascii_hexdigit())
            || !head.bytes().any(|b| b != b'0')
        {
            return Err("repo_head_short must be 4..=64 ASCII hex characters");
        }
        if self.frame_count == 0 || self.frame_count > Self::MAX_FRAME_COUNT {
            return Err("frame_count must be within 1..=8");
        }
        Ok(())
    }

    fn parse_quoted_toml_str(raw: &str) -> Result<&str, &'static str> {
        let inner = raw
            .strip_prefix('"')
            .and_then(|s| s.strip_suffix('"'))
            .ok_or("expected double-quoted TOML string")?;
        if inner.contains('"') || inner.contains('\\') {
            return Err("invalid characters inside quoted TOML string");
        }
        Ok(inner)
    }

    /// Parses strict `SyncFrontierWaterline` TOML bytes into a validated [`OpticalFrontierSheet`].
    ///
    /// Never sets `signature_verified` from `signature_hex`; callers pass verified status explicitly.
    pub fn from_waterline_toml(
        toml_bytes: &[u8],
        frame_count: u8,
        signature_verified: bool,
        airgap_enforced: bool,
    ) -> Result<Self, &'static str> {
        if toml_bytes.is_empty() || toml_bytes.len() > 24 * 1024 {
            return Err("waterline TOML size out of bounds");
        }
        let text = core::str::from_utf8(toml_bytes).map_err(|_| "waterline TOML is not UTF-8")?;
        if text
            .chars()
            .any(|ch| pn_core::is_unsafe_ui_char(ch) && !matches!(ch, '\n' | '\r' | '\t'))
        {
            return Err("waterline TOML contains unsafe control or invisible characters");
        }
        let mut version: Option<u8> = None;
        let mut workspace_id: Option<String> = None;
        let mut repo_head_oid_hex: Option<String> = None;
        let mut crdt_frontier_blake3_hex: Option<String> = None;
        let mut created_unix_secs: Option<u64> = None;
        let mut signature_hex: Option<String> = None;

        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let (key_raw, val_raw) = trimmed
                .split_once('=')
                .ok_or("malformed SyncFrontier waterline TOML line")?;
            let key = key_raw.trim();
            let val = val_raw.trim();
            match key {
                "version" => {
                    if version.is_some() {
                        return Err("duplicate version field");
                    }
                    if val.is_empty()
                        || (val.len() > 1 && val.starts_with('0'))
                        || !val.bytes().all(|b| b.is_ascii_digit())
                    {
                        return Err("invalid waterline version");
                    }
                    let v: u8 = val.parse().map_err(|_| "invalid waterline version")?;
                    if v != 1 {
                        return Err("unsupported SyncFrontier waterline version");
                    }
                    version = Some(v);
                }
                "workspace_id" => {
                    if workspace_id.is_some() {
                        return Err("duplicate workspace_id field");
                    }
                    let s = Self::parse_quoted_toml_str(val)?;
                    if s.is_empty()
                        || s.len() > 64
                        || s == "."
                        || s == ".."
                        || s.starts_with('-')
                        || s.starts_with('.')
                        || s.ends_with('.')
                        || s.contains("..")
                        || is_windows_reserved_stem(s)
                        || !s.bytes().all(Self::is_safe_workspace_byte)
                    {
                        return Err("invalid workspace_id");
                    }
                    workspace_id = Some(s.to_owned());
                }
                "repo_head_oid_hex" => {
                    if repo_head_oid_hex.is_some() {
                        return Err("duplicate repo_head_oid_hex field");
                    }
                    let s = Self::parse_quoted_toml_str(val)?;
                    if (s.len() != 40 && s.len() != 64)
                        || !s.bytes().all(|b| b.is_ascii_hexdigit())
                        || !s.bytes().any(|b| b != b'0')
                    {
                        return Err("invalid repo_head_oid_hex");
                    }
                    repo_head_oid_hex = Some(s.to_owned());
                }
                "crdt_frontier_blake3_hex" => {
                    if crdt_frontier_blake3_hex.is_some() {
                        return Err("duplicate crdt_frontier_blake3_hex field");
                    }
                    let s = Self::parse_quoted_toml_str(val)?;
                    if s.len() != 64
                        || !s.bytes().all(|b| b.is_ascii_hexdigit())
                        || !s.bytes().any(|b| b != b'0')
                    {
                        return Err("invalid crdt_frontier_blake3_hex");
                    }
                    crdt_frontier_blake3_hex = Some(s.to_owned());
                }
                "created_unix_secs" => {
                    if created_unix_secs.is_some() {
                        return Err("duplicate created_unix_secs field");
                    }
                    if val.is_empty()
                        || (val.len() > 1 && val.starts_with('0'))
                        || !val.bytes().all(|b| b.is_ascii_digit())
                    {
                        return Err("invalid created_unix_secs");
                    }
                    let ts: u64 = val.parse().map_err(|_| "invalid created_unix_secs")?;
                    if ts == 0 {
                        return Err("created_unix_secs must be positive");
                    }
                    created_unix_secs = Some(ts);
                }
                "signature_hex" => {
                    if signature_hex.is_some() {
                        return Err("duplicate signature_hex field");
                    }
                    let s = Self::parse_quoted_toml_str(val)?;
                    if (s.len() != 128 && s.len() != 6_810)
                        || !s.bytes().all(|b| b.is_ascii_hexdigit())
                        || !s.bytes().any(|b| b != b'0')
                    {
                        return Err("invalid signature_hex");
                    }
                    signature_hex = Some(s.to_owned());
                }
                _ => return Err("unknown SyncFrontier waterline field"),
            }
        }

        if version != Some(1) {
            return Err("missing SyncFrontier waterline version");
        }
        let ws = workspace_id.ok_or("missing workspace_id")?;
        let head = repo_head_oid_hex.ok_or("missing repo_head_oid_hex")?;
        let _ = crdt_frontier_blake3_hex.ok_or("missing crdt_frontier_blake3_hex")?;
        let _ = created_unix_secs.ok_or("missing created_unix_secs")?;
        if signature_verified && signature_hex.is_none() {
            return Err("missing signature_hex for verified waterline");
        }

        let sheet = Self {
            workspace_id: ws,
            repo_head_short: head[..12].to_owned(),
            frame_count,
            signature_verified,
            airgap_enforced,
        };
        sheet.validate()?;
        Ok(sheet)
    }
}
