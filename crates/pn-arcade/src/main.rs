//! Emits build-time `boot.js` from `pn-arcade` layout constants.

use std::env;
use std::fs::{self, OpenOptions};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[cfg(unix)]
const fn unix_o_nofollow() -> i32 {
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
        0
    }
}

fn check_regular_target_or_missing(path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if meta.file_type().is_symlink() || !meta.file_type().is_file() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!(
                        "refusing to overwrite symlink or non-regular {}",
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

fn ensure_safe_dir_nofollow(dir: &Path) -> io::Result<()> {
    if dir.as_os_str().is_empty() {
        return Ok(());
    }
    let mut to_create: Vec<PathBuf> = Vec::new();
    let mut cur = dir;
    loop {
        match fs::symlink_metadata(cur) {
            Ok(meta) => {
                if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        format!(
                            "refusing to write under symlink or non-directory {}",
                            cur.display()
                        ),
                    ));
                }
                break;
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                to_create.push(cur.to_path_buf());
                match cur.parent() {
                    Some(parent) if !parent.as_os_str().is_empty() && parent != cur => {
                        cur = parent;
                    }
                    _ => break,
                }
            }
            Err(err) => return Err(err),
        }
    }
    for sub in to_create.into_iter().rev() {
        match fs::create_dir(&sub) {
            Ok(()) => {}
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {}
            Err(err) => return Err(err),
        }
        let meta = fs::symlink_metadata(&sub)?;
        if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "refusing to write under symlink or non-directory {}",
                    sub.display()
                ),
            ));
        }
    }
    Ok(())
}

fn write_atomic_nofollow(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if path.as_os_str().is_empty() || path.file_name().is_none() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "refusing to write directory or empty path {}",
                path.display()
            ),
        ));
    }
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        ensure_safe_dir_nofollow(parent)?;
    }
    check_regular_target_or_missing(path)?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let base = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("boot.js");
    let pid = std::process::id();
    let mut opened = None;
    for _ in 0..64u32 {
        let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let tmp = parent.join(format!(".{base}.tmp.{pid}.{seq}"));
        let mut opts = OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt as _;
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
            format!("failed allocating unique temp file for {}", path.display()),
        ));
    };
    let write_res = (|| -> io::Result<()> {
        let meta = file.metadata()?;
        if !meta.file_type().is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("temp file {} is not regular", tmp.display()),
            ));
        }
        file.write_all(bytes)?;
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

#[derive(Debug, PartialEq, Eq)]
enum BootCommand {
    Stdout,
    Out(PathBuf),
    Help,
    Version,
}

fn is_invisible_or_format(c: char) -> bool {
    matches!(
        c,
        '\u{00AD}'
            | '\u{034F}'
            | '\u{061C}'
            | '\u{115F}'..='\u{1160}'
            | '\u{17B4}'..='\u{17B5}'
            | '\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{3164}'
            | '\u{FE00}'..='\u{FE0F}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{FFF9}'..='\u{FFFB}'
            | '\u{E0000}'..='\u{E007F}'
    )
}

fn validate_out_path(raw: &str) -> Result<PathBuf, String> {
    if raw.trim().is_empty() {
        return Err("--out path must not be empty".to_owned());
    }
    if raw.starts_with('-') {
        return Err("--out path must not look like a flag".to_owned());
    }
    if raw.ends_with('/') || raw.ends_with('\\') {
        return Err("--out path must name a file, not a directory".to_owned());
    }
    if raw
        .chars()
        .any(|c| c.is_control() || is_invisible_or_format(c))
    {
        return Err("--out path contains forbidden control or invisible characters".to_owned());
    }
    let path = PathBuf::from(raw);
    if path.file_name().is_none() {
        return Err("--out path must include a file name".to_owned());
    }
    Ok(path)
}

fn parse_cli_args<I, S>(args: I) -> Result<BootCommand, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let items: Vec<String> = args.into_iter().map(|s| s.as_ref().to_owned()).collect();
    if items.is_empty() {
        return Ok(BootCommand::Stdout);
    }
    if items.len() == 1 {
        match items[0].as_str() {
            "-h" | "--help" => return Ok(BootCommand::Help),
            "-V" | "--version" => return Ok(BootCommand::Version),
            _ => {}
        }
    }
    let mut out: Option<PathBuf> = None;
    let mut i = 0;
    while i < items.len() {
        let arg = items[i].as_str();
        if arg == "--out" {
            if out.is_some() {
                return Err("duplicate --out flag".to_owned());
            }
            let Some(val) = items.get(i + 1) else {
                return Err("missing path after --out".to_owned());
            };
            out = Some(validate_out_path(val)?);
            i += 2;
        } else if let Some(val) = arg.strip_prefix("--out=") {
            if out.is_some() {
                return Err("duplicate --out flag".to_owned());
            }
            out = Some(validate_out_path(val)?);
            i += 1;
        } else {
            return Err("Usage: pn-arcade-boot [--out <path>]".to_owned());
        }
    }
    Ok(out.map_or(BootCommand::Stdout, BootCommand::Out))
}

fn main() -> ExitCode {
    match parse_cli_args(env::args().skip(1)) {
        Ok(BootCommand::Help) => {
            println!("Usage: pn-arcade-boot [--out <path>]");
            ExitCode::SUCCESS
        }
        Ok(BootCommand::Version) => {
            println!("pn-arcade-boot {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Ok(BootCommand::Stdout) => {
            print!("{}", pn_arcade::boot::render_boot_js());
            ExitCode::SUCCESS
        }
        Ok(BootCommand::Out(path)) => {
            let js = pn_arcade::boot::render_boot_js();
            if let Err(err) = write_atomic_nofollow(&path, js.as_bytes()) {
                eprintln!("ERROR: failed to write '{}': {err}", path.display());
                return ExitCode::FAILURE;
            }
            ExitCode::SUCCESS
        }
        Err(msg) => {
            eprintln!("ERROR: {msg}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn write_atomic_nofollow_writes_regular_file() -> io::Result<()> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir =
            std::env::temp_dir().join(format!("pn-arcade-boot-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&dir)?;
        let out = dir.join("boot.js");
        write_atomic_nofollow(&out, b"// ok\n")?;
        assert_eq!(fs::read(&out)?, b"// ok\n");
        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn write_atomic_nofollow_rejects_symlink_target() -> io::Result<()> {
        use std::os::unix::fs::symlink;

        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir =
            std::env::temp_dir().join(format!("pn-arcade-sym-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&dir)?;
        let victim = dir.join("victim.js");
        fs::write(&victim, "keep")?;
        let link = dir.join("boot.js");
        symlink(&victim, &link)?;
        assert!(write_atomic_nofollow(&link, b"overwrite").is_err());
        assert_eq!(fs::read_to_string(&victim)?, "keep");
        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn write_atomic_nofollow_rejects_symlink_ancestor_without_creating_subdirs() -> io::Result<()> {
        use std::os::unix::fs::symlink;

        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir =
            std::env::temp_dir().join(format!("pn-arcade-anc-{}-{nanos}", std::process::id()));
        let outside = dir.join("outside");
        fs::create_dir_all(&outside)?;
        let link = dir.join("link");
        symlink(&outside, &link)?;
        let escaped = link.join("nested").join("boot.js");
        assert!(write_atomic_nofollow(&escaped, b"// escape\n").is_err());
        assert!(!outside.join("nested").exists());
        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn write_atomic_nofollow_rejects_empty_and_directory_paths() -> io::Result<()> {
        assert!(write_atomic_nofollow(Path::new(""), b"x").is_err());
        assert!(write_atomic_nofollow(Path::new("."), b"x").is_err());
        assert!(write_atomic_nofollow(Path::new(".."), b"x").is_err());
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir =
            std::env::temp_dir().join(format!("pn-arcade-dir-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&dir)?;
        assert!(write_atomic_nofollow(&dir, b"x").is_err());
        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn parse_cli_args_validates_flags_and_paths() {
        assert_eq!(parse_cli_args(Vec::<&str>::new()), Ok(BootCommand::Stdout));
        assert_eq!(
            parse_cli_args(["--out", "target/arcade/boot.js"]),
            Ok(BootCommand::Out(PathBuf::from("target/arcade/boot.js")))
        );
        assert_eq!(
            parse_cli_args(["--out=target/arcade/boot.js"]),
            Ok(BootCommand::Out(PathBuf::from("target/arcade/boot.js")))
        );
        assert_eq!(parse_cli_args(["-h"]), Ok(BootCommand::Help));
        assert_eq!(parse_cli_args(["--help"]), Ok(BootCommand::Help));
        assert_eq!(parse_cli_args(["-V"]), Ok(BootCommand::Version));
        assert_eq!(parse_cli_args(["--version"]), Ok(BootCommand::Version));

        for bad in [
            &["--out"][..],
            &["--out", ""][..],
            &["--out", "   "][..],
            &["--out", "--other"][..],
            &["--out", "dir/"][..],
            &["--out", "dir\\"][..],
            &["--out", ".."][..],
            &["--out", "."][..],
            &["--out", "boot\n.js"][..],
            &["--out", "boot\u{202E}.js"][..],
            &["--out", "boot\u{FE0F}.js"][..],
            &["--out", "a.js", "--out", "b.js"][..],
            &["--out=a.js", "--out=b.js"][..],
            &["--unknown"][..],
            &["boot.js"][..],
        ] {
            assert!(
                parse_cli_args(bad).is_err(),
                "expected parse_cli_args to reject {bad:?}"
            );
        }
    }
}
