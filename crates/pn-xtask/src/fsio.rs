//! Shared fail-closed filesystem I/O helpers for `pn-xtask`.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::{is_symlink_or_reparse, is_system_root_symlink, reject_symlink_ancestors};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[cfg(test)]
pub(crate) fn next_temp_seq_peek() -> u64 {
    TEMP_COUNTER.load(Ordering::Relaxed)
}

fn apply_unix_nofollow_nonblock(opts: &mut OpenOptions) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        opts.custom_flags(crate::unix_o_nofollow() | crate::unix_o_nonblock());
    }
    #[cfg(not(unix))]
    {
        let _ = opts;
    }
}

pub(crate) fn open_regular_nofollow(path: &Path) -> Result<(File, fs::Metadata), String> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        reject_symlink_ancestors(parent)?;
    }
    let pre = fs::symlink_metadata(path)
        .map_err(|e| format!("failed reading metadata for '{}': {e}", path.display()))?;
    if is_symlink_or_reparse(&pre) || !pre.file_type().is_file() {
        return Err(format!(
            "path '{}' must be a regular non-symlink file",
            path.display()
        ));
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    apply_unix_nofollow_nonblock(&mut opts);
    let file = opts
        .open(path)
        .map_err(|e| format!("failed opening '{}': {e}", path.display()))?;
    let post = file
        .metadata()
        .map_err(|e| format!("failed statting opened '{}': {e}", path.display()))?;
    if is_symlink_or_reparse(&post) || !post.file_type().is_file() {
        return Err(format!("path '{}' is not a regular file", path.display()));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        if post.dev() != pre.dev() || post.ino() != pre.ino() {
            return Err(format!(
                "path '{}' changed identity between stat and open",
                path.display()
            ));
        }
    }
    Ok((file, post))
}

pub(crate) fn read_regular_bytes_capped(path: &Path, max_bytes: u64) -> Result<Vec<u8>, String> {
    let (file, post) = open_regular_nofollow(path)?;
    if post.len() > max_bytes {
        return Err(format!(
            "file '{}' exceeds {max_bytes} byte limit",
            path.display()
        ));
    }
    let mut buf = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut buf)
        .map_err(|e| format!("failed reading '{}': {e}", path.display()))?;
    if buf.len() as u64 > max_bytes {
        return Err(format!(
            "file '{}' exceeds {max_bytes} byte limit",
            path.display()
        ));
    }
    Ok(buf)
}

pub(crate) fn read_regular_utf8_capped(path: &Path, max_bytes: u64) -> Result<String, String> {
    let bytes = read_regular_bytes_capped(path, max_bytes)?;
    String::from_utf8(bytes).map_err(|e| format!("invalid UTF-8 in '{}': {e}", path.display()))
}

fn verify_existing_real_dir(dir: &Path) -> Result<(), String> {
    reject_symlink_ancestors(dir)?;
    if is_system_root_symlink(dir) {
        let meta =
            fs::metadata(dir).map_err(|e| format!("failed inspecting '{}': {e}", dir.display()))?;
        if !meta.file_type().is_dir() {
            return Err(format!("path '{}' must be a directory", dir.display()));
        }
        return Ok(());
    }
    let meta = fs::symlink_metadata(dir)
        .map_err(|e| format!("failed inspecting '{}': {e}", dir.display()))?;
    if is_symlink_or_reparse(&meta) || !meta.file_type().is_dir() {
        return Err(format!(
            "directory '{}' must be a regular non-symlink directory",
            dir.display()
        ));
    }
    Ok(())
}

pub(crate) fn ensure_safe_dir_nofollow(dir: &Path) -> Result<(), String> {
    if dir.as_os_str().is_empty() {
        return Ok(());
    }
    let mut to_create: Vec<PathBuf> = Vec::new();
    let mut cur = dir;
    loop {
        match fs::symlink_metadata(cur) {
            Ok(_) => {
                verify_existing_real_dir(cur)?;
                break;
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                to_create.push(cur.to_path_buf());
                match cur.parent() {
                    Some(parent) if !parent.as_os_str().is_empty() && parent != cur => {
                        cur = parent;
                    }
                    _ => break,
                }
            }
            Err(e) => return Err(format!("failed inspecting '{}': {e}", cur.display())),
        }
    }
    for sub in to_create.into_iter().rev() {
        match fs::create_dir(&sub) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(format!("failed creating '{}': {e}", sub.display())),
        }
        verify_existing_real_dir(&sub)?;
    }
    verify_existing_real_dir(dir)
}

fn check_regular_target_or_missing(path: &Path) -> Result<(), String> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if is_symlink_or_reparse(&meta) || !meta.file_type().is_file() {
                return Err(format!(
                    "refusing to overwrite symlink or non-regular '{}'",
                    path.display()
                ));
            }
            Ok(())
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("failed inspecting '{}': {e}", path.display())),
    }
}

pub(crate) fn write_regular_atomic_nofollow(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if path.as_os_str().is_empty() {
        return Err("output path must not be empty".to_owned());
    }
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        ensure_safe_dir_nofollow(parent)?;
    }
    check_regular_target_or_missing(path)?;

    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("tmp");
    let pid = std::process::id();
    let mut created = None;
    for _ in 0..64u32 {
        let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let tmp = parent.join(format!(".{name}.tmp.{pid}.{seq}"));
        let mut opts = OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt as _;
            opts.mode(0o644);
        }
        apply_unix_nofollow_nonblock(&mut opts);
        match opts.open(&tmp) {
            Ok(file) => {
                created = Some((tmp, file));
                break;
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("failed creating temp '{}': {e}", tmp.display())),
        }
    }
    let Some((tmp, mut file)) = created else {
        return Err(format!(
            "failed allocating unique temp file for '{}' after 64 attempts",
            path.display()
        ));
    };
    let write_res = (|| -> io::Result<()> {
        let meta = file.metadata()?;
        if is_symlink_or_reparse(&meta) || !meta.file_type().is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "temp file is not regular",
            ));
        }
        file.write_all(bytes)?;
        file.sync_all()
    })();
    drop(file);
    if let Err(e) = write_res {
        let _ = fs::remove_file(&tmp);
        return Err(format!("failed writing '{}': {e}", path.display()));
    }
    if let Err(e) =
        reject_symlink_ancestors(parent).and_then(|()| check_regular_target_or_missing(path))
    {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!(
            "failed renaming '{}' -> '{}': {e}",
            tmp.display(),
            path.display()
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_regular_bytes_capped_reads_and_enforces_limit() -> Result<(), String> {
        let dir = std::env::temp_dir().join(format!("pn-xtask-fsio-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        ensure_safe_dir_nofollow(&dir)?;
        let path = dir.join("sample.txt");
        write_regular_atomic_nofollow(&path, b"hello")?;

        assert_eq!(read_regular_utf8_capped(&path, 16)?, "hello");
        assert!(read_regular_bytes_capped(&path, 3).is_err());

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn fsio_rejects_symlinks_on_read_write_and_dir_creation() -> Result<(), String> {
        use std::os::unix::fs::symlink;

        let dir = std::env::temp_dir().join(format!("pn-xtask-fsio-sym-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        ensure_safe_dir_nofollow(&dir)?;
        let target = dir.join("target.txt");
        let link = dir.join("link.txt");
        fs::write(&target, b"secret").map_err(|e| e.to_string())?;
        symlink(&target, &link).map_err(|e| e.to_string())?;

        assert!(open_regular_nofollow(&link).is_err());
        assert!(read_regular_bytes_capped(&link, 64).is_err());
        assert!(write_regular_atomic_nofollow(&link, b"overwrite").is_err());
        assert_eq!(fs::read(&target).ok().as_deref(), Some(&b"secret"[..]));

        let real_dir = dir.join("real");
        let link_dir = dir.join("link_dir");
        fs::create_dir(&real_dir).map_err(|e| e.to_string())?;
        symlink(&real_dir, &link_dir).map_err(|e| e.to_string())?;
        assert!(ensure_safe_dir_nofollow(&link_dir.join("sub")).is_err());
        assert!(write_regular_atomic_nofollow(&link_dir.join("out.bin"), b"no").is_err());
        assert!(!real_dir.join("sub").exists());

        let nested = real_dir.join("nested/ok.bin");
        write_regular_atomic_nofollow(&nested, b"ok")?;
        assert_eq!(fs::read(&nested).ok().as_deref(), Some(&b"ok"[..]));

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }
}
