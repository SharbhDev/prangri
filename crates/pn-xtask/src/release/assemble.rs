//! Release asset assembly, channel manifests, and verification.

use super::*;

#[derive(Debug, Clone)]
pub struct Artifact {
    pub(super) name: String,
    pub(super) target: String,
    pub(super) bytes: u64,
    pub(super) sha256: String,
}

pub(super) fn scan_archives(
    version: &str,
    out_dir: &Path,
) -> Result<BTreeMap<String, Artifact>, String> {
    let prefix = format!("prangri-v{version}-");
    let mut map = BTreeMap::new();
    for entry in read_dir_bounded(out_dir, MAX_DIR_ENTRIES)? {
        let path = entry.path();
        let meta = fs::symlink_metadata(&path)
            .map_err(|e| format!("Cannot stat {}: {e}", path.display()))?;
        if crate::is_symlink_or_reparse(&meta) || !meta.file_type().is_file() {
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

pub(super) fn hash_or_pending(map: &BTreeMap<String, Artifact>, file: &str) -> String {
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

pub(super) fn dl_url(version: &str, file: &str) -> String {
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

pub(super) fn render_feed_json(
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

pub(super) fn write_sha256sums(out_dir: &Path) -> Result<(), String> {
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

pub(super) fn ensure_regular_safe(path: &Path, label: &str) -> Result<(), String> {
    let s = path.to_string_lossy();
    if s.starts_with('-') || s.chars().any(|c| c.is_control() || is_bidi_control(c)) {
        return Err(format!("Unsafe {label} path."));
    }
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        crate::reject_symlink_ancestors(parent)?;
    }
    let meta = fs::symlink_metadata(path)
        .map_err(|e| format!("Cannot stat {label} {}: {e}", path.display()))?;
    if crate::is_symlink_or_reparse(&meta) || !meta.file_type().is_file() {
        return Err(format!("{label} must be a regular non-symlink file."));
    }
    Ok(())
}

pub(super) fn write_file_mkp(path: &Path, content: &str) -> Result<(), String> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        ensure_safe_dir_nofollow(parent)?;
    }
    write_atomic_nofollow(path, content.as_bytes())
        .map_err(|e| format!("Cannot write {}: {e}", path.display()))
}

pub(super) fn cmd_assemble(repo_root: &Path, args: &[String]) -> Result<(), String> {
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
    ensure_safe_dir_nofollow(out_dir)?;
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

pub(super) fn cmd_verify(args: &[String]) -> Result<(), String> {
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
