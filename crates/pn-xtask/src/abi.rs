//! C11 ABI golden manifest verification (`abi sync|check`) and SPDX 2.3 SBOM generation (`sbom`).

use crate::sha256::{sha256_file, sha256_hex};
use crate::{read_version, to_posix};
use std::fs;
use std::path::{Path, PathBuf};

const GOLDEN_REL: &str = ".srx/abi-golden.yaml";

const ALLOWED_LICENSES: &[&str] = &[
    "Apache-2.0",
    "Apache-2.0 AND ISC",
    "MIT",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "ISC",
    "Unlicense",
    "CC0-1.0",
];

const FORBIDDEN_LICENSE_TOKENS: &[&str] = &[
    "GPL", "AGPL", "LGPL", "MPL", "BSL", "SSPL", "BUSL", "ELv2", "SUL-1.0", "FSL",
];

/// Metadata and digest recorded for one tracked C11 ABI header.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AbiHeaderEntry {
    pub path: String,
    pub wave: u8,
    pub sha256: String,
    pub bytes: u64,
    pub static_asserts: usize,
    pub exports: usize,
}

/// Package record emitted into the SPDX 2.3 SBOM JSON document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SbomPackage {
    pub name: String,
    pub version: String,
    pub license: String,
    pub manifest_rel: String,
    pub manifest_sha256: String,
}

/// Collects sorted Wave 2 and Wave 3 C11 ABI headers and validates `SRX_ABI_VERSION`.
pub fn collect_abi_headers(repo_root: &Path) -> Result<Vec<AbiHeaderEntry>, String> {
    let mut entries = Vec::new();
    for (dir_name, wave) in [("wave2", 2u8), ("wave3", 3u8)] {
        let base = repo_root.join(dir_name);
        if !base.is_dir() {
            continue;
        }
        let mut children = fs::read_dir(&base)
            .map_err(|e| format!("Failed reading {dir_name}/: {e}"))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| format!("Failed iterating {dir_name}/: {e}"))?;
        children.sort_by_key(|e| e.file_name());
        for child in children {
            let abi_dir = child.path().join("abi");
            if !abi_dir.is_dir() {
                continue;
            }
            let mut headers = fs::read_dir(&abi_dir)
                .map_err(|e| format!("Failed reading {}: {e}", abi_dir.display()))?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| format!("Failed iterating {}: {e}", abi_dir.display()))?;
            headers.sort_by_key(|e| e.file_name());
            for header in headers {
                let path = header.path();
                if path.extension().and_then(|e| e.to_str()) != Some("h") || !path.is_file() {
                    continue;
                }
                let rel = path
                    .strip_prefix(repo_root)
                    .map(to_posix)
                    .unwrap_or_else(|_| to_posix(&path));
                let raw = fs::read_to_string(&path)
                    .map_err(|e| format!("Failed reading '{rel}': {e}"))?;
                if !raw.contains("#define SRX_ABI_VERSION 1u") {
                    return Err(format!("{rel}: missing '#define SRX_ABI_VERSION 1u'."));
                }
                let sha256 =
                    sha256_file(&path).map_err(|e| format!("Failed hashing '{rel}': {e}"))?;
                let bytes = raw.len() as u64;
                let static_asserts = raw
                    .lines()
                    .filter(|l| l.trim_start().starts_with("_Static_assert("))
                    .count();
                let exports = raw
                    .lines()
                    .map(str::trim)
                    .filter(|t| {
                        t.contains("sn_")
                            && t.contains('(')
                            && t.ends_with(';')
                            && !t.starts_with("typedef")
                            && !t.starts_with("_Static_assert")
                            && !t.starts_with('#')
                    })
                    .count();
                entries.push(AbiHeaderEntry {
                    path: rel,
                    wave,
                    sha256,
                    bytes,
                    static_asserts,
                    exports,
                });
            }
        }
    }
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(entries)
}

/// Renders the deterministic `.srx/abi-golden.yaml` manifest.
pub fn render_golden_yaml(version: &str, entries: &[AbiHeaderEntry]) -> String {
    let mut out = String::new();
    out.push_str("# Canonical Prangri C11 ABI golden manifest.\n");
    out.push_str(
        "# Regenerate with `cargo xtask abi sync` and verify with `cargo xtask abi check`.\n",
    );
    out.push_str("schema_version: 1\n");
    out.push_str("srx_abi_version: 1\n");
    out.push_str(&format!("pn_version: \"{version}\"\n"));
    out.push_str(&format!("header_count: {}\n", entries.len()));
    out.push_str("headers:\n");
    for e in entries {
        out.push_str(&format!("  - path: \"{}\"\n", e.path));
        out.push_str(&format!("    wave: {}\n", e.wave));
        out.push_str(&format!("    sha256: \"{}\"\n", e.sha256));
        out.push_str(&format!("    bytes: {}\n", e.bytes));
        out.push_str(&format!("    static_asserts: {}\n", e.static_asserts));
        out.push_str(&format!("    exports: {}\n", e.exports));
    }
    out
}

/// Regenerates `.srx/abi-golden.yaml` from tracked Wave 2 and Wave 3 C11 headers.
pub fn sync(repo_root: &Path) -> Result<(), String> {
    let version = read_version(repo_root)?;
    let entries = collect_abi_headers(repo_root)?;
    if entries.is_empty() {
        return Err("No Wave 2/3 C11 ABI headers found under wave2/ or wave3/.".to_owned());
    }
    let rendered = render_golden_yaml(&version, &entries);
    let target = repo_root.join(GOLDEN_REL);
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed creating {}: {e}", parent.display()))?;
    }
    fs::write(&target, rendered).map_err(|e| format!("Failed writing {GOLDEN_REL}: {e}"))?;
    println!(
        "OK: abi sync wrote {GOLDEN_REL} ({} headers, SRX_ABI_VERSION=1u).",
        entries.len()
    );
    Ok(())
}

/// Verifies `.srx/abi-golden.yaml` matches all tracked Wave 2 and Wave 3 C11 headers byte-for-byte.
pub fn check(repo_root: &Path) -> Result<(), String> {
    let version = read_version(repo_root)?;
    let entries = collect_abi_headers(repo_root)?;
    if entries.is_empty() {
        return Err("No Wave 2/3 C11 ABI headers found under wave2/ or wave3/.".to_owned());
    }
    let expected = render_golden_yaml(&version, &entries);
    let target = repo_root.join(GOLDEN_REL);
    if !target.is_file() {
        return Err(format!("Missing {GOLDEN_REL}. Run 'cargo xtask abi sync'."));
    }
    let actual =
        fs::read_to_string(&target).map_err(|e| format!("Failed reading {GOLDEN_REL}: {e}"))?;
    if actual != expected {
        return Err(format!(
            "{GOLDEN_REL} drifted from tracked C11 ABI headers. Run 'cargo xtask abi sync'."
        ));
    }
    println!(
        "OK: abi check passed ({} headers, SRX_ABI_VERSION=1u, zero drift).",
        entries.len()
    );
    Ok(())
}

fn parse_toml_string(line: &str) -> Option<String> {
    let (_, rhs) = line.split_once('=')?;
    let trimmed = rhs.trim();
    let inner = trimmed.strip_prefix('"')?.strip_suffix('"')?;
    Some(inner.to_owned())
}

fn parse_package_manifest(
    path: &Path,
    rel: &str,
    repo_version: &str,
) -> Result<Option<SbomPackage>, String> {
    let raw = fs::read_to_string(path).map_err(|e| format!("Failed reading '{rel}': {e}"))?;
    let mut in_package = false;
    let mut name: Option<String> = None;
    let mut version: Option<String> = None;
    let mut license: Option<String> = None;

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_package = trimmed == "[package]";
            continue;
        }
        if !in_package {
            continue;
        }
        if trimmed.starts_with("name")
            && let Some(val) = parse_toml_string(trimmed)
        {
            name = Some(val);
        } else if trimmed == "version.workspace = true" {
            version = Some(repo_version.to_owned());
        } else if trimmed.starts_with("version")
            && !trimmed.starts_with("version.")
            && let Some(val) = parse_toml_string(trimmed)
        {
            version = Some(val);
        } else if trimmed == "license.workspace = true" {
            license = Some("Apache-2.0".to_owned());
        } else if trimmed.starts_with("license")
            && !trimmed.starts_with("license.")
            && !trimmed.starts_with("license-file")
            && let Some(val) = parse_toml_string(trimmed)
        {
            license = Some(val);
        }
    }

    let Some(pkg_name) = name else {
        return Ok(None);
    };
    let pkg_version = version.ok_or_else(|| format!("{rel}: missing [package] version."))?;
    let pkg_license = license.ok_or_else(|| format!("{rel}: missing [package] license."))?;
    if pkg_version != repo_version {
        return Err(format!(
            "{rel}: package version '{pkg_version}' does not match VERSION '{repo_version}'."
        ));
    }
    for token in FORBIDDEN_LICENSE_TOKENS {
        if pkg_license.contains(token) {
            return Err(format!(
                "{rel}: forbidden license token '{token}' in '{pkg_license}'."
            ));
        }
    }
    if !ALLOWED_LICENSES.contains(&pkg_license.as_str()) {
        return Err(format!(
            "{rel}: license '{pkg_license}' is outside the permissive allowlist."
        ));
    }
    let manifest_sha256 = sha256_file(path).map_err(|e| format!("Failed hashing '{rel}': {e}"))?;
    Ok(Some(SbomPackage {
        name: pkg_name,
        version: pkg_version,
        license: pkg_license,
        manifest_rel: rel.to_owned(),
        manifest_sha256,
    }))
}

fn collect_sbom_packages(repo_root: &Path, version: &str) -> Result<Vec<SbomPackage>, String> {
    let mut manifests: Vec<PathBuf> = Vec::new();
    let root_cargo = repo_root.join("Cargo.toml");
    if root_cargo.is_file() {
        manifests.push(root_cargo);
    }
    for dir_name in ["crates", "probes", "examples"] {
        let dir = repo_root.join(dir_name);
        if !dir.is_dir() {
            continue;
        }
        let mut children = fs::read_dir(&dir)
            .map_err(|e| format!("Failed reading {dir_name}/: {e}"))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| format!("Failed iterating {dir_name}/: {e}"))?;
        children.sort_by_key(|e| e.file_name());
        for child in children {
            let cargo = child.path().join("Cargo.toml");
            if cargo.is_file() {
                manifests.push(cargo);
            }
        }
    }

    let mut packages = Vec::new();
    for manifest in manifests {
        let rel = manifest
            .strip_prefix(repo_root)
            .map(to_posix)
            .unwrap_or_else(|_| to_posix(&manifest));
        if let Some(pkg) = parse_package_manifest(&manifest, &rel, version)? {
            packages.push(pkg);
        }
    }
    packages.sort_by(|a, b| {
        a.name
            .cmp(&b.name)
            .then_with(|| a.manifest_rel.cmp(&b.manifest_rel))
    });
    Ok(packages)
}

fn json_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c => out.push(c),
        }
    }
    out
}

fn render_spdx_json(
    version: &str,
    license_sha256: &str,
    doc_digest: &str,
    packages: &[SbomPackage],
) -> String {
    let mut pkg_items = String::new();
    for (idx, p) in packages.iter().enumerate() {
        if idx > 0 {
            pkg_items.push(',');
        }
        let spdx_id = format!("SPDXRef-Package-{}", p.name.replace('_', "-"));
        pkg_items.push_str(&format!(
            "\n    {{\"SPDXID\":\"{}\",\"name\":\"{}\",\"versionInfo\":\"{}\",\"downloadLocation\":\"https://github.com/SharbhDev/prangri\",\"filesAnalyzed\":false,\"licenseConcluded\":\"{}\",\"licenseDeclared\":\"{}\",\"checksums\":[{{\"algorithm\":\"SHA256\",\"checksumValue\":\"{}\"}}],\"comment\":\"manifest={}\"}}",
            json_escape(&spdx_id),
            json_escape(&p.name),
            json_escape(&p.version),
            json_escape(&p.license),
            json_escape(&p.license),
            p.manifest_sha256,
            json_escape(&p.manifest_rel),
        ));
    }

    format!(
        "{{\n  \"spdxVersion\": \"SPDX-2.3\",\n  \"dataLicense\": \"CC0-1.0\",\n  \"SPDXID\": \"SPDXRef-DOCUMENT\",\n  \"name\": \"prangri-{version}\",\n  \"documentNamespace\": \"https://prangri.dev/spdx/prangri-{version}-{doc_digest}\",\n  \"creationInfo\": {{\"created\": \"2026-12-24T00:00:00Z\", \"creators\": [\"Tool: pn-xtask-sbom-{version}\"]}},\n  \"comment\": \"license_sha256={license_sha256}\",\n  \"packages\": [{pkg_items}\n  ]\n}}\n"
    )
}

/// Validates package versions and licenses and optionally writes a deterministic SPDX 2.3 JSON SBOM.
pub fn sbom(repo_root: &Path, args: &[String]) -> Result<(), String> {
    let mut out_path: Option<PathBuf> = None;
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--check" => {}
            "--out" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    return Err("--out requires a file path.".to_owned());
                };
                out_path = Some(PathBuf::from(val));
            }
            other => {
                return Err(format!(
                    "Unknown sbom flag '{other}' (expected --check or --out PATH)."
                ));
            }
        }
        i += 1;
    }

    let version = read_version(repo_root)?;
    let packages = collect_sbom_packages(repo_root, &version)?;
    if packages.is_empty() {
        return Err(
            "No Cargo package manifests found under crates/, probes/, or examples/.".to_owned(),
        );
    }
    let license_path = repo_root.join("LICENSE");
    let license_sha256 = if license_path.is_file() {
        sha256_file(&license_path).map_err(|e| format!("Failed hashing LICENSE: {e}"))?
    } else {
        "missing".to_owned()
    };

    let mut digest_input = String::new();
    for p in &packages {
        digest_input.push_str(&format!(
            "{}:{}:{}:{}\n",
            p.name, p.version, p.license, p.manifest_sha256
        ));
    }
    let doc_digest = sha256_hex(digest_input.as_bytes());
    let rendered = render_spdx_json(&version, &license_sha256, &doc_digest, &packages);

    if let Some(dest) = out_path {
        let target = if dest.is_absolute() {
            dest
        } else {
            repo_root.join(dest)
        };
        if let Some(parent) = target.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed creating {}: {e}", parent.display()))?;
        }
        fs::write(&target, &rendered)
            .map_err(|e| format!("Failed writing SBOM '{}': {e}", target.display()))?;
    }

    let short_digest = &doc_digest[..16];
    println!(
        "OK: sbom check passed ({} packages, VERSION={version}, license=Apache-2.0, digest={short_digest}...).",
        packages.len()
    );
    Ok(())
}
