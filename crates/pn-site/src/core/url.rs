use crate::core::error::SiteError;
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Read;
use std::path::Path;

const MAX_ASSET_SCAN_DEPTH: usize = 32;
const MAX_ASSET_SCAN_ENTRIES: usize = 16_384;
const MAX_ASSET_FILE_BYTES: u64 = 64 * 1024 * 1024;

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
        0x1_0000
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

fn read_regular_capped(path: &Path, max_bytes: u64) -> Result<Vec<u8>, SiteError> {
    let meta = fs::symlink_metadata(path)?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(SiteError::SecurityViolation(format!(
            "asset path '{}' must be a regular non-symlink file",
            path.display()
        )));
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
        return Err(SiteError::SecurityViolation(format!(
            "asset path '{}' is not a regular file",
            path.display()
        )));
    }
    if fmeta.len() > max_bytes {
        return Err(SiteError::BudgetExceeded(format!(
            "asset '{}' exceeds {max_bytes} byte limit",
            path.display()
        )));
    }
    let mut buf = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut buf)?;
    if buf.len() as u64 > max_bytes {
        return Err(SiteError::BudgetExceeded(format!(
            "asset '{}' exceeds {max_bytes} byte limit",
            path.display()
        )));
    }
    Ok(buf)
}

#[derive(Debug, Clone)]
pub struct UrlResolver {
    pub origin: String,
    pub base_path: String,
    pub asset_versions: BTreeMap<String, String>,
}

impl UrlResolver {
    pub fn new(origin: &str, base_path: &str) -> Self {
        let clean_origin = origin.trim_end_matches('/').to_owned();
        let trimmed = base_path.trim().trim_matches('/');
        let clean_base = if trimmed.is_empty() {
            String::new()
        } else {
            format!("/{trimmed}")
        };
        Self {
            origin: clean_origin,
            base_path: clean_base,
            asset_versions: BTreeMap::new(),
        }
    }

    pub fn with_asset_versions(mut self, versions: BTreeMap<String, String>) -> Self {
        self.asset_versions = versions;
        self
    }

    pub fn href(&self, route: &str) -> String {
        if route.starts_with("http://") || route.starts_with("https://") {
            return route.to_owned();
        }
        let path = if route.starts_with('/') {
            route.to_owned()
        } else {
            format!("/{route}")
        };
        if self.base_path.is_empty() {
            path
        } else {
            format!("{}{path}", self.base_path)
        }
    }

    pub fn canonical(&self, route: &str) -> String {
        format!("{}{}", self.origin, self.href(route))
    }

    pub fn asset(&self, rel: &str) -> String {
        let clean = rel.trim_start_matches('/');
        let base = self.href(&format!("/assets/{clean}"));
        match self.asset_versions.get(clean) {
            Some(ver) => format!("{base}?v={ver}"),
            None => base,
        }
    }
}

pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

pub fn compute_asset_versions(assets_dir: &Path) -> Result<BTreeMap<String, String>, SiteError> {
    let mut out = BTreeMap::new();
    let mut visited = 0usize;
    collect_asset_hashes(assets_dir, assets_dir, 0, &mut visited, &mut out)?;
    Ok(out)
}

fn collect_asset_hashes(
    root: &Path,
    dir: &Path,
    depth: usize,
    visited: &mut usize,
    out: &mut BTreeMap<String, String>,
) -> Result<(), SiteError> {
    if depth > MAX_ASSET_SCAN_DEPTH {
        return Err(SiteError::BudgetExceeded(format!(
            "asset scan depth exceeded {MAX_ASSET_SCAN_DEPTH} at '{}'",
            dir.display()
        )));
    }
    let dir_meta = match fs::symlink_metadata(dir) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(SiteError::Io(e)),
    };
    if dir_meta.file_type().is_symlink() {
        return Err(SiteError::SecurityViolation(format!(
            "asset directory '{}' must not be a symlink",
            dir.display()
        )));
    }
    if !dir_meta.file_type().is_dir() {
        return Ok(());
    }
    let mut entries = Vec::new();
    for entry in fs::read_dir(dir)? {
        if *visited >= MAX_ASSET_SCAN_ENTRIES {
            return Err(SiteError::BudgetExceeded(format!(
                "asset scan exceeded {MAX_ASSET_SCAN_ENTRIES} entries at '{}'",
                dir.display()
            )));
        }
        *visited += 1;
        entries.push(entry?);
    }
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        let meta = fs::symlink_metadata(&path)?;
        if meta.file_type().is_symlink() {
            return Err(SiteError::SecurityViolation(format!(
                "asset entry '{}' must not be a symlink",
                path.display()
            )));
        }
        if meta.file_type().is_dir() {
            collect_asset_hashes(root, &path, depth + 1, visited, out)?;
        } else if meta.file_type().is_file()
            && let Ok(rel) = path.strip_prefix(root)
        {
            let key = rel.to_string_lossy().replace('\\', "/");
            let bytes = read_regular_capped(&path, MAX_ASSET_FILE_BYTES)?;
            let hash = fnv1a64(&bytes);
            let full = format!("{hash:016x}");
            out.insert(key, full.chars().take(12).collect());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_dir(tag: &str) -> PathBuf {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "pn-site-url-{tag}-{}-{nanos}-{seq}",
            std::process::id()
        ))
    }

    #[test]
    fn compute_asset_versions_hashes_regular_files_and_rejects_oversize() {
        let dir = unique_temp_dir("ok");
        let _ = fs::create_dir_all(dir.join("sub"));
        let _ = fs::write(dir.join("sub/app.js"), b"console.log(1);");
        let versions = compute_asset_versions(&dir);
        assert!(versions.is_ok());
        let map = versions.unwrap_or_default();
        assert_eq!(map.len(), 1);
        assert!(map.contains_key("sub/app.js"));

        assert!(read_regular_capped(&dir.join("sub/app.js"), 4).is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn compute_asset_versions_rejects_symlink_entries() {
        use std::os::unix::fs::symlink;

        let dir = unique_temp_dir("sym");
        let _ = fs::create_dir_all(&dir);
        let outside = dir.join("outside.txt");
        let _ = fs::write(&outside, b"secret");
        let assets = dir.join("assets");
        let _ = fs::create_dir_all(&assets);
        let _ = symlink(&outside, assets.join("leak.js"));

        assert!(compute_asset_versions(&assets).is_err());

        let sym_dir = dir.join("sym_assets");
        let _ = symlink(&assets, &sym_dir);
        assert!(compute_asset_versions(&sym_dir).is_err());

        let _ = fs::remove_dir_all(&dir);
    }
}
