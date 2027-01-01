//! Emits build-time `boot.js` from `pn-arcade` layout constants.

mod boot_terminal;

use boot_terminal::{is_unsafe_cli_char, sanitize_terminal_text};
use std::env;
use std::ffi::OsString;
use std::fs::{self, OpenOptions};
use std::io::{self, Write as _};
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicU64, Ordering};

const MAX_CLI_ARGS: usize = 64;
const MAX_CLI_ARG_BYTES: usize = 4_096;
const MAX_BOOT_JS_BYTES: usize = 1024 * 1024;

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

fn is_symlink_or_reparse(meta: &fs::Metadata) -> bool {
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

fn check_regular_target_or_missing(path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if is_symlink_or_reparse(&meta) || !meta.file_type().is_file() {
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

fn reject_symlink_dir(dir: &Path) -> io::Result<()> {
    if is_system_root_symlink(dir) {
        let meta = fs::metadata(dir)?;
        if !meta.file_type().is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("refusing non-directory ancestor {}", dir.display()),
            ));
        }
    } else {
        let meta = fs::symlink_metadata(dir)?;
        if is_symlink_or_reparse(&meta) || !meta.file_type().is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "refusing symlink or non-directory ancestor {}",
                    dir.display()
                ),
            ));
        }
    }
    for ancestor in dir.ancestors().skip(1) {
        if ancestor.as_os_str().is_empty() || is_system_root_symlink(ancestor) {
            continue;
        }
        match fs::symlink_metadata(ancestor) {
            Ok(ameta) => {
                if is_symlink_or_reparse(&ameta) || !ameta.file_type().is_dir() {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        format!(
                            "refusing symlink or non-directory ancestor {}",
                            ancestor.display()
                        ),
                    ));
                }
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => continue,
            Err(err) => return Err(err),
        }
    }
    Ok(())
}

fn is_windows_reserved_segment(seg: &str) -> bool {
    if seg.is_empty()
        || seg.starts_with(' ')
        || seg.ends_with(['.', ' '])
        || seg.contains(':')
        || seg
            .chars()
            .any(|c| matches!(c, '<' | '>' | '|' | '?' | '*' | '"'))
    {
        return true;
    }
    let trimmed = seg.trim_end_matches(['.', ' ']);
    let stem = trimmed
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end_matches(' ');
    if stem.eq_ignore_ascii_case("CON")
        || stem.eq_ignore_ascii_case("PRN")
        || stem.eq_ignore_ascii_case("AUX")
        || stem.eq_ignore_ascii_case("NUL")
        || stem.eq_ignore_ascii_case("CONIN$")
        || stem.eq_ignore_ascii_case("CONOUT$")
    {
        return true;
    }
    let bytes = stem.as_bytes();
    if bytes.len() == 4
        && let Some(&last) = bytes.get(3)
        && last.is_ascii_digit()
    {
        let prefix = &stem[..3];
        return prefix.eq_ignore_ascii_case("COM") || prefix.eq_ignore_ascii_case("LPT");
    }
    false
}

fn has_windows_reserved_component(path: &Path) -> bool {
    for comp in path.components() {
        if let Component::Normal(seg) = comp
            && let Some(name) = seg.to_str()
            && name.split(['/', '\\']).any(is_windows_reserved_segment)
        {
            return true;
        }
    }
    false
}

fn collect_cli_args<I: IntoIterator<Item = OsString>>(raw: I) -> Result<Vec<String>, String> {
    let mut args = Vec::new();
    for item in raw {
        if args.len() >= MAX_CLI_ARGS {
            return Err(format!("Too many CLI arguments (max {MAX_CLI_ARGS})."));
        }
        if item.len() > MAX_CLI_ARG_BYTES {
            return Err(format!(
                "CLI argument exceeds {MAX_CLI_ARG_BYTES} byte limit."
            ));
        }
        let s = item
            .into_string()
            .map_err(|_| "CLI arguments must be valid UTF-8.".to_owned())?;
        if s.contains('\0') {
            return Err("CLI argument must not contain NUL byte.".to_owned());
        }
        args.push(s);
    }
    Ok(args)
}

fn ensure_safe_dir_nofollow(dir: &Path) -> io::Result<()> {
    if dir.as_os_str().is_empty() {
        return Ok(());
    }
    let mut to_create: Vec<PathBuf> = Vec::new();
    let mut cur = dir;
    loop {
        match fs::symlink_metadata(cur) {
            Ok(_) => {
                reject_symlink_dir(cur)?;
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
        reject_symlink_dir(&sub)?;
    }
    reject_symlink_dir(dir)
}

fn write_atomic_nofollow(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if bytes.len() > MAX_BOOT_JS_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "boot.js output exceeds 1 MiB safety cap",
        ));
    }
    if path.as_os_str().is_empty()
        || path.file_name().is_none()
        || has_windows_reserved_component(path)
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "refusing to write directory, empty, or reserved path {}",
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
    let pre_rename = (|| -> io::Result<()> {
        if let Some(p) = path.parent()
            && !p.as_os_str().is_empty()
        {
            reject_symlink_dir(p)?;
        }
        check_regular_target_or_missing(path)?;
        fs::rename(&tmp, path)
    })();
    if let Err(err) = pre_rename {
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

fn validate_out_path(raw: &str) -> Result<PathBuf, String> {
    if raw.trim().is_empty() {
        return Err("--out path must not be empty".to_owned());
    }
    if raw.len() > MAX_CLI_ARG_BYTES {
        return Err(format!("--out path exceeds {MAX_CLI_ARG_BYTES} byte limit"));
    }
    if raw.starts_with('-') {
        return Err("--out path must not look like a flag".to_owned());
    }
    if raw.ends_with('/') || raw.ends_with('\\') {
        return Err("--out path must name a file, not a directory".to_owned());
    }
    if raw.chars().any(is_unsafe_cli_char) {
        return Err("--out path contains forbidden control or invisible characters".to_owned());
    }
    let path = PathBuf::from(raw);
    if path.file_name().is_none() {
        return Err("--out path must include a file name".to_owned());
    }
    if has_windows_reserved_component(&path) {
        return Err("--out path uses a reserved device name".to_owned());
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
    let args = match collect_cli_args(env::args_os().skip(1)) {
        Ok(a) => a,
        Err(msg) => {
            eprintln!("ERROR: {}", sanitize_terminal_text(&msg));
            return ExitCode::from(2);
        }
    };
    match parse_cli_args(args) {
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
                eprintln!(
                    "ERROR: {}",
                    sanitize_terminal_text(&format!("failed to write '{}': {err}", path.display()))
                );
                return ExitCode::FAILURE;
            }
            ExitCode::SUCCESS
        }
        Err(msg) => {
            eprintln!("ERROR: {}", sanitize_terminal_text(&msg));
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
            &["--out", "boot\u{E0100}.js"][..],
            &["--out", "CON"][..],
            &["--out", "NUL.js"][..],
            &["--out", "COM1"][..],
            &["--out", "LPT9"][..],
            &["--out", "CONIN$"][..],
            &["--out", "CONOUT$"][..],
            &["--out", "boot.js."][..],
            &["--out", "boot.js "][..],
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
        let oversized = "a".repeat(MAX_CLI_ARG_BYTES + 1);
        assert!(parse_cli_args(["--out", oversized.as_str()]).is_err());
    }

    #[test]
    fn collect_cli_args_enforces_bounds_nul_and_utf8() {
        let too_many: Vec<OsString> = (0..=MAX_CLI_ARGS)
            .map(|i| OsString::from(i.to_string()))
            .collect();
        assert!(collect_cli_args(too_many).is_err());

        let too_long = vec![OsString::from("a".repeat(MAX_CLI_ARG_BYTES + 1))];
        assert!(collect_cli_args(too_long).is_err());

        assert!(collect_cli_args(vec![OsString::from("bad\0arg")]).is_err());

        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStringExt as _;
            let bad = vec![OsString::from_vec(vec![0xFF, 0xFE])];
            assert!(collect_cli_args(bad).is_err());
        }
    }

    #[test]
    fn write_atomic_nofollow_rejects_windows_reserved_paths() {
        assert!(write_atomic_nofollow(Path::new("CON"), b"x").is_err());
        assert!(write_atomic_nofollow(Path::new("CONIN$"), b"x").is_err());
        assert!(write_atomic_nofollow(Path::new("CONOUT$"), b"x").is_err());
    }

    #[test]
    fn sanitize_terminal_text_strips_escapes_bidi_and_secrets() {
        let hostile = "\x1b[31merr\x1b[0m \x1b]0;title\x07 \u{202E}Bearer secret123 ghp_abc123 token=xyz https://user:pw@host.test/a";
        let clean = sanitize_terminal_text(hostile);
        assert!(!clean.contains('\x1b'), "ANSI CSI/OSC leaked: {clean:?}");
        assert!(!clean.contains('\u{202E}'), "BiDi leaked: {clean:?}");
        assert!(!clean.contains("title"), "OSC title leaked: {clean:?}");
        assert!(!clean.contains("secret123"), "Bearer leaked: {clean:?}");
        assert!(!clean.contains("ghp_abc123"), "ghp_ leaked: {clean:?}");
        assert!(!clean.contains("xyz"), "token leaked: {clean:?}");
        assert!(!clean.contains("user:pw"), "userinfo leaked: {clean:?}");
        assert!(
            clean.contains("[REDACTED:K-INV-12]"),
            "missing tag: {clean:?}"
        );
        for (raw, leak) in [
            ("gh\x1bp_topsecret123", "topsecret123"),
            ("SRX-SEC\x1bRET:srxleak001", "srxleak001"),
            ("gh\x1b[p_barecsi456", "barecsi456"),
            ("gh\u{009B}p_c1split789", "c1split789"),
            ("sk\x1b[-ant-secret789", "secret789"),
            ("sk\x1b[-proj-secret789", "secret789"),
            ("SRX\x1b[-SECRET:topsecret", "topsecret"),
            ("SRX-SECRET\x1b[:topsecret", "topsecret"),
            (
                "\x1b[-----BEGIN PRIVATE KEY-----\nMIIE_secret_body\n-----END PRIVATE KEY-----",
                "MIIE_secret_body",
            ),
            ("sk\u{009B}-ant-secret789", "secret789"),
            ("ghp_abc\x1b[31;1mdef999", "def999"),
        ] {
            let out = sanitize_terminal_text(raw);
            assert!(
                !out.contains(leak)
                    && !out.contains("PRIVATE KEY")
                    && !out.contains('\x1b')
                    && out.contains("[REDACTED:K-INV-12]"),
                "leaked canary for {raw:?}: {out:?}"
            );
        }
        assert_eq!(
            sanitize_terminal_text("\x1b[31merr: ghp_plain111 and gh\x1bp_split222\x1b[0m"),
            "err: [REDACTED:K-INV-12] and [REDACTED:K-INV-12]"
        );
        assert_eq!(
            sanitize_terminal_text("\x1b[H\x1b[2J\x1b[31mhello\x1b[0m"),
            "hello"
        );
        for (raw, leak) in [
            (
                "Authorization: -----BEGIN PRIVATE KEY-----\nMIIE_kv_pem\n-----END PRIVATE KEY-----",
                "MIIE_kv_pem",
            ),
            (
                "password=-----BEGIN PRIVATE KEY-----\nMIIE_pw_pem\n-----END PRIVATE KEY-----",
                "MIIE_pw_pem",
            ),
            ("https://user\x1b[31m:pw@host.test/a", "pw@"),
            ("https:\x1b[31m//user:splitpw@host.test/a", "splitpw"),
            ("err: gh\x1bp_m40one \x1b[31;ghp_m40two", "m40one"),
            ("err: gh\x1bp_m40one \x1b[31;ghp_m40two", "m40two"),
            ("err: gh\x1b[p_m40bare \x1b[31;ghp_m40tail", "m40bare"),
            ("err: sk\x1b[-ant-m40ant \x1b[31;ghp_m40tail2", "m40ant"),
            ("err: SRX-SECRET\x1b[:m40col \x1b[31;ghp_m40tail3", "m40col"),
            (
                "err: ghp_abc\x1b[31;1mm40semi \x1b[31;ghp_m40tail4",
                "m40semi",
            ),
            (
                "err: ht\x1b[31mtps://alice:m40urlpw@host.test/a \x1b[31;ghp_m40tail5",
                "m40urlpw",
            ),
        ] {
            let out = sanitize_terminal_text(raw);
            assert!(
                !out.contains(leak)
                    && !out.contains("PRIVATE KEY")
                    && !out.contains('\x1b')
                    && out.contains("[REDACTED:K-INV-12]"),
                "leaked {leak:?} in {out:?} for {raw:?}"
            );
        }
        for bad in [
            "COM0",
            "LPT0.js",
            "CON .js",
            " out.js",
            "out*.js",
            "out?.js",
            "out|a.js",
            "out\"a.js",
            "out<a.js",
            "out>a.js",
        ] {
            assert!(
                has_windows_reserved_component(Path::new(bad)),
                "expected reserved/illegal rejection for {bad:?}"
            );
        }
    }
}
