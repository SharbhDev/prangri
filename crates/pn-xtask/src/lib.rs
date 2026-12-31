//! Zero-dependency pure-Rust repository automation for Prangri (`pn`).

pub mod abi;
pub mod agents;
pub mod agents_core;
pub mod changelog;
pub mod consumer;
pub mod docs;
pub mod evidence;
pub mod flow;
pub mod gates;
pub mod hook;
pub mod learn;
pub mod learn_core;
pub mod lines;
pub mod morph;
pub mod plan;
pub mod refcheck;
pub mod refcheck_core;
pub mod release;
pub mod sha256;
pub mod site;
pub mod theme;
pub mod toolchain;
pub mod version;

use std::fs::{self, OpenOptions};
use std::io::Read;
use std::path::{Path, PathBuf};

const MAX_VERSION_FILE_BYTES: u64 = 64 * 1024;
const MAX_WALK_DEPTH: usize = 64;
const MAX_WALK_ENTRIES: usize = 32_768;

#[cfg(unix)]
pub(crate) const fn unix_o_nofollow() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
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
        // Linux arch/{arm,arm64,powerpc}/include/uapi/asm/fcntl.h: O_NOFOLLOW = 0100000 (0x8000).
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
        // Linux include/uapi/asm-generic/fcntl.h: O_NOFOLLOW = 0400000 (0x20000).
        0o400000
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "ios",
        target_os = "linux"
    )))]
    {
        compile_error!("unsupported unix target: add the fcntl.h O_NOFOLLOW and O_NONBLOCK values")
    }
}

#[cfg(unix)]
pub(crate) const fn unix_o_nonblock() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "ios"
    ))]
    {
        0x0004
    }
    #[cfg(all(
        target_os = "linux",
        not(any(
            target_arch = "mips",
            target_arch = "mips64",
            target_arch = "sparc",
            target_arch = "sparc64"
        ))
    ))]
    {
        // Linux include/uapi/asm-generic/fcntl.h: O_NONBLOCK = 04000 (0x0800).
        0o4000
    }
    #[cfg(all(target_os = "linux", any(target_arch = "mips", target_arch = "mips64")))]
    {
        0x0080
    }
    #[cfg(all(
        target_os = "linux",
        any(target_arch = "sparc", target_arch = "sparc64")
    ))]
    {
        0x4000
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "ios",
        target_os = "linux"
    )))]
    {
        compile_error!("unsupported unix target: add the fcntl.h O_NOFOLLOW and O_NONBLOCK values")
    }
}

pub(crate) fn is_symlink_or_reparse(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt as _;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        meta.file_type().is_symlink()
            || (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0
    }
    #[cfg(not(windows))]
    {
        meta.file_type().is_symlink()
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

pub(crate) fn reject_symlink_ancestors(dir: &Path) -> Result<(), String> {
    for ancestor in dir.ancestors() {
        if ancestor.as_os_str().is_empty()
            || ancestor.parent().is_none()
            || is_system_root_symlink(ancestor)
        {
            continue;
        }
        match fs::symlink_metadata(ancestor) {
            Ok(meta) => {
                if is_symlink_or_reparse(&meta) || !meta.file_type().is_dir() {
                    return Err(format!(
                        "directory ancestor '{}' must be a regular non-symlink directory",
                        ancestor.display()
                    ));
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(format!("failed inspecting '{}': {e}", ancestor.display())),
        }
    }
    Ok(())
}

fn read_regular_utf8_capped(path: &Path, max_bytes: u64) -> Result<String, String> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        reject_symlink_ancestors(parent)?;
    }
    let meta = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if is_symlink_or_reparse(&meta) || !meta.file_type().is_file() {
        return Err(format!(
            "path '{}' must be a regular non-symlink file",
            path.display()
        ));
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(unix_o_nofollow() | unix_o_nonblock());
    }
    let file = opts.open(path).map_err(|e| e.to_string())?;
    let fmeta = file.metadata().map_err(|e| e.to_string())?;
    if is_symlink_or_reparse(&fmeta) || !fmeta.file_type().is_file() {
        return Err(format!("path '{}' is not a regular file", path.display()));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if fmeta.dev() != meta.dev() || fmeta.ino() != meta.ino() {
            return Err(format!(
                "path '{}' changed identity between stat and open",
                path.display()
            ));
        }
    }
    if fmeta.len() > max_bytes {
        return Err(format!(
            "file '{}' exceeds {max_bytes} byte limit",
            path.display()
        ));
    }
    let mut buf = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut buf)
        .map_err(|e| e.to_string())?;
    if buf.len() as u64 > max_bytes {
        return Err(format!(
            "file '{}' exceeds {max_bytes} byte limit",
            path.display()
        ));
    }
    String::from_utf8(buf).map_err(|e| format!("invalid UTF-8: {e}"))
}

fn is_real_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| !is_symlink_or_reparse(&m) && m.file_type().is_file())
}

fn is_disallowed_version_char(c: char) -> bool {
    c.is_control() || c.is_whitespace() || pn_core::is_unsafe_ui_char(c)
}

/// Normalize a path string to POSIX forward slashes for cross-OS checks.
pub fn to_posix(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// Read the repository `VERSION` string.
pub fn read_version(repo_root: &Path) -> Result<String, String> {
    let raw = read_regular_utf8_capped(&repo_root.join("VERSION"), MAX_VERSION_FILE_BYTES)
        .map_err(|e| format!("Failed reading VERSION: {e}"))?;
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 64 || trimmed.chars().any(is_disallowed_version_char) {
        return Err(
            "VERSION file must contain a single 1..=64 byte printable version token.".to_owned(),
        );
    }
    Ok(trimmed.to_owned())
}

/// Locate the repository root from the current directory or `CARGO_MANIFEST_DIR`.
pub fn detect_repo_root() -> Result<PathBuf, String> {
    let cwd = std::env::current_dir().map_err(|e| format!("Failed reading cwd: {e}"))?;
    let mut cur = cwd.as_path();
    loop {
        if is_real_file(&cur.join("VERSION"))
            && is_real_file(&cur.join("Cargo.toml"))
            && is_real_file(&cur.join("crates/pn-sbc/Cargo.toml"))
        {
            return Ok(cur.to_path_buf());
        }
        match cur.parent() {
            Some(parent) => cur = parent,
            None => break,
        }
    }
    if let Some(manifest) = std::env::var_os("CARGO_MANIFEST_DIR") {
        let m = PathBuf::from(manifest);
        if let Some(root) = m.parent().and_then(Path::parent)
            && is_real_file(&root.join("VERSION"))
            && is_real_file(&root.join("crates/pn-sbc/Cargo.toml"))
        {
            return Ok(root.to_path_buf());
        }
    }
    Err(
        "Could not locate Prangri repository root (missing VERSION and crates/pn-sbc/Cargo.toml)."
            .to_owned(),
    )
}

/// Collect files with a given extension recursively in deterministic sorted order.
pub fn collect_files_with_ext(dir: &Path, ext: &str) -> Result<Vec<PathBuf>, String> {
    let mut out = Vec::new();
    let dir_meta = match fs::symlink_metadata(dir) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(out),
        Err(e) => return Err(format!("Failed inspecting dir '{}': {e}", dir.display())),
    };
    if is_symlink_or_reparse(&dir_meta) || !dir_meta.file_type().is_dir() {
        return Ok(out);
    }
    let mut visited = 0usize;
    walk_ext(dir, ext, 0, &mut visited, &mut out)?;
    out.sort();
    Ok(out)
}

fn walk_ext(
    dir: &Path,
    ext: &str,
    depth: usize,
    visited: &mut usize,
    out: &mut Vec<PathBuf>,
) -> Result<(), String> {
    if depth > MAX_WALK_DEPTH {
        return Err(format!(
            "Directory recursion exceeded {MAX_WALK_DEPTH} levels at '{}'",
            dir.display()
        ));
    }
    let mut entries = Vec::new();
    for entry in
        fs::read_dir(dir).map_err(|e| format!("Failed reading dir '{}': {e}", dir.display()))?
    {
        if *visited >= MAX_WALK_ENTRIES {
            return Err(format!(
                "Directory scan exceeded {MAX_WALK_ENTRIES} entries at '{}'",
                dir.display()
            ));
        }
        *visited += 1;
        entries.push(entry.map_err(|e| format!("Failed iterating dir '{}': {e}", dir.display()))?);
    }
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        let meta = fs::symlink_metadata(&path)
            .map_err(|e| format!("Failed reading metadata '{}': {e}", path.display()))?;
        if is_symlink_or_reparse(&meta) {
            continue;
        }
        if meta.file_type().is_dir() {
            let name = entry.file_name();
            if name == "target" || name == ".git" || name == "drafts" || name == "dist" {
                continue;
            }
            walk_ext(&path, ext, depth + 1, visited, out)?;
        } else if meta.file_type().is_file()
            && path.extension().and_then(|e| e.to_str()) == Some(ext)
        {
            out.push(path);
        }
    }
    Ok(())
}

#[cfg(test)]
mod lib_hardening_tests {
    use super::*;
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
            "pn-xtask-lib-{tag}-{}-{nanos}-{seq}",
            std::process::id()
        ))
    }

    #[test]
    fn read_version_and_collect_files_enforce_caps() {
        let dir = unique_temp_dir("ok");
        let _ = fs::create_dir_all(&dir);
        let _ = fs::write(dir.join("VERSION"), "0.1.0\n");
        let _ = fs::write(dir.join("a.md"), "# hi\n");
        assert_eq!(read_version(&dir).ok().as_deref(), Some("0.1.0"));
        assert_eq!(collect_files_with_ext(&dir, "md").map(|v| v.len()), Ok(1));

        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let outside = dir.join("outside.txt");
            let _ = fs::write(&outside, "9.9.9\n");
            let _ = fs::remove_file(dir.join("VERSION"));
            let _ = symlink(&outside, dir.join("VERSION"));
            assert!(read_version(&dir).is_err());

            let _ = symlink(&outside, dir.join("sym.md"));
            assert_eq!(collect_files_with_ext(&dir, "md").map(|v| v.len()), Ok(1));
        }

        let _ = fs::remove_dir_all(&dir);

        let bad_dir = unique_temp_dir("bad-ver");
        let _ = fs::create_dir_all(&bad_dir);
        for bad in [
            "0.1.0\n0.2.0\n",
            "0.1.0\x1b[31m\n",
            "0.1.0\u{202E}\n",
            "0.1.0\u{FE0F}\n",
            "0.1.0\u{E0100}\n",
        ] {
            let _ = fs::write(bad_dir.join("VERSION"), bad);
            assert!(
                read_version(&bad_dir).is_err(),
                "expected VERSION rejection for {bad:?}"
            );
        }
        let _ = fs::remove_dir_all(&bad_dir);
    }

    #[cfg(unix)]
    #[test]
    fn is_symlink_or_reparse_and_ancestors_reject_symlinks() -> Result<(), String> {
        use std::os::unix::fs::symlink;

        let dir = unique_temp_dir("reparse");
        let real_sub = dir.join("real");
        fs::create_dir_all(&real_sub).map_err(|e| e.to_string())?;
        fs::write(real_sub.join("VERSION"), "0.1.0\n").map_err(|e| e.to_string())?;
        let link_sub = dir.join("link");
        symlink(&real_sub, &link_sub).map_err(|e| e.to_string())?;

        assert!(!is_symlink_or_reparse(
            &fs::symlink_metadata(&real_sub).map_err(|e| e.to_string())?
        ));
        assert!(is_symlink_or_reparse(
            &fs::symlink_metadata(&link_sub).map_err(|e| e.to_string())?
        ));
        assert!(read_version(&link_sub).is_err());

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }
}
