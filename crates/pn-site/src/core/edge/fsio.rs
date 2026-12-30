//! Bounded, symlink-safe atomic writes.

use super::*;

#[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
pub(super) const UNIX_O_NOFOLLOW: i32 = 0o100000;

#[cfg(all(
    target_os = "linux",
    not(any(target_arch = "aarch64", target_arch = "arm"))
))]
pub(super) const UNIX_O_NOFOLLOW: i32 = 0x20000;

#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
pub(super) const UNIX_O_NOFOLLOW: i32 = 0x0100;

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
pub(super) const UNIX_O_NOFOLLOW: i32 = 0;

#[cfg(target_os = "linux")]
pub(super) const UNIX_O_NONBLOCK: i32 = 0x800;

#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
pub(super) const UNIX_O_NONBLOCK: i32 = 0x0004;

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
pub(super) const UNIX_O_NONBLOCK: i32 = 0;

pub(super) fn check_regular_target_or_missing(path: &Path) -> Result<(), SiteError> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if meta.file_type().is_symlink() || !meta.file_type().is_file() {
                return Err(SiteError::InvalidInput(format!(
                    "Refusing to overwrite symlink or non-regular '{}'.",
                    path.display()
                )));
            }
            Ok(())
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(SiteError::Io(err)),
    }
}

pub(super) fn is_system_root_symlink(path: &Path) -> bool {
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

pub(super) fn check_ancestors_no_symlink(dir: &Path) -> Result<(), SiteError> {
    for ancestor in dir.ancestors() {
        if ancestor.as_os_str().is_empty() || is_system_root_symlink(ancestor) {
            continue;
        }
        if let Ok(meta) = fs::symlink_metadata(ancestor)
            && (meta.file_type().is_symlink() || !meta.file_type().is_dir())
        {
            return Err(SiteError::InvalidInput(format!(
                "Refusing to write under symlink or non-directory ancestor '{}'.",
                ancestor.display()
            )));
        }
    }
    Ok(())
}

pub(crate) fn write_atomic_nofollow(path: &Path, bytes: &[u8]) -> Result<(), SiteError> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        check_ancestors_no_symlink(parent)?;
        fs::create_dir_all(parent)?;
        let meta = fs::symlink_metadata(parent)?;
        if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
            return Err(SiteError::InvalidInput(format!(
                "Refusing to write under symlink parent '{}'.",
                parent.display()
            )));
        }
    }
    check_regular_target_or_missing(path)?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let base = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("artifact");
    let pid = std::process::id();
    let mut opened = None;
    for _ in 0..64u32 {
        let seq = EDGE_TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let tmp = parent.join(format!(".{base}.tmp.{pid}.{seq}"));
        let mut opts = OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt as _;
            opts.mode(0o644)
                .custom_flags(UNIX_O_NOFOLLOW | UNIX_O_NONBLOCK);
        }
        match opts.open(&tmp) {
            Ok(file) => {
                opened = Some((tmp, file));
                break;
            }
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(SiteError::Io(err)),
        }
    }
    let Some((tmp, mut file)) = opened else {
        return Err(SiteError::InvalidInput(format!(
            "Failed allocating unique temp file for '{}'.",
            path.display()
        )));
    };
    let write_res = (|| -> io::Result<()> {
        let meta = file.metadata()?;
        if !meta.file_type().is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "temp file is not regular",
            ));
        }
        file.write_all(bytes)?;
        file.sync_all()
    })();
    drop(file);
    if let Err(err) = write_res {
        let _ = fs::remove_file(&tmp);
        return Err(SiteError::Io(err));
    }
    if let Err(err) = check_regular_target_or_missing(path) {
        let _ = fs::remove_file(&tmp);
        return Err(err);
    }
    if let Err(err) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(SiteError::Io(err));
    }
    Ok(())
}
