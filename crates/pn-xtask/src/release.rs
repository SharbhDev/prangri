//! Zero-dependency pure-Rust release pipeline for Prangri (`dist`, `smoke`, `assemble`, `verify`).

use crate::sha256::sha256_file;
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

const REPO_URL: &str = "https://github.com/SharbhDev/prangri";
const PENDING: &str = "<SHA256_PENDING>";
const RELEASE_BINS: &[&str] = &["srx-sbc", "srx-gui"];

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
    println!("Usage: cargo xtask release <dist|smoke|assemble|verify> [args]");
    println!("  dist --triple <t> [--profile dist|release] [--out <dir>]");
    println!("  smoke --archive <path>");
    println!("  assemble [--out <dir>]");
    println!("  verify [--out <dir>] [--signers <path> --principal <id>]");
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

fn copy_wave2_headers(repo_root: &Path, include_dst: &Path) -> Result<usize, String> {
    let wave2 = repo_root.join("wave2");
    if !wave2.is_dir() {
        return Ok(0);
    }
    fs::create_dir_all(include_dst)
        .map_err(|e| format!("Cannot create {}: {e}", include_dst.display()))?;
    let mut dirs = fs::read_dir(&wave2)
        .map_err(|e| format!("Cannot read {}: {e}", wave2.display()))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Cannot iterate {}: {e}", wave2.display()))?;
    dirs.sort_by_key(|e| e.file_name());
    let mut copied = 0usize;
    for dir in dirs {
        let abi = dir.path().join("abi");
        if !abi.is_dir() {
            continue;
        }
        let mut files = fs::read_dir(&abi)
            .map_err(|e| format!("Cannot read {}: {e}", abi.display()))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| format!("Cannot iterate {}: {e}", abi.display()))?;
        files.sort_by_key(|e| e.file_name());
        for f in files {
            let p = f.path();
            if p.is_file() && p.extension().and_then(|e| e.to_str()) == Some("h") {
                let dst = include_dst.join(f.file_name());
                fs::copy(&p, &dst).map_err(|e| {
                    format!("Cannot copy {} -> {}: {e}", p.display(), dst.display())
                })?;
                copied += 1;
            }
        }
    }
    Ok(copied)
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

        let bin_dir = repo_root.join("target").join(triple).join(&profile);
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

        let _ = copy_wave2_headers(repo_root, &stage.join("include/prangri"))?;
        for doc in ["LICENSE", "NOTICE", "README.md"] {
            let p = repo_root.join(doc);
            if p.is_file() {
                fs::copy(&p, stage.join(doc)).map_err(|e| format!("Cannot copy {doc}: {e}"))?;
            }
        }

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
    for raw in listing.lines() {
        let entry = raw.trim();
        if entry.is_empty() {
            continue;
        }
        if entry.starts_with('/') || entry.starts_with('\\') {
            return Err(format!("Unsafe absolute archive path: '{entry}'"));
        }
        if entry.split(['/', '\\']).any(|seg| seg == "..") {
            return Err(format!("Unsafe parent traversal in archive: '{entry}'"));
        }
    }
    Ok(())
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
        for bin in RELEASE_BINS {
            let p = bin_path(bin);
            if !p.is_file() {
                return Err(format!("Smoke archive missing binary '{}'.", p.display()));
            }
        }
        for hdr in ["include/prangri/sbc.h", "include/prangri/layout.h"] {
            if !extract.join(hdr).is_file() {
                return Err(format!("Smoke archive missing header '{hdr}'."));
            }
        }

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
    for entry in
        fs::read_dir(out_dir).map_err(|e| format!("Cannot read {}: {e}", out_dir.display()))?
    {
        let entry = entry.map_err(|e| format!("Cannot iterate {}: {e}", out_dir.display()))?;
        let path = entry.path();
        if !path.is_file() {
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
        let bytes = fs::metadata(&path)
            .map_err(|e| format!("Cannot stat {}: {e}", path.display()))?
            .len();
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
    bin.install "bin/srx-sbc", "bin/srx-gui"
    (include/"prangri").install Dir["include/prangri/*.h"]
    doc.install "LICENSE", "NOTICE", "README.md"
  end

  test do
    system bin/"srx-sbc", "--version"
    system bin/"srx-gui", "--version"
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
    "srx-gui.exe"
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
    for entry in
        fs::read_dir(out_dir).map_err(|e| format!("Cannot read {}: {e}", out_dir.display()))?
    {
        let entry = entry.map_err(|e| format!("Cannot iterate {}: {e}", out_dir.display()))?;
        let path = entry.path();
        if !path.is_file() {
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
    fs::write(out_dir.join("SHA256SUMS"), body).map_err(|e| format!("Cannot write SHA256SUMS: {e}"))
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
    fs::write(path, content).map_err(|e| format!("Cannot write {}: {e}", path.display()))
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
    let text = fs::read_to_string(&sums_path)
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
        let path = out_dir.join(name);
        if !path.is_file() {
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
        let sums_file = fs::File::open(&sums_path)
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
        let brew_alpha =
            fs::read_to_string(dir.join("manifests/homebrew/prangri-alpha.rb")).unwrap_or_default();
        assert!(brew_alpha.contains("class PrangriAlpha < Formula"));
        let scoop =
            fs::read_to_string(dir.join("manifests/scoop/prangri.json")).unwrap_or_default();
        assert!(!scoop.contains(PENDING));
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
            "3d3c42e5aac5ba805825da76410c181273ba90b1",
        ] {
            assert!(wf.contains(needle), "release.yml missing '{needle}'");
        }
    }
}
