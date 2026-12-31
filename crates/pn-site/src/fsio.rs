//! Canonical fail-closed Unix open flags and Windows reparse-point guards.

use crate::core::error::SiteError;
use std::fs::{self, OpenOptions};
use std::path::Path;

#[cfg(unix)]
pub(crate) const fn unix_o_nofollow() -> Option<i32> {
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
        Some(0o100000)
    }
    #[cfg(all(
        target_os = "linux",
        any(
            target_arch = "x86_64",
            target_arch = "x86",
            target_arch = "riscv64",
            target_arch = "riscv32",
            target_arch = "loongarch64",
            target_arch = "s390x"
        )
    ))]
    {
        Some(0x2_0000)
    }
    #[cfg(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))]
    {
        Some(0x0100)
    }
    #[cfg(not(any(
        all(
            target_os = "linux",
            any(
                target_arch = "aarch64",
                target_arch = "arm",
                target_arch = "powerpc",
                target_arch = "powerpc64",
                target_arch = "x86_64",
                target_arch = "x86",
                target_arch = "riscv64",
                target_arch = "riscv32",
                target_arch = "loongarch64",
                target_arch = "s390x"
            )
        ),
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    )))]
    {
        None
    }
}

#[cfg(unix)]
pub(crate) const fn unix_o_nonblock() -> Option<i32> {
    #[cfg(all(
        target_os = "linux",
        any(
            target_arch = "x86_64",
            target_arch = "x86",
            target_arch = "aarch64",
            target_arch = "arm",
            target_arch = "riscv64",
            target_arch = "riscv32",
            target_arch = "loongarch64",
            target_arch = "s390x",
            target_arch = "powerpc",
            target_arch = "powerpc64"
        )
    ))]
    {
        Some(0x0800)
    }
    #[cfg(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))]
    {
        Some(0x0004)
    }
    #[cfg(not(any(
        all(
            target_os = "linux",
            any(
                target_arch = "x86_64",
                target_arch = "x86",
                target_arch = "aarch64",
                target_arch = "arm",
                target_arch = "riscv64",
                target_arch = "riscv32",
                target_arch = "loongarch64",
                target_arch = "s390x",
                target_arch = "powerpc",
                target_arch = "powerpc64"
            )
        ),
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    )))]
    {
        None
    }
}

pub(crate) fn apply_unix_nofollow_nonblock(opts: &mut OpenOptions) -> Result<(), SiteError> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        let (Some(nofollow), Some(nonblock)) = (unix_o_nofollow(), unix_o_nonblock()) else {
            return Err(SiteError::SecurityViolation(
                "Unsupported Unix target lacks verified O_NOFOLLOW/O_NONBLOCK flags.".to_owned(),
            ));
        };
        opts.custom_flags(nofollow | nonblock);
    }
    #[cfg(not(unix))]
    {
        let _ = opts;
    }
    Ok(())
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

pub(crate) fn is_system_root_symlink(path: &Path) -> bool {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_fsio_helpers_classify_regular_paths_and_unix_flags() -> Result<(), String> {
        #[cfg(unix)]
        {
            let nf = unix_o_nofollow().ok_or_else(|| "expected verified O_NOFOLLOW".to_owned())?;
            let nb = unix_o_nonblock().ok_or_else(|| "expected verified O_NONBLOCK".to_owned())?;
            assert_ne!(nf, 0);
            assert_ne!(nb, 0);
        }
        let mut opts = OpenOptions::new();
        opts.read(true);
        apply_unix_nofollow_nonblock(&mut opts).map_err(|e| e.to_string())?;

        let base = std::env::temp_dir().join(format!("pn-site-fsio-reg-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).map_err(|e| e.to_string())?;
        let file_path = base.join("sample.txt");
        fs::write(&file_path, b"ok").map_err(|e| e.to_string())?;

        let dir_meta = fs::symlink_metadata(&base).map_err(|e| e.to_string())?;
        let file_meta = fs::symlink_metadata(&file_path).map_err(|e| e.to_string())?;
        assert!(!is_symlink_or_reparse(&dir_meta));
        assert!(!is_symlink_or_reparse(&file_meta));

        let _ = fs::remove_dir_all(&base);
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn is_symlink_or_reparse_detects_unix_symlinks() -> Result<(), String> {
        use std::os::unix::fs::symlink;

        let base = std::env::temp_dir().join(format!("pn-site-fsio-sym-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).map_err(|e| e.to_string())?;
        let target = base.join("target.txt");
        let link = base.join("link.txt");
        fs::write(&target, b"ok").map_err(|e| e.to_string())?;
        symlink(&target, &link).map_err(|e| e.to_string())?;

        let link_meta = fs::symlink_metadata(&link).map_err(|e| e.to_string())?;
        assert!(is_symlink_or_reparse(&link_meta));

        let _ = fs::remove_dir_all(&base);
        Ok(())
    }
}
