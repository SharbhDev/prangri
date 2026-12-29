//! Zero-dependency pure-Rust release pipeline for Prangri (`dist`, `smoke`, `assemble`, `verify`).

use crate::sha256::sha256_file;
use std::collections::BTreeMap;
use std::env;
use std::fs::{self, DirEntry, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const REPO_URL: &str = "https://github.com/Tantrh/prangri";
const PENDING: &str = "<SHA256_PENDING>";
const RELEASE_BINS: &[&str] = &["srx-sbc", "srx-gui"];
pub const PUBLISH_ORDER: &[&str] = &[
    "pn-core",
    "pn-layout",
    "pn-sbc",
    "pn-platform",
    "pn-render",
    "pn-seam",
    "pn-web",
    "pn-widgets",
    "pn-desktop",
    "pn-kit",
];
const STANDALONE_PUBLISH_CRATES: &[&str] = &["pn-desktop", "pn-kit"];
const DESKTOP_RELEASE_BIN: &str = "pn-gui";
const MAX_RELEASE_META_BYTES: u64 = 4 * 1024 * 1024;
const MAX_DIR_ENTRIES: usize = 4096;

fn cargo_target_dir(default: PathBuf) -> PathBuf {
    env::var_os("CARGO_TARGET_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or(default)
}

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
        0o100000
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

fn is_real_dir(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| !m.file_type().is_symlink() && m.file_type().is_dir())
}

fn is_real_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| !m.file_type().is_symlink() && m.file_type().is_file())
}

fn reject_symlink_or_nonfile(path: &Path) -> Result<(), String> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if meta.file_type().is_symlink() || !meta.file_type().is_file() {
                return Err(format!(
                    "path '{}' must be a regular non-symlink file",
                    path.display()
                ));
            }
            Ok(())
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("failed inspecting '{}': {e}", path.display())),
    }
}

fn open_regular_nofollow(path: &Path) -> Result<fs::File, String> {
    let meta = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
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
    if !fmeta.file_type().is_file() {
        return Err(format!("path '{}' is not a regular file", path.display()));
    }
    Ok(file)
}

fn read_regular_utf8_capped(path: &Path, max_bytes: u64) -> Result<String, String> {
    let file = open_regular_nofollow(path)?;
    let fmeta = file.metadata().map_err(|e| e.to_string())?;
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
    if (buf.len() as u64) > max_bytes {
        return Err(format!(
            "file '{}' exceeds {max_bytes} byte limit",
            path.display()
        ));
    }
    String::from_utf8(buf).map_err(|e| format!("invalid UTF-8 in '{}': {e}", path.display()))
}

fn write_atomic_nofollow(path: &Path, bytes: &[u8]) -> Result<(), String> {
    static TMP_SEQ: AtomicU64 = AtomicU64::new(0);
    reject_symlink_or_nonfile(path)?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let fname = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("release");
    let pid = std::process::id();
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = parent.join(format!(".{fname}.tmp.{pid}.{seq}"));

    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(unix_o_nofollow() | unix_o_nonblock());
    }
    let mut file = opts
        .open(&tmp)
        .map_err(|e| format!("failed creating temp file '{}': {e}", tmp.display()))?;
    if let Err(e) = file.write_all(bytes).and_then(|()| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(&tmp);
        return Err(format!("failed writing temp file '{}': {e}", tmp.display()));
    }
    drop(file);

    if let Err(e) = reject_symlink_or_nonfile(path) {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("failed replacing '{}': {e}", path.display()));
    }
    Ok(())
}

fn read_dir_bounded(dir: &Path, max_entries: usize) -> Result<Vec<DirEntry>, String> {
    if !is_real_dir(dir) {
        return Err(format!(
            "directory '{}' must be a regular non-symlink directory",
            dir.display()
        ));
    }
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| format!("Cannot read {}: {e}", dir.display()))? {
        if out.len() >= max_entries {
            return Err(format!(
                "Directory {} exceeds {max_entries} entry limit",
                dir.display()
            ));
        }
        let entry = entry.map_err(|e| format!("Cannot iterate {}: {e}", dir.display()))?;
        out.push(entry);
    }
    out.sort_by_key(DirEntry::file_name);
    Ok(out)
}

fn is_safe_artifact_filename(name: &str) -> bool {
    if name.is_empty() || name.contains('/') || name.contains('\\') || name.contains('\0') {
        return false;
    }
    let mut comps = Path::new(name).components();
    matches!(comps.next(), Some(Component::Normal(_))) && comps.next().is_none()
}

pub fn channel_for_version(version: &str) -> &'static str {
    if version.contains("-alpha.") {
        "alpha"
    } else if version.contains("-beta.") {
        "beta"
    } else if version.contains("-rc.") {
        "rc"
    } else {
        "stable"
    }
}

pub fn run(repo_root: &Path, args: &[String]) -> Result<(), String> {
    let Some(sub) = args.first().map(String::as_str) else {
        print_usage();
        return Err("Missing release subcommand.".to_owned());
    };
    match sub {
        "dist" => cmd_dist(repo_root, &args[1..]),
        "smoke" => cmd_smoke(&args[1..]),
        "assemble" => cmd_assemble(repo_root, &args[1..]),
        "verify" => cmd_verify(&args[1..]),
        "publish-check" => cmd_publish_check(repo_root, &args[1..]),
        "-h" | "--help" | "help" => {
            print_usage();
            Ok(())
        }
        other => {
            print_usage();
            Err(format!("Unknown release subcommand '{other}'."))
        }
    }
}

fn print_usage() {
    println!("Usage: cargo xtask release <dist|smoke|assemble|verify|publish-check> [args]");
    println!("  dist --triple <t> [--profile dist|release] [--out <dir>]");
    println!("  smoke --archive <path>");
    println!("  assemble [--out <dir>]");
    println!("  verify [--out <dir>] [--signers <path> --principal <id>]");
    println!("  publish-check [--package-list]");
}

fn next_val<'a>(args: &'a [String], idx: &mut usize, flag: &str) -> Result<&'a str, String> {
    *idx += 1;
    args.get(*idx)
        .map(String::as_str)
        .ok_or_else(|| format!("{flag} requires a value."))
}

fn resolve_abs(path: &Path) -> Result<PathBuf, String> {
    if path.is_absolute() {
        return Ok(path.to_path_buf());
    }
    let cwd = env::current_dir().map_err(|e| format!("Cannot read cwd: {e}"))?;
    Ok(cwd.join(path))
}

fn is_bidi_control(c: char) -> bool {
    matches!(
        c,
        '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
    )
}

fn validate_version(version: &str) -> Result<(), String> {
    if version.is_empty()
        || version
            .chars()
            .any(|c| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+')))
    {
        return Err(format!("Invalid release version '{version}'."));
    }
    Ok(())
}

fn validate_triple(triple: &str) -> Result<(), String> {
    if triple.is_empty()
        || triple.starts_with('-')
        || triple
            .chars()
            .any(|c| !(c.is_ascii_alphanumeric() || matches!(c, '-' | '_')))
    {
        return Err(format!("Invalid target triple '{triple}'."));
    }
    Ok(())
}

fn run_cmd(mut cmd: Command, label: &str) -> Result<(), String> {
    let status = cmd
        .status()
        .map_err(|e| format!("Failed to execute {label}: {e}"))?;
    if !status.success() {
        return Err(format!("{label} exited with status {status}."));
    }
    Ok(())
}

fn host_triple() -> String {
    match (env::consts::ARCH, env::consts::OS) {
        ("aarch64", "macos") => "aarch64-apple-darwin".to_owned(),
        ("x86_64", "macos") => "x86_64-apple-darwin".to_owned(),
        ("x86_64", "linux") => "x86_64-unknown-linux-gnu".to_owned(),
        ("aarch64", "linux") => "aarch64-unknown-linux-gnu".to_owned(),
        ("x86_64", "windows") => "x86_64-pc-windows-msvc".to_owned(),
        ("aarch64", "windows") => "aarch64-pc-windows-msvc".to_owned(),
        (a, o) => format!("{a}-unknown-{o}"),
    }
}

fn copy_exec(src: &Path, dst: &Path, is_win: bool) -> Result<(), String> {
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Cannot create {}: {e}", parent.display()))?;
    }
    fs::copy(src, dst)
        .map_err(|e| format!("Cannot copy {} -> {}: {e}", src.display(), dst.display()))?;
    #[cfg(unix)]
    if !is_win {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(dst)
            .map_err(|e| format!("Cannot stat {}: {e}", dst.display()))?
            .permissions();
        perms.set_mode(0o755);
        fs::set_permissions(dst, perms)
            .map_err(|e| format!("Cannot chmod {}: {e}", dst.display()))?;
    }
    #[cfg(not(unix))]
    let _ = is_win;
    Ok(())
}

/// Every tracked C11 ABI header that release bundles ship, in
/// `.srx/abi-golden.yaml` order. Bundles install each one flat under
/// `include/prangri/<file name>`.
pub const SHIPPED_ABI_HEADERS: &[&str] = &[
    "wave2/layout/abi/layout.h",
    "wave2/platform/abi/platform.h",
    "wave2/render/abi/render.h",
    "wave2/runtime/abi/runtime.h",
    "wave2/sbc/abi/sbc.h",
    "wave2/seam/abi/seam.h",
    "wave2/slab/abi/slab.h",
    "wave2/text/abi/text.h",
    "wave2/web/abi/web.h",
    "wave2/widgets/abi/widgets.h",
    "wave3/pn_core/abi/pn_core.h",
    "wave3/pn_diff/abi/pn_diff.h",
    "wave3/pn_layout/abi/pn_layout.h",
    "wave3/pn_platform/abi/pn_platform.h",
    "wave3/pn_render/abi/pn_render.h",
    "wave3/pn_sbc/abi/pn_sbc.h",
    "wave3/pn_seam/abi/pn_seam.h",
    "wave3/pn_shell/abi/pn_shell.h",
    "wave3/pn_web/abi/pn_web.h",
    "wave3/pn_widgets/abi/pn_widgets.h",
];

fn header_file_name(rel: &str) -> &str {
    rel.rsplit('/').next().unwrap_or(rel)
}

/// Copy every entry of [`SHIPPED_ABI_HEADERS`] into `include_dst`.
/// Fail closed when a header is missing or is not a regular file.
pub fn copy_abi_headers(repo_root: &Path, include_dst: &Path) -> Result<usize, String> {
    let missing: Vec<&str> = SHIPPED_ABI_HEADERS
        .iter()
        .copied()
        .filter(|rel| !is_real_file(&repo_root.join(rel)))
        .collect();
    if !missing.is_empty() {
        return Err(format!(
            "Missing shipped ABI header(s): {}.",
            missing.join(", ")
        ));
    }
    fs::create_dir_all(include_dst)
        .map_err(|e| format!("Cannot create {}: {e}", include_dst.display()))?;
    for rel in SHIPPED_ABI_HEADERS {
        let src = repo_root.join(rel);
        let dst = include_dst.join(header_file_name(rel));
        fs::copy(&src, &dst)
            .map_err(|e| format!("Cannot copy {} -> {}: {e}", src.display(), dst.display()))?;
    }
    Ok(SHIPPED_ABI_HEADERS.len())
}

/// Verify that `<bundle_root>/include/prangri/` holds exactly the
/// [`SHIPPED_ABI_HEADERS`] file names.
pub fn check_shipped_headers(bundle_root: &Path) -> Result<(), String> {
    let inc = bundle_root.join("include/prangri");
    let mut errors = Vec::new();
    for rel in SHIPPED_ABI_HEADERS {
        let name = header_file_name(rel);
        if !is_real_file(&inc.join(name)) {
            errors.push(format!("missing header 'include/prangri/{name}'"));
        }
    }
    if is_real_dir(&inc) {
        for entry in read_dir_bounded(&inc, MAX_DIR_ENTRIES)? {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !SHIPPED_ABI_HEADERS
                .iter()
                .any(|rel| header_file_name(rel) == name)
            {
                errors.push(format!("unexpected entry 'include/prangri/{name}'"));
            }
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "Bundle header set mismatch: {}.",
            errors.join("; ")
        ))
    }
}

/// File name of the toolchain record inside each release bundle.
pub const TOOLCHAIN_RECORD_FILE: &str = "TOOLCHAIN.txt";

/// Toolchain record for one bundle: `cargo xtask toolchain record` plus the target triple.
pub fn bundle_toolchain_record(repo_root: &Path, triple: &str) -> Result<String, String> {
    validate_triple(triple)?;
    let mut text = crate::toolchain::record(repo_root)?;
    text.push_str(&format!("target_triple: \"{triple}\"\n"));
    Ok(text)
}

/// Verify that a bundle carries a toolchain record with the required keys.
pub fn check_bundle_toolchain_record(bundle_root: &Path) -> Result<(), String> {
    let path = bundle_root.join(TOOLCHAIN_RECORD_FILE);
    let text = read_regular_utf8_capped(&path, MAX_RELEASE_META_BYTES)
        .map_err(|e| format!("missing or unreadable {TOOLCHAIN_RECORD_FILE}: {e}"))?;
    let missing: Vec<&str> = [
        "rust_pinned: \"",
        "rustc: \"",
        "cargo: \"",
        "target_triple: \"",
    ]
    .into_iter()
    .filter(|key| !text.lines().any(|l| l.starts_with(key)))
    .collect();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{TOOLCHAIN_RECORD_FILE} lacks key(s): {}.",
            missing.join(", ")
        ))
    }
}

fn create_tar_gz(stage: &Path, out_file: &Path) -> Result<(), String> {
    let abs_out = resolve_abs(out_file)?;
    let abs_stage = resolve_abs(stage)?;
    let mut cmd = Command::new("tar");
    cmd.arg("-czf")
        .arg(&abs_out)
        .arg("-C")
        .arg(&abs_stage)
        .arg(".");
    run_cmd(cmd, "tar")
}

fn create_zip(stage: &Path, out_file: &Path) -> Result<(), String> {
    let abs_out = resolve_abs(out_file)?;
    let abs_stage = resolve_abs(stage)?;
    if abs_out.exists() {
        let _ = fs::remove_file(&abs_out);
    }
    if cfg!(windows) {
        let src_glob = abs_stage.join("*");
        let mut cmd = Command::new("pwsh");
        cmd.env("SRX_ZIP_SRC", &src_glob)
            .env("SRX_ZIP_DST", &abs_out)
            .args([
                "-NoProfile",
                "-Command",
                "Compress-Archive -Path $env:SRX_ZIP_SRC -DestinationPath $env:SRX_ZIP_DST -Force",
            ]);
        run_cmd(cmd, "pwsh Compress-Archive")
    } else {
        let mut cmd = Command::new("zip");
        cmd.current_dir(&abs_stage)
            .arg("-rq")
            .arg(&abs_out)
            .arg(".");
        run_cmd(cmd, "zip")
    }
}

fn cmd_dist(repo_root: &Path, args: &[String]) -> Result<(), String> {
    let version = crate::read_version(repo_root)?;
    validate_version(&version)?;
    let mut triples: Vec<String> = Vec::new();
    let mut profile = "dist".to_owned();
    let mut out_dir = repo_root.join("dist").join(format!("v{version}"));
    let mut dry_run = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--triple" => {
                let raw = next_val(args, &mut i, "--triple")?;
                validate_triple(raw)?;
                triples.push(raw.to_owned());
            }
            "--profile" => {
                let raw = next_val(args, &mut i, "--profile")?;
                if !matches!(raw, "dist" | "release") {
                    return Err(format!("Invalid --profile '{raw}'. Use dist or release."));
                }
                profile = raw.to_owned();
            }
            "--out" => {
                let raw = next_val(args, &mut i, "--out")?;
                out_dir = resolve_abs(Path::new(raw))?;
            }
            "--dry-run" => dry_run = true,
            other => return Err(format!("Unknown release dist argument '{other}'.")),
        }
        i += 1;
    }

    if triples.is_empty() {
        triples.push(host_triple());
    }
    if dry_run {
        println!(
            "[prangri dist v{version}] dry-run profile={profile} out={} triples={}",
            out_dir.display(),
            triples.join(", ")
        );
        return Ok(());
    }

    fs::create_dir_all(&out_dir)
        .map_err(|e| format!("Cannot create {}: {e}", out_dir.display()))?;
    let host = host_triple();

    for triple in &triples {
        let is_musl = triple.contains("-linux-musl");
        let is_win = triple.contains("windows");
        let use_zig = is_musl || (triple.contains("-linux-gnu") && triple != &host);

        let mut cmd = Command::new("cargo");
        cmd.current_dir(repo_root);
        if use_zig {
            cmd.arg("zigbuild");
        } else {
            cmd.arg("build");
        }
        if profile == "release" {
            cmd.arg("--release");
        } else {
            cmd.args(["--profile", &profile]);
        }
        cmd.args(["--target", triple]);
        for bin in RELEASE_BINS {
            cmd.args(["--bin", bin]);
        }
        run_cmd(
            cmd,
            if use_zig {
                "cargo zigbuild"
            } else {
                "cargo build"
            },
        )?;

        if !is_musl {
            let mut desktop_cmd = Command::new("cargo");
            desktop_cmd.current_dir(repo_root);
            if use_zig {
                desktop_cmd.arg("zigbuild");
            } else {
                desktop_cmd.arg("build");
            }
            desktop_cmd.args(["--manifest-path", "crates/pn-desktop/Cargo.toml"]);
            if profile == "release" {
                desktop_cmd.arg("--release");
            } else {
                desktop_cmd.args(["--profile", &profile]);
            }
            desktop_cmd.args(["--target", triple, "--bin", DESKTOP_RELEASE_BIN]);
            run_cmd(
                desktop_cmd,
                if use_zig {
                    "cargo zigbuild pn-gui"
                } else {
                    "cargo build pn-gui"
                },
            )?;
        }

        let bin_dir = cargo_target_dir(repo_root.join("target"))
            .join(triple)
            .join(&profile);
        let stage = out_dir.join(format!("stage-{triple}"));
        if stage.exists() {
            let _ = fs::remove_dir_all(&stage);
        }
        fs::create_dir_all(&stage)
            .map_err(|e| format!("Cannot create {}: {e}", stage.display()))?;

        for bin in RELEASE_BINS {
            let name = if is_win {
                format!("{bin}.exe")
            } else {
                (*bin).to_owned()
            };
            let dst = if is_win {
                stage.join(&name)
            } else {
                stage.join("bin").join(&name)
            };
            copy_exec(&bin_dir.join(&name), &dst, is_win)?;
        }

        if !is_musl {
            let desktop_bin_dir = cargo_target_dir(repo_root.join("crates/pn-desktop/target"))
                .join(triple)
                .join(&profile);
            let name = if is_win {
                format!("{DESKTOP_RELEASE_BIN}.exe")
            } else {
                DESKTOP_RELEASE_BIN.to_owned()
            };
            let dst = if is_win {
                stage.join(&name)
            } else {
                stage.join("bin").join(&name)
            };
            copy_exec(&desktop_bin_dir.join(&name), &dst, is_win)?;
        }

        let _ = copy_abi_headers(repo_root, &stage.join("include/prangri"))?;
        for doc in ["LICENSE", "NOTICE", "README.md"] {
            let p = repo_root.join(doc);
            if p.is_file() {
                fs::copy(&p, stage.join(doc)).map_err(|e| format!("Cannot copy {doc}: {e}"))?;
            }
        }
        fs::write(
            stage.join(TOOLCHAIN_RECORD_FILE),
            bundle_toolchain_record(repo_root, triple)?,
        )
        .map_err(|e| format!("Cannot write {TOOLCHAIN_RECORD_FILE}: {e}"))?;

        let archive_path = if is_win {
            let path = out_dir.join(format!("prangri-v{version}-{triple}.zip"));
            create_zip(&stage, &path)?;
            path
        } else {
            let path = out_dir.join(format!("prangri-v{version}-{triple}.tar.gz"));
            create_tar_gz(&stage, &path)?;
            path
        };
        let _ = fs::remove_dir_all(&stage);
        println!("OK: built {}", archive_path.display());
    }
    Ok(())
}

fn validate_archive_entry_path(entry: &str) -> Result<(), String> {
    if entry.is_empty() || entry.chars().any(|c| c.is_control() || is_bidi_control(c)) {
        return Err(format!("Unsafe archive entry path: '{entry}'"));
    }
    if entry.starts_with('/') || entry.starts_with('\\') {
        return Err(format!("Unsafe absolute archive path: '{entry}'"));
    }
    let bytes = entry.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return Err(format!("Unsafe drive-prefixed archive path: '{entry}'"));
    }
    if entry.split(['/', '\\']).any(|seg| seg == "..") {
        return Err(format!("Unsafe parent traversal in archive: '{entry}'"));
    }
    Ok(())
}

fn validate_tar_entries(archive: &Path) -> Result<(), String> {
    let out = Command::new("tar")
        .arg("-tzf")
        .arg(archive)
        .output()
        .map_err(|e| format!("Failed to list tar archive: {e}"))?;
    if !out.status.success() {
        return Err(format!("tar -tzf failed for {}", archive.display()));
    }
    let listing = String::from_utf8_lossy(&out.stdout);
    let mut entry_count = 0usize;
    for raw in listing.lines() {
        let entry = raw.trim();
        if entry.is_empty() {
            continue;
        }
        entry_count += 1;
        if entry_count > MAX_DIR_ENTRIES {
            return Err(format!(
                "Archive {} exceeds {MAX_DIR_ENTRIES} entry limit",
                archive.display()
            ));
        }
        validate_archive_entry_path(entry)?;
    }

    let verbose = Command::new("tar")
        .arg("-tvzf")
        .arg(archive)
        .output()
        .map_err(|e| format!("Failed to inspect tar archive entries: {e}"))?;
    if !verbose.status.success() {
        return Err(format!("tar -tvzf failed for {}", archive.display()));
    }
    let details = String::from_utf8_lossy(&verbose.stdout);
    for raw in details.lines() {
        if raw.trim().is_empty() {
            continue;
        }
        match raw.as_bytes().first() {
            Some(b'-' | b'd') => {}
            _ => {
                return Err(format!(
                    "Unsafe non-regular entry in tar archive '{}': '{raw}'",
                    archive.display()
                ));
            }
        }
    }
    Ok(())
}

fn read_le_u16(bytes: &[u8], offset: usize) -> Option<u16> {
    let end = offset.checked_add(2)?;
    let slice = bytes.get(offset..end)?;
    Some(u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_le_u32(bytes: &[u8], offset: usize) -> Option<u32> {
    let end = offset.checked_add(4)?;
    let slice = bytes.get(offset..end)?;
    Some(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn validate_zip_central_directory(cd: &[u8], expected_entries: usize) -> Result<(), String> {
    if expected_entries > MAX_DIR_ENTRIES {
        return Err(format!("ZIP archive exceeds {MAX_DIR_ENTRIES} entry limit"));
    }
    let mut cursor = 0usize;
    for idx in 0..expected_entries {
        let header_end = cursor
            .checked_add(46)
            .ok_or_else(|| "ZIP central directory offset overflow.".to_owned())?;
        let sig = cd
            .get(cursor..cursor.saturating_add(4))
            .ok_or_else(|| format!("Truncated ZIP central directory entry {}.", idx + 1))?;
        if sig != [0x50, 0x4b, 0x01, 0x02] || header_end > cd.len() {
            return Err(format!(
                "Invalid ZIP central directory signature at entry {}.",
                idx + 1
            ));
        }
        let version_made_by =
            read_le_u16(cd, cursor + 4).ok_or_else(|| "Truncated ZIP entry header.".to_owned())?;
        let name_len = usize::from(
            read_le_u16(cd, cursor + 28).ok_or_else(|| "Truncated ZIP entry header.".to_owned())?,
        );
        let extra_len = usize::from(
            read_le_u16(cd, cursor + 30).ok_or_else(|| "Truncated ZIP entry header.".to_owned())?,
        );
        let comment_len = usize::from(
            read_le_u16(cd, cursor + 32).ok_or_else(|| "Truncated ZIP entry header.".to_owned())?,
        );
        let ext_attrs =
            read_le_u32(cd, cursor + 38).ok_or_else(|| "Truncated ZIP entry header.".to_owned())?;

        let name_end = header_end
            .checked_add(name_len)
            .ok_or_else(|| "ZIP entry name length overflow.".to_owned())?;
        let next = name_end
            .checked_add(extra_len)
            .and_then(|v| v.checked_add(comment_len))
            .ok_or_else(|| "ZIP entry size overflow.".to_owned())?;
        let name_bytes = cd
            .get(header_end..name_end)
            .ok_or_else(|| format!("Truncated ZIP entry name at entry {}.", idx + 1))?;
        if next > cd.len() {
            return Err(format!("Truncated ZIP entry payload at entry {}.", idx + 1));
        }
        let name = std::str::from_utf8(name_bytes)
            .map_err(|e| format!("Invalid UTF-8 in ZIP entry name: {e}"))?;
        validate_archive_entry_path(name)?;

        let made_by_os = (version_made_by >> 8) as u8;
        if made_by_os == 3 {
            let file_type = (ext_attrs >> 16) & 0o170000;
            if file_type != 0 && file_type != 0o100000 && file_type != 0o040000 {
                return Err(format!(
                    "Unsafe non-regular Unix entry in ZIP archive: '{name}'"
                ));
            }
        }
        cursor = next;
    }
    Ok(())
}

fn validate_zip_entries(archive: &Path) -> Result<(), String> {
    let mut file = open_regular_nofollow(archive)
        .map_err(|e| format!("Cannot open ZIP archive {}: {e}", archive.display()))?;
    let file_len = file
        .metadata()
        .map_err(|e| format!("Cannot stat ZIP archive {}: {e}", archive.display()))?
        .len();
    if file_len < 22 {
        return Err(format!("ZIP archive {} is too short.", archive.display()));
    }
    let tail_u64 = file_len.min(65_557);
    let tail_len =
        usize::try_from(tail_u64).map_err(|_| "ZIP tail buffer size overflow.".to_owned())?;
    file.seek(SeekFrom::Start(file_len - tail_u64))
        .map_err(|e| format!("Cannot seek ZIP archive {}: {e}", archive.display()))?;
    let mut tail = vec![0u8; tail_len];
    file.read_exact(&mut tail)
        .map_err(|e| format!("Cannot read ZIP tail {}: {e}", archive.display()))?;

    let mut eocd_pos: Option<usize> = None;
    let mut pos = tail.len().saturating_sub(22);
    loop {
        if tail.get(pos..pos.saturating_add(4)) == Some(&[0x50, 0x4b, 0x05, 0x06])
            && let Some(comment_len) = read_le_u16(&tail, pos + 20)
            && pos
                .checked_add(22)
                .and_then(|v| v.checked_add(usize::from(comment_len)))
                == Some(tail.len())
        {
            eocd_pos = Some(pos);
            break;
        }
        if pos == 0 {
            break;
        }
        pos -= 1;
    }
    let eocd = eocd_pos.ok_or_else(|| {
        format!(
            "ZIP archive {} missing end-of-central-directory record.",
            archive.display()
        )
    })?;
    let total_entries =
        read_le_u16(&tail, eocd + 10).ok_or_else(|| "Truncated ZIP EOCD record.".to_owned())?;
    let cd_size =
        read_le_u32(&tail, eocd + 12).ok_or_else(|| "Truncated ZIP EOCD record.".to_owned())?;
    let cd_offset =
        read_le_u32(&tail, eocd + 16).ok_or_else(|| "Truncated ZIP EOCD record.".to_owned())?;
    if total_entries == u16::MAX || cd_size == u32::MAX || cd_offset == u32::MAX {
        return Err("ZIP64 archives are not supported by release smoke validation.".to_owned());
    }
    let cd_size_u64 = u64::from(cd_size);
    let cd_offset_u64 = u64::from(cd_offset);
    if cd_size_u64 > MAX_RELEASE_META_BYTES {
        return Err(format!(
            "ZIP central directory exceeds {MAX_RELEASE_META_BYTES} byte limit."
        ));
    }
    let cd_end = cd_offset_u64
        .checked_add(cd_size_u64)
        .ok_or_else(|| "ZIP central directory range overflow.".to_owned())?;
    if cd_end > file_len {
        return Err("ZIP central directory extends past end of file.".to_owned());
    }
    let cd_len = usize::try_from(cd_size_u64)
        .map_err(|_| "ZIP central directory size overflow.".to_owned())?;
    file.seek(SeekFrom::Start(cd_offset_u64))
        .map_err(|e| format!("Cannot seek ZIP central directory: {e}"))?;
    let mut cd = vec![0u8; cd_len];
    file.read_exact(&mut cd)
        .map_err(|e| format!("Cannot read ZIP central directory: {e}"))?;
    validate_zip_central_directory(&cd, usize::from(total_entries))
}

fn cmd_smoke(args: &[String]) -> Result<(), String> {
    let mut archive: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--archive" => {
                archive = Some(resolve_abs(Path::new(next_val(
                    args,
                    &mut i,
                    "--archive",
                )?))?);
            }
            other => return Err(format!("Unknown release smoke argument '{other}'.")),
        }
        i += 1;
    }
    let archive_path =
        archive.ok_or_else(|| "Usage: cargo xtask release smoke --archive <path>".to_owned())?;
    let meta = fs::symlink_metadata(&archive_path)
        .map_err(|e| format!("Cannot stat {}: {e}", archive_path.display()))?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err("Smoke archive must be a regular non-symlink file.".to_owned());
    }

    let pid = std::process::id();
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp = env::temp_dir().join(format!("prangri-smoke-{pid}-{stamp}"));
    let extract = tmp.join("extract");
    fs::create_dir_all(&extract)
        .map_err(|e| format!("Cannot create {}: {e}", extract.display()))?;

    let res = (|| -> Result<(), String> {
        let is_zip = archive_path
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("zip"));
        if is_zip {
            validate_zip_entries(&archive_path)?;
            if cfg!(windows) {
                let mut cmd = Command::new("pwsh");
                cmd.env("SRX_ZIP_SRC", &archive_path)
                    .env("SRX_ZIP_DST", &extract)
                    .args([
                        "-NoProfile",
                        "-Command",
                        "Expand-Archive -Path $env:SRX_ZIP_SRC -DestinationPath $env:SRX_ZIP_DST -Force",
                    ]);
                run_cmd(cmd, "pwsh Expand-Archive")?;
            } else {
                let mut cmd = Command::new("unzip");
                cmd.args(["-q"]).arg(&archive_path).arg("-d").arg(&extract);
                run_cmd(cmd, "unzip")?;
            }
        } else {
            validate_tar_entries(&archive_path)?;
            let mut cmd = Command::new("tar");
            cmd.arg("-xzf").arg(&archive_path).arg("-C").arg(&extract);
            run_cmd(cmd, "tar")?;
        }

        let bin_path = |name: &str| -> PathBuf {
            if is_zip {
                extract.join(format!("{name}.exe"))
            } else {
                extract.join("bin").join(name)
            }
        };
        let is_musl = archive_path
            .file_name()
            .and_then(|s| s.to_str())
            .is_some_and(|n| n.contains("-linux-musl"));
        for bin in RELEASE_BINS {
            let p = bin_path(bin);
            if !is_real_file(&p) {
                return Err(format!("Smoke archive missing binary '{}'.", p.display()));
            }
        }
        if !is_musl {
            let p = bin_path(DESKTOP_RELEASE_BIN);
            if !is_real_file(&p) {
                return Err(format!("Smoke archive missing binary '{}'.", p.display()));
            }
        }
        check_shipped_headers(&extract).map_err(|e| format!("Smoke archive: {e}"))?;
        check_bundle_toolchain_record(&extract).map_err(|e| format!("Smoke archive: {e}"))?;

        run_cmd(
            {
                let mut c = Command::new(bin_path("srx-sbc"));
                c.arg("--version");
                c
            },
            "srx-sbc --version",
        )?;
        run_cmd(
            {
                let mut c = Command::new(bin_path("srx-gui"));
                c.arg("--version");
                c
            },
            "srx-gui --version",
        )?;
        if !is_musl {
            let receipt_path = tmp.join("pn-gui-smoke.json");
            run_cmd(
                {
                    let mut c = Command::new(bin_path(DESKTOP_RELEASE_BIN));
                    c.arg("--version");
                    c
                },
                "pn-gui --version",
            )?;
            run_cmd(
                {
                    let mut c = Command::new(bin_path(DESKTOP_RELEASE_BIN));
                    c.arg("--headless-smoke")
                        .arg("--receipt")
                        .arg(&receipt_path);
                    c
                },
                "pn-gui --headless-smoke",
            )?;
            if !is_real_file(&receipt_path) {
                return Err(format!(
                    "pn-gui --headless-smoke did not write receipt '{}'.",
                    receipt_path.display()
                ));
            }
        }
        run_cmd(
            {
                let mut c = Command::new(bin_path("srx-sbc"));
                c.arg("audit-themes");
                c
            },
            "srx-sbc audit-themes",
        )?;
        Ok(())
    })();

    let _ = fs::remove_dir_all(&tmp);
    res?;
    println!("OK: release smoke passed for {}", archive_path.display());
    Ok(())
}

#[derive(Debug, Clone)]
pub struct Artifact {
    name: String,
    target: String,
    bytes: u64,
    sha256: String,
}

fn scan_archives(version: &str, out_dir: &Path) -> Result<BTreeMap<String, Artifact>, String> {
    let prefix = format!("prangri-v{version}-");
    let mut map = BTreeMap::new();
    for entry in read_dir_bounded(out_dir, MAX_DIR_ENTRIES)? {
        let path = entry.path();
        let meta = fs::symlink_metadata(&path)
            .map_err(|e| format!("Cannot stat {}: {e}", path.display()))?;
        if meta.file_type().is_symlink() || !meta.file_type().is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.starts_with(&prefix) {
            continue;
        }
        let stem = name
            .strip_prefix(&prefix)
            .and_then(|s| s.strip_suffix(".tar.gz").or_else(|| s.strip_suffix(".zip")));
        let Some(target) = stem.map(str::to_owned) else {
            continue;
        };
        let bytes = meta.len();
        let sha256 =
            sha256_file(&path).map_err(|e| format!("Cannot hash {}: {e}", path.display()))?;
        map.insert(
            name.clone(),
            Artifact {
                name,
                target,
                bytes,
                sha256,
            },
        );
    }
    Ok(map)
}

fn hash_or_pending(map: &BTreeMap<String, Artifact>, file: &str) -> String {
    map.get(file)
        .map(|a| a.sha256.clone())
        .unwrap_or_else(|| PENDING.to_owned())
}

pub fn resolve_release_tag(version: &str, override_tag: Option<&str>) -> String {
    if let Some(raw) = override_tag {
        let trimmed = raw.trim();
        if !trimmed.is_empty()
            && trimmed.starts_with('v')
            && trimmed
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'+'))
        {
            return trimmed.to_owned();
        }
    }
    format!("v{version}")
}

pub fn release_tag_for_version(version: &str) -> String {
    resolve_release_tag(version, env::var("SHARBH_RELEASE_TAG").ok().as_deref())
}

pub fn channel_for_release(version: &str, tag: &str) -> &'static str {
    let base = channel_for_version(version);
    if base != "stable" {
        base
    } else if tag.contains("-r") {
        "alpha"
    } else {
        "stable"
    }
}

fn dl_url(version: &str, file: &str) -> String {
    let tag = release_tag_for_version(version);
    format!("{REPO_URL}/releases/download/{tag}/{file}")
}

pub fn render_homebrew_formula(
    class_name: &str,
    version: &str,
    artifacts: &BTreeMap<String, Artifact>,
) -> String {
    let mac_arm = format!("prangri-v{version}-aarch64-apple-darwin.tar.gz");
    let mac_x64 = format!("prangri-v{version}-x86_64-apple-darwin.tar.gz");
    let lin_arm = format!("prangri-v{version}-aarch64-unknown-linux-gnu.tar.gz");
    let lin_x64 = format!("prangri-v{version}-x86_64-unknown-linux-gnu.tar.gz");
    format!(
        r#"class {class_name} < Formula
  desc "Prangri pure-Rust GUI toolkit, SBC renderer, and C11 ABI headers"
  homepage "https://prangri.dev"
  version "{version}"
  license "Apache-2.0"

  on_macos do
    on_arm do
      url "{url_mac_arm}"
      sha256 "{sha_mac_arm}"
    end
    on_intel do
      url "{url_mac_x64}"
      sha256 "{sha_mac_x64}"
    end
  end

  on_linux do
    on_arm do
      url "{url_lin_arm}"
      sha256 "{sha_lin_arm}"
    end
    on_intel do
      url "{url_lin_x64}"
      sha256 "{sha_lin_x64}"
    end
  end

  def install
    bin.install "bin/srx-sbc", "bin/srx-gui", "bin/pn-gui"
    (include/"prangri").install Dir["include/prangri/*.h"]
    doc.install "LICENSE", "NOTICE", "README.md"
  end

  test do
    system bin/"srx-sbc", "--version"
    system bin/"srx-gui", "--version"
    system bin/"pn-gui", "--version"
    assert_equal {header_count}, Dir[include/"prangri/*.h"].length
    assert_predicate include/"prangri/sbc.h", :exist?
    assert_predicate include/"prangri/pn_shell.h", :exist?
  end
end
"#,
        url_mac_arm = dl_url(version, &mac_arm),
        sha_mac_arm = hash_or_pending(artifacts, &mac_arm),
        url_mac_x64 = dl_url(version, &mac_x64),
        sha_mac_x64 = hash_or_pending(artifacts, &mac_x64),
        url_lin_arm = dl_url(version, &lin_arm),
        sha_lin_arm = hash_or_pending(artifacts, &lin_arm),
        url_lin_x64 = dl_url(version, &lin_x64),
        sha_lin_x64 = hash_or_pending(artifacts, &lin_x64),
        header_count = SHIPPED_ABI_HEADERS.len(),
    )
}

pub fn render_scoop_manifest(version: &str, artifacts: &BTreeMap<String, Artifact>) -> String {
    let win_x64 = format!("prangri-v{version}-x86_64-pc-windows-msvc.zip");
    let win_arm = format!("prangri-v{version}-aarch64-pc-windows-msvc.zip");
    format!(
        r#"{{
  "version": "{version}",
  "description": "Prangri pure-Rust GUI toolkit, SBC renderer, and C11 ABI headers",
  "homepage": "https://prangri.dev",
  "license": "Apache-2.0",
  "architecture": {{
    "64bit": {{
      "url": "{url_x64}",
      "hash": "{sha_x64}"
    }},
    "arm64": {{
      "url": "{url_arm}",
      "hash": "{sha_arm}"
    }}
  }},
  "bin": [
    "srx-sbc.exe",
    "srx-gui.exe",
    "pn-gui.exe"
  ],
  "autoupdate": {{
    "architecture": {{
      "64bit": {{
        "url": "{REPO_URL}/releases/download/v$version/prangri-v$version-x86_64-pc-windows-msvc.zip"
      }},
      "arm64": {{
        "url": "{REPO_URL}/releases/download/v$version/prangri-v$version-aarch64-pc-windows-msvc.zip"
      }}
    }}
  }}
}}
"#,
        url_x64 = dl_url(version, &win_x64),
        sha_x64 = hash_or_pending(artifacts, &win_x64),
        url_arm = dl_url(version, &win_arm),
        sha_arm = hash_or_pending(artifacts, &win_arm),
    )
}

fn render_feed_json(
    version: &str,
    channel: &str,
    published_at: &str,
    artifacts: &BTreeMap<String, Artifact>,
) -> String {
    let mut items = String::new();
    for (idx, a) in artifacts.values().enumerate() {
        if idx > 0 {
            items.push_str(",\n");
        }
        items.push_str(&format!(
            "    {{\"name\": \"{}\", \"target\": \"{}\", \"bytes\": {}, \"sha256\": \"{}\", \"url\": \"{}\"}}",
            a.name,
            a.target,
            a.bytes,
            a.sha256,
            dl_url(version, &a.name)
        ));
    }
    format!(
        "{{\n  \"schema_version\": 1,\n  \"project\": \"prangri\",\n  \"version\": \"{version}\",\n  \"channel\": \"{channel}\",\n  \"published_at\": \"{published_at}\",\n  \"artifacts\": [\n{items}\n  ]\n}}\n"
    )
}

fn write_sha256sums(out_dir: &Path) -> Result<(), String> {
    let mut files = Vec::new();
    for entry in read_dir_bounded(out_dir, MAX_DIR_ENTRIES)? {
        let path = entry.path();
        if !is_real_file(&path) {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == "SHA256SUMS" || name == "SHA256SUMS.sig" {
            continue;
        }
        if name.ends_with(".tar.gz")
            || name.ends_with(".zip")
            || name.starts_with("release-v")
            || name.starts_with("channel-")
        {
            files.push((name, path));
        }
    }
    files.sort_by(|a, b| a.0.cmp(&b.0));
    let mut body = String::new();
    for (name, path) in files {
        let digest =
            sha256_file(&path).map_err(|e| format!("Cannot hash {}: {e}", path.display()))?;
        body.push_str(&format!("{digest}  {name}\n"));
    }
    write_atomic_nofollow(&out_dir.join("SHA256SUMS"), body.as_bytes())
        .map_err(|e| format!("Cannot write SHA256SUMS: {e}"))
}

fn ensure_regular_safe(path: &Path, label: &str) -> Result<(), String> {
    let s = path.to_string_lossy();
    if s.starts_with('-') || s.chars().any(|c| c.is_control() || is_bidi_control(c)) {
        return Err(format!("Unsafe {label} path."));
    }
    let meta = fs::symlink_metadata(path)
        .map_err(|e| format!("Cannot stat {label} {}: {e}", path.display()))?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(format!("{label} must be a regular non-symlink file."));
    }
    Ok(())
}

fn write_file_mkp(path: &Path, content: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Cannot create {}: {e}", parent.display()))?;
    }
    write_atomic_nofollow(path, content.as_bytes())
        .map_err(|e| format!("Cannot write {}: {e}", path.display()))
}

fn cmd_assemble(repo_root: &Path, args: &[String]) -> Result<(), String> {
    let version = crate::read_version(repo_root)?;
    validate_version(&version)?;
    let mut out_dir = repo_root.join("dist").join(format!("v{version}"));
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--out" => out_dir = resolve_abs(Path::new(next_val(args, &mut i, "--out")?))?,
            other => return Err(format!("Unknown release assemble argument '{other}'.")),
        }
        i += 1;
    }
    assemble_dir(&version, &out_dir)
}

pub fn assemble_dir(version: &str, out_dir: &Path) -> Result<(), String> {
    validate_version(version)?;
    fs::create_dir_all(out_dir).map_err(|e| format!("Cannot create {}: {e}", out_dir.display()))?;
    let artifacts = scan_archives(version, out_dir)?;
    let tag = release_tag_for_version(version);
    let channel = channel_for_release(version, &tag);
    let published_at = env::var("SHARBH_PUBLISHED_AT")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "unreleased".to_owned());

    let brew = render_homebrew_formula("Prangri", version, &artifacts);
    let scoop = render_scoop_manifest(version, &artifacts);
    write_file_mkp(&out_dir.join("manifests/homebrew/prangri.rb"), &brew)?;
    write_file_mkp(&out_dir.join("manifests/scoop/prangri.json"), &scoop)?;
    if channel != "stable" {
        let brew_alpha = render_homebrew_formula("PrangriAlpha", version, &artifacts);
        write_file_mkp(
            &out_dir.join("manifests/homebrew/prangri-alpha.rb"),
            &brew_alpha,
        )?;
        write_file_mkp(&out_dir.join("manifests/scoop/prangri-alpha.json"), &scoop)?;
    }

    let feed = render_feed_json(version, channel, &published_at, &artifacts);
    write_file_mkp(&out_dir.join(format!("release-v{version}.json")), &feed)?;
    write_file_mkp(&out_dir.join(format!("channel-{channel}.json")), &feed)?;

    write_sha256sums(out_dir)?;

    if let Ok(key) = env::var("SHARBH_SIGNING_KEY")
        && !key.is_empty()
    {
        let key_path = Path::new(&key);
        ensure_regular_safe(key_path, "SHARBH_SIGNING_KEY")?;
        let sums = out_dir.join("SHA256SUMS");
        ensure_regular_safe(&sums, "SHA256SUMS")?;
        let mut cmd = Command::new("ssh-keygen");
        cmd.args(["-Y", "sign", "-f"])
            .arg(key_path)
            .args(["-n", "file"])
            .arg(&sums);
        run_cmd(cmd, "ssh-keygen sign")?;
    }
    Ok(())
}

fn cmd_verify(args: &[String]) -> Result<(), String> {
    let mut out_dir = PathBuf::from("dist");
    let mut signers: Option<PathBuf> = None;
    let mut principal: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--out" => out_dir = resolve_abs(Path::new(next_val(args, &mut i, "--out")?))?,
            "--signers" => {
                signers = Some(resolve_abs(Path::new(next_val(
                    args,
                    &mut i,
                    "--signers",
                )?))?)
            }
            "--principal" => principal = Some(next_val(args, &mut i, "--principal")?.to_owned()),
            other => return Err(format!("Unknown release verify argument '{other}'.")),
        }
        i += 1;
    }
    let sign_pair = match (signers.as_deref(), principal.as_deref()) {
        (Some(s), Some(p)) => Some((s, p)),
        (None, None) => None,
        _ => return Err("Provide both --signers and --principal together.".to_owned()),
    };
    let count = verify_dir(&out_dir, sign_pair)?;
    println!(
        "OK: verified {count} SHA256SUMS entries in {}",
        out_dir.display()
    );
    Ok(())
}

pub fn verify_dir(out_dir: &Path, signers: Option<(&Path, &str)>) -> Result<usize, String> {
    let sums_path = out_dir.join("SHA256SUMS");
    let text = read_regular_utf8_capped(&sums_path, MAX_RELEASE_META_BYTES)
        .map_err(|e| format!("Cannot read {}: {e}", sums_path.display()))?;
    let mut count = 0usize;
    for (idx, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let Some((expected, name)) = line.split_once("  ") else {
            return Err(format!("Malformed SHA256SUMS line {}: '{line}'", idx + 1));
        };
        if expected.len() != 64 || !expected.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!("Invalid SHA-256 digest on line {}", idx + 1));
        }
        if !is_safe_artifact_filename(name) {
            return Err(format!(
                "Unsafe artifact filename '{}' on line {}",
                name,
                idx + 1
            ));
        }
        let path = out_dir.join(name);
        if !is_real_file(&path) {
            return Err(format!("Missing release artifact '{name}'"));
        }
        let actual = sha256_file(&path).map_err(|e| format!("Cannot hash {name}: {e}"))?;
        if !actual.eq_ignore_ascii_case(expected) {
            return Err(format!("SHA-256 mismatch for '{name}'"));
        }
        count += 1;
    }
    if count == 0 {
        return Err("SHA256SUMS is empty.".to_owned());
    }
    if let Some((allowed, principal)) = signers {
        if principal.is_empty()
            || principal.starts_with('-')
            || principal
                .chars()
                .any(|c| c.is_whitespace() || c.is_control() || is_bidi_control(c))
        {
            return Err("Invalid signing principal.".to_owned());
        }
        let sig_path = out_dir.join("SHA256SUMS.sig");
        ensure_regular_safe(&sums_path, "SHA256SUMS")?;
        ensure_regular_safe(&sig_path, "SHA256SUMS.sig")?;
        ensure_regular_safe(allowed, "allowed_signers")?;
        let sums_file = open_regular_nofollow(&sums_path)
            .map_err(|e| format!("Cannot open {}: {e}", sums_path.display()))?;
        let status = Command::new("ssh-keygen")
            .args(["-Y", "verify", "-f"])
            .arg(allowed)
            .args(["-I", principal, "-n", "file", "-s"])
            .arg(&sig_path)
            .stdin(Stdio::from(sums_file))
            .status()
            .map_err(|e| format!("Failed to execute ssh-keygen: {e}"))?;
        if !status.success() {
            return Err("ssh-keygen signature verification failed.".to_owned());
        }
    }
    Ok(count)
}

fn extract_toml_section<'a>(text: &'a str, header: &str) -> Vec<&'a str> {
    let mut in_section = false;
    let mut out = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_section = trimmed == header;
            continue;
        }
        if in_section && !trimmed.is_empty() && !trimmed.starts_with('#') {
            out.push(trimmed);
        }
    }
    out
}

fn extract_quoted_value<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let idx = line.find(key)?;
    let rest = &line[idx + key.len()..];
    let eq = rest.strip_prefix('=')?.trim_start();
    let after_open = eq.strip_prefix('"')?;
    let end = after_open.find('"')?;
    Some(&after_open[..end])
}

/// Validates metadata, READMEs, `publish` guard, versions, and strict topological publish order.
pub fn check_publish_order(repo_root: &Path) -> Result<String, String> {
    let version = read_regular_utf8_capped(&repo_root.join("VERSION"), 128)?
        .trim()
        .to_owned();
    validate_version(&version)?;

    let mut errors = Vec::new();
    let root_toml =
        read_regular_utf8_capped(&repo_root.join("Cargo.toml"), MAX_RELEASE_META_BYTES)?;
    let ws_pkg = extract_toml_section(&root_toml, "[workspace.package]");
    for required in [
        format!("version = \"{version}\""),
        "license = \"Apache-2.0\"".to_owned(),
        format!("repository = \"{REPO_URL}\""),
        "homepage = \"https://prangri.dev\"".to_owned(),
    ] {
        if !ws_pkg.contains(&required.as_str()) {
            errors.push(format!(
                "Cargo.toml [workspace.package] missing '{required}'."
            ));
        }
    }

    for (idx, crate_name) in PUBLISH_ORDER.iter().enumerate() {
        let crate_dir = repo_root.join("crates").join(crate_name);
        let manifest_path = crate_dir.join("Cargo.toml");
        let manifest = match read_regular_utf8_capped(&manifest_path, MAX_RELEASE_META_BYTES) {
            Ok(text) => text,
            Err(err) => {
                errors.push(format!("crates/{crate_name}/Cargo.toml: {err}"));
                continue;
            }
        };
        let readme_path = crate_dir.join("README.md");
        if !is_real_file(&readme_path) {
            errors.push(format!(
                "crates/{crate_name}/README.md must exist as a regular non-symlink file."
            ));
        }

        let pkg = extract_toml_section(&manifest, "[package]");
        let is_standalone = STANDALONE_PUBLISH_CRATES.contains(crate_name);
        let doc_url = format!("documentation = \"https://docs.rs/{crate_name}\"");
        let expected_name = format!("name = \"{crate_name}\"");
        for req in [
            expected_name.as_str(),
            "readme = \"README.md\"",
            doc_url.as_str(),
        ] {
            if !pkg.contains(&req) {
                errors.push(format!(
                    "crates/{crate_name}/Cargo.toml [package] missing '{req}'."
                ));
            }
        }
        for prefix in ["description = \"", "keywords = [", "categories = ["] {
            if !pkg.iter().any(|l| l.starts_with(prefix)) {
                errors.push(format!(
                    "crates/{crate_name}/Cargo.toml [package] missing '{prefix}...'."
                ));
            }
        }
        if is_standalone {
            let ver_line = format!("version = \"{version}\"");
            let repo_line = format!("repository = \"{REPO_URL}\"");
            for req in [
                ver_line.as_str(),
                "license = \"Apache-2.0\"",
                repo_line.as_str(),
                "homepage = \"https://prangri.dev\"",
            ] {
                if !pkg.contains(&req) {
                    errors.push(format!(
                        "crates/{crate_name}/Cargo.toml [package] missing '{req}'."
                    ));
                }
            }
        } else {
            for req in [
                "version.workspace = true",
                "license.workspace = true",
                "repository.workspace = true",
                "homepage.workspace = true",
            ] {
                if !pkg.contains(&req) {
                    errors.push(format!(
                        "crates/{crate_name}/Cargo.toml [package] missing '{req}'."
                    ));
                }
            }
        }

        let has_publish_false = pkg.contains(&"publish = false");
        if version == "0.0.1" && !has_publish_false {
            errors.push(format!(
                "crates/{crate_name}/Cargo.toml must keep publish = false while VERSION is 0.0.1."
            ));
        } else if version != "0.0.1" && has_publish_false {
            errors.push(format!(
                "crates/{crate_name}/Cargo.toml must remove publish = false for release VERSION {version}."
            ));
        }

        for section in ["[dependencies]", "[dev-dependencies]"] {
            for line in extract_toml_section(&manifest, section) {
                let Some(raw_dep) = line.split('=').next().map(str::trim) else {
                    continue;
                };
                if !raw_dep.starts_with("pn-") {
                    continue;
                }
                let Some(path_val) = extract_quoted_value(line, "path ")
                    .or_else(|| extract_quoted_value(line, "path"))
                else {
                    continue;
                };
                let dep_name = path_val
                    .strip_prefix("../")
                    .unwrap_or(path_val)
                    .trim_end_matches('/');
                match PUBLISH_ORDER.iter().position(|c| *c == dep_name) {
                    Some(dep_idx) if dep_idx < idx => {}
                    Some(dep_idx) => errors.push(format!(
                        "crates/{crate_name}/Cargo.toml {section} depends on '{dep_name}' (slot {}) before its own slot {}.",
                        dep_idx + 1,
                        idx + 1
                    )),
                    None => errors.push(format!(
                        "crates/{crate_name}/Cargo.toml {section} depends on unpublished crate '{dep_name}'."
                    )),
                }
                let dep_ver = extract_quoted_value(line, "version ")
                    .or_else(|| extract_quoted_value(line, "version"));
                if dep_ver != Some(version.as_str()) {
                    errors.push(format!(
                        "crates/{crate_name}/Cargo.toml {section} '{raw_dep}' must pin version = \"{version}\"."
                    ));
                }
            }
        }
    }

    if !errors.is_empty() {
        return Err(errors.join("\n"));
    }
    Ok(version)
}

fn cmd_publish_check(repo_root: &Path, args: &[String]) -> Result<(), String> {
    let mut run_pkg_list = false;
    for arg in args {
        match arg.as_str() {
            "--package-list" => run_pkg_list = true,
            other => return Err(format!("Unknown release publish-check argument '{other}'.")),
        }
    }
    let version = check_publish_order(repo_root)?;
    if run_pkg_list {
        for crate_name in PUBLISH_ORDER {
            let mut cmd = Command::new("cargo");
            cmd.current_dir(repo_root)
                .args(["package", "--list", "--allow-dirty"]);
            if STANDALONE_PUBLISH_CRATES.contains(crate_name) {
                cmd.args([
                    "--manifest-path",
                    &format!("crates/{crate_name}/Cargo.toml"),
                ]);
            } else {
                cmd.args(["-p", crate_name]);
            }
            let out = cmd.output().map_err(|e| {
                format!("Failed running cargo package --list for {crate_name}: {e}")
            })?;
            if !out.status.success() {
                return Err(format!(
                    "cargo package --list failed for {crate_name} (status {}).",
                    out.status
                ));
            }
            let listing = String::from_utf8_lossy(&out.stdout);
            if !listing.lines().any(|l| l.trim() == "README.md") {
                return Err(format!(
                    "cargo package --list for {crate_name} is missing README.md."
                ));
            }
        }
    }
    println!(
        "OK: release publish-check passed ({} crates, VERSION={version}, order verified).",
        PUBLISH_ORDER.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_matches_nist_abc() {
        assert_eq!(
            crate::sha256::sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn channel_and_manifests_and_verify_roundtrip() {
        assert_eq!(channel_for_version("0.1.0-alpha.1"), "alpha");
        assert_eq!(channel_for_version("0.1.0-beta.2"), "beta");
        assert_eq!(channel_for_version("0.1.0-rc.1"), "rc");
        assert_eq!(channel_for_version("0.1.0"), "stable");
        assert_eq!(resolve_release_tag("0.0.1", Some("v0.0.1-r1")), "v0.0.1-r1");
        assert_eq!(resolve_release_tag("0.0.1", Some("invalid")), "v0.0.1");
        assert_eq!(channel_for_release("0.0.1", "v0.0.1-r1"), "alpha");
        assert_eq!(channel_for_release("0.0.1", "v0.0.1"), "stable");

        let ver = "0.1.0-alpha.1";
        let dir = env::temp_dir().join(format!("pn-xtask-rel-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let _ = fs::create_dir_all(&dir);
        for name in [
            format!("prangri-v{ver}-aarch64-apple-darwin.tar.gz"),
            format!("prangri-v{ver}-x86_64-apple-darwin.tar.gz"),
            format!("prangri-v{ver}-aarch64-unknown-linux-gnu.tar.gz"),
            format!("prangri-v{ver}-x86_64-unknown-linux-gnu.tar.gz"),
            format!("prangri-v{ver}-x86_64-pc-windows-msvc.zip"),
            format!("prangri-v{ver}-aarch64-pc-windows-msvc.zip"),
        ] {
            let _ = fs::write(dir.join(&name), name.as_bytes());
        }

        let res = assemble_dir(ver, &dir);
        assert!(res.is_ok(), "assemble_dir failed: {res:?}");
        let brew =
            fs::read_to_string(dir.join("manifests/homebrew/prangri.rb")).unwrap_or_default();
        assert!(!brew.contains(PENDING));
        assert!(brew.contains("class Prangri < Formula"));
        assert!(brew.contains("\"bin/pn-gui\""));
        assert!(brew.contains("system bin/\"pn-gui\", \"--version\""));
        let brew_alpha =
            fs::read_to_string(dir.join("manifests/homebrew/prangri-alpha.rb")).unwrap_or_default();
        assert!(brew_alpha.contains("class PrangriAlpha < Formula"));
        let scoop =
            fs::read_to_string(dir.join("manifests/scoop/prangri.json")).unwrap_or_default();
        assert!(!scoop.contains(PENDING));
        assert!(scoop.contains("\"pn-gui.exe\""));
        assert!(dir.join("manifests/scoop/prangri-alpha.json").is_file());
        assert!(dir.join("channel-alpha.json").is_file());
        assert_eq!(verify_dir(&dir, None), Ok(8));

        let _ = fs::write(
            dir.join(format!("prangri-v{ver}-aarch64-apple-darwin.tar.gz")),
            b"bad",
        );
        assert!(verify_dir(&dir, None).is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn release_workflow_pins_shas_and_native_matrix() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .map(PathBuf::from)
            .unwrap_or_default();
        let wf = fs::read_to_string(root.join(".github/workflows/release.yml")).unwrap_or_default();
        for needle in [
            "ubuntu-22.04-arm",
            "windows-11-arm",
            "x86_64-unknown-linux-musl",
            "aarch64-unknown-linux-musl",
            "SHARBH_RELEASE_SSH_KEY",
            "subject-checksums: dist/v${{ needs.plan.outputs.version }}/SHA256SUMS",
            "prangri-alpha.rb",
            "prangri-alpha.json",
            "libxkbcommon-dev",
            "libxkbcommon-x11-dev",
            "libwayland-dev",
            "3d3c42e5aac5ba805825da76410c181273ba90b1",
        ] {
            assert!(wf.contains(needle), "release.yml missing '{needle}'");
        }
    }

    #[test]
    fn verify_dir_rejects_path_traversal_and_symlinks() {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let dir = env::temp_dir().join(format!(
            "pn-xtask-rel-sec-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        assert!(fs::create_dir_all(&dir).is_ok());

        let zero_sha = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        assert!(
            fs::write(
                dir.join("SHA256SUMS"),
                format!("{zero_sha}  ../escape.tar.gz\n"),
            )
            .is_ok()
        );
        let err = verify_dir(&dir, None).err().unwrap_or_default();
        assert!(err.contains("Unsafe artifact filename"));

        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let real = dir.join("real.bin");
            assert!(fs::write(&real, b"").is_ok());
            assert!(symlink(&real, dir.join("link.bin")).is_ok());
            assert!(fs::write(dir.join("SHA256SUMS"), format!("{zero_sha}  link.bin\n")).is_ok());
            assert!(verify_dir(&dir, None).is_err());
        }
        let _ = fs::remove_dir_all(&dir);
    }

    fn synthetic_zip_bytes(entries: &[(&str, u16, u32)]) -> Vec<u8> {
        let mut cd = Vec::new();
        for (name, version_made_by, ext_attrs) in entries {
            let name_bytes = name.as_bytes();
            let name_len = u16::try_from(name_bytes.len()).unwrap_or(0);
            cd.extend_from_slice(&[0x50, 0x4b, 0x01, 0x02]);
            cd.extend_from_slice(&version_made_by.to_le_bytes());
            cd.extend_from_slice(&20u16.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&0u32.to_le_bytes());
            cd.extend_from_slice(&0u32.to_le_bytes());
            cd.extend_from_slice(&0u32.to_le_bytes());
            cd.extend_from_slice(&name_len.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&ext_attrs.to_le_bytes());
            cd.extend_from_slice(&0u32.to_le_bytes());
            cd.extend_from_slice(name_bytes);
        }
        let cd_size = u32::try_from(cd.len()).unwrap_or(0);
        let entry_count = u16::try_from(entries.len()).unwrap_or(0);
        let mut out = cd;
        out.extend_from_slice(&[0x50, 0x4b, 0x05, 0x06]);
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&entry_count.to_le_bytes());
        out.extend_from_slice(&entry_count.to_le_bytes());
        out.extend_from_slice(&cd_size.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out
    }

    #[test]
    fn archive_entry_validator_rejects_traversal_drives_and_controls() {
        for clean in ["bin/pn-gui", "srx-sbc.exe", "include/prangri/sbc.h"] {
            assert!(
                validate_archive_entry_path(clean).is_ok(),
                "expected clean path accepted: {clean}"
            );
        }
        for bad in [
            "",
            "../a",
            "a/../b",
            "/abs",
            "\\abs",
            "C:\\evil",
            "a\0b",
            "bad\u{202E}name",
        ] {
            assert!(
                validate_archive_entry_path(bad).is_err(),
                "expected unsafe path rejected: {bad:?}"
            );
        }
    }

    #[test]
    fn zip_validator_accepts_clean_and_rejects_traversal_and_unix_symlinks() {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let dir = env::temp_dir().join(format!(
            "pn-xtask-zip-val-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        assert!(fs::create_dir_all(&dir).is_ok());

        let clean = dir.join("clean.zip");
        let clean_bytes = synthetic_zip_bytes(&[
            ("srx-sbc.exe", 0, 0),
            ("pn-gui.exe", 0, 0),
            ("include/prangri/sbc.h", 3u16 << 8, 0o100644u32 << 16),
        ]);
        assert!(fs::write(&clean, clean_bytes).is_ok());
        assert!(validate_zip_entries(&clean).is_ok());

        let traversal = dir.join("traversal.zip");
        let traversal_bytes = synthetic_zip_bytes(&[("../escape.exe", 0, 0)]);
        assert!(fs::write(&traversal, traversal_bytes).is_ok());
        assert!(validate_zip_entries(&traversal).is_err());

        let drive = dir.join("drive.zip");
        let drive_bytes = synthetic_zip_bytes(&[("C:\\evil.exe", 0, 0)]);
        assert!(fs::write(&drive, drive_bytes).is_ok());
        assert!(validate_zip_entries(&drive).is_err());

        let symlink_zip = dir.join("symlink.zip");
        let symlink_bytes = synthetic_zip_bytes(&[("bin/pn-gui", 3u16 << 8, 0o120777u32 << 16)]);
        assert!(fs::write(&symlink_zip, symlink_bytes).is_ok());
        assert!(validate_zip_entries(&symlink_zip).is_err());

        let _ = fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn tar_and_smoke_enforce_symlink_rejection_and_musl_pn_gui_boundary() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let dir = env::temp_dir().join(format!(
            "pn-xtask-smoke-bnd-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);

        let sym_stage = dir.join("sym-stage");
        assert!(fs::create_dir_all(&sym_stage).is_ok());
        assert!(fs::write(sym_stage.join("target.txt"), b"ok").is_ok());
        assert!(symlink("target.txt", sym_stage.join("link.txt")).is_ok());
        let sym_tar = dir.join("sym.tar.gz");
        assert!(create_tar_gz(&sym_stage, &sym_tar).is_ok());
        assert!(validate_tar_entries(&sym_tar).is_err());

        let stage = dir.join("stage");
        assert!(fs::create_dir_all(stage.join("bin")).is_ok());
        assert!(fs::create_dir_all(stage.join("include/prangri")).is_ok());
        for rel in SHIPPED_ABI_HEADERS {
            let name = header_file_name(rel);
            assert!(fs::write(stage.join("include/prangri").join(name), b"/* h */\n").is_ok());
        }
        assert!(
            fs::write(
                stage.join(TOOLCHAIN_RECORD_FILE),
                "rust_pinned: \"1.101.0\"\nrustc: \"rustc 1.101.0\"\ncargo: \"cargo 1.101.0\"\ntarget_triple: \"x86_64-unknown-linux-musl\"\n",
            )
            .is_ok()
        );

        let write_stub = |path: &Path, body: &str| {
            assert!(fs::write(path, body).is_ok());
            let mut perms = fs::metadata(path).map(|m| m.permissions()).ok();
            if let Some(p) = perms.as_mut() {
                p.set_mode(0o755);
                assert!(fs::set_permissions(path, p.clone()).is_ok());
            }
        };
        write_stub(&stage.join("bin/srx-sbc"), "#!/bin/sh\nexit 0\n");
        write_stub(&stage.join("bin/srx-gui"), "#!/bin/sh\nexit 0\n");

        let musl_tar = dir.join("prangri-v0.0.1-x86_64-unknown-linux-musl.tar.gz");
        assert!(create_tar_gz(&stage, &musl_tar).is_ok());
        let musl_args = vec![
            "--archive".to_owned(),
            musl_tar.to_string_lossy().into_owned(),
        ];
        assert!(cmd_smoke(&musl_args).is_ok());

        let gnu_tar = dir.join("prangri-v0.0.1-x86_64-unknown-linux-gnu.tar.gz");
        assert!(create_tar_gz(&stage, &gnu_tar).is_ok());
        let gnu_args = vec![
            "--archive".to_owned(),
            gnu_tar.to_string_lossy().into_owned(),
        ];
        let missing_err = cmd_smoke(&gnu_args).err().unwrap_or_default();
        assert!(missing_err.contains("Smoke archive missing binary"));

        write_stub(
            &stage.join("bin/pn-gui"),
            "#!/bin/sh\nif [ \"$1\" = \"--headless-smoke\" ] && [ \"$2\" = \"--receipt\" ]; then\n  printf '{}' > \"$3\"\nfi\nexit 0\n",
        );
        assert!(create_tar_gz(&stage, &gnu_tar).is_ok());
        assert!(cmd_smoke(&gnu_args).is_ok());

        let link_archive = dir.join("link-archive.tar.gz");
        assert!(symlink(&gnu_tar, &link_archive).is_ok());
        let link_args = vec![
            "--archive".to_owned(),
            link_archive.to_string_lossy().into_owned(),
        ];
        assert!(cmd_smoke(&link_args).is_err());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn alpha_prerelease_tags_resolve_and_route_channel() {
        assert_eq!(channel_for_version("0.1.0-alpha.1"), "alpha");
        assert_eq!(resolve_release_tag("0.1.0-alpha.1", None), "v0.1.0-alpha.1");
        assert_eq!(
            resolve_release_tag("0.1.0-alpha.1", Some("v0.1.0-alpha.1-r2")),
            "v0.1.0-alpha.1-r2"
        );
        assert_eq!(
            resolve_release_tag("0.1.0-alpha.1", Some("bad tag")),
            "v0.1.0-alpha.1"
        );
        assert_eq!(
            channel_for_release("0.1.0-alpha.1", "v0.1.0-alpha.1"),
            "alpha"
        );
        assert_eq!(
            channel_for_release("0.1.0-alpha.1", "v0.1.0-alpha.1-r2"),
            "alpha"
        );
    }

    #[test]
    fn publish_check_passes_for_live_repo() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .unwrap_or_else(|| Path::new("."));
        let res = check_publish_order(repo_root);
        assert!(res.is_ok(), "live publish-check failed: {:?}", res.err());
    }

    #[test]
    fn publish_check_flags_missing_readme_wrong_order_version_drift_and_publish_flag() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = env::temp_dir().join(format!("pn-pubcheck-{}-{stamp}", std::process::id()));
        assert!(fs::create_dir_all(&dir).is_ok());
        assert!(fs::write(dir.join("VERSION"), "0.1.0-alpha.1\n").is_ok());
        assert!(
            fs::write(
                dir.join("Cargo.toml"),
                "[workspace.package]\nversion = \"0.0.1\"\nlicense = \"Apache-2.0\"\nrepository = \"https://github.com/Tantrh/prangri\"\nhomepage = \"https://prangri.dev\"\n",
            )
            .is_ok()
        );
        for (idx, name) in PUBLISH_ORDER.iter().enumerate() {
            let cdir = dir.join("crates").join(name);
            assert!(fs::create_dir_all(&cdir).is_ok());
            if idx != 0 {
                assert!(fs::write(cdir.join("README.md"), "# crate\n").is_ok());
            }
            let body = if STANDALONE_PUBLISH_CRATES.contains(name) {
                format!(
                    "[package]\nname = \"{name}\"\ndescription = \"x\"\nversion = \"0.1.0-alpha.1\"\nlicense = \"Apache-2.0\"\nrepository = \"https://github.com/Tantrh/prangri\"\nhomepage = \"https://prangri.dev\"\ndocumentation = \"https://docs.rs/{name}\"\nreadme = \"README.md\"\nkeywords = [\"prangri\"]\ncategories = [\"gui\"]\npublish = false\n"
                )
            } else if *name == "pn-core" {
                format!(
                    "[package]\nname = \"{name}\"\ndescription = \"x\"\nversion.workspace = true\nlicense.workspace = true\nrepository.workspace = true\nhomepage.workspace = true\ndocumentation = \"https://docs.rs/{name}\"\nreadme = \"README.md\"\nkeywords = [\"prangri\"]\ncategories = [\"gui\"]\n\n[dependencies]\npn-layout = {{ path = \"../pn-layout\", version = \"0.0.1\" }}\n"
                )
            } else {
                format!(
                    "[package]\nname = \"{name}\"\ndescription = \"x\"\nversion.workspace = true\nlicense.workspace = true\nrepository.workspace = true\nhomepage.workspace = true\ndocumentation = \"https://docs.rs/{name}\"\nreadme = \"README.md\"\nkeywords = [\"prangri\"]\ncategories = [\"gui\"]\n"
                )
            };
            assert!(fs::write(cdir.join("Cargo.toml"), body).is_ok());
        }
        let err = check_publish_order(&dir).err().unwrap_or_default();
        assert!(err.contains("version = \"0.1.0-alpha.1\""), "{err}");
        assert!(err.contains("crates/pn-core/README.md"), "{err}");
        assert!(err.contains("before its own slot"), "{err}");
        assert!(err.contains("must pin version"), "{err}");
        assert!(err.contains("must remove publish = false"), "{err}");
        let _ = fs::remove_dir_all(&dir);
    }
}
