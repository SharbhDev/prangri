use crate::core::error::SiteError;
use crate::core::markdown::html_escape;
use crate::core::url::UrlResolver;
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{self, Write as _};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

static EDGE_TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
const UNIX_O_NOFOLLOW: i32 = 0o100000;
#[cfg(all(
    target_os = "linux",
    not(any(target_arch = "aarch64", target_arch = "arm"))
))]
const UNIX_O_NOFOLLOW: i32 = 0x20000;
#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const UNIX_O_NOFOLLOW: i32 = 0x0100;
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
const UNIX_O_NOFOLLOW: i32 = 0;

#[cfg(target_os = "linux")]
const UNIX_O_NONBLOCK: i32 = 0x800;
#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const UNIX_O_NONBLOCK: i32 = 0x0004;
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
const UNIX_O_NONBLOCK: i32 = 0;

fn check_regular_target_or_missing(path: &Path) -> Result<(), SiteError> {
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

fn check_ancestors_no_symlink(dir: &Path) -> Result<(), SiteError> {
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

pub const CLOUDFLARE_HEADERS: &str = "\
/*
  Content-Security-Policy: default-src 'none'; script-src 'none'; style-src 'self'; img-src 'self'; media-src 'none'; font-src 'self'; connect-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'
  Cache-Control: no-cache, must-revalidate
  X-Frame-Options: DENY
  X-Content-Type-Options: nosniff
  Referrer-Policy: strict-origin-when-cross-origin
  Cross-Origin-Opener-Policy: same-origin
  Strict-Transport-Security: max-age=31536000
  Permissions-Policy: camera=(), microphone=(), geolocation=(), payment=(), usb=(), interest-cohort=(), browsing-topics=(), bluetooth=()

/assets/*
  Cache-Control: public, max-age=300, must-revalidate

/assets/fonts/*
  ! Cache-Control
  Cache-Control: public, max-age=31536000, immutable

/assets/islands/*
  ! Cache-Control
  Cache-Control: public, max-age=31536000, immutable

/assets/flagship/*
  ! Cache-Control
  Cache-Control: public, max-age=31536000, immutable

/assets/site.*
  ! Cache-Control
  Cache-Control: public, max-age=31536000, immutable

/assets/themes.*
  ! Cache-Control
  Cache-Control: public, max-age=31536000, immutable

/assets/nx.*
  ! Cache-Control
  Cache-Control: public, max-age=31536000, immutable

/assets/flagship.*
  ! Cache-Control
  Cache-Control: public, max-age=31536000, immutable

/build-manifest.json
  Cache-Control: no-cache, must-revalidate
";

pub const CLOUDFLARE_HEADERS_ARCADE_SECTION: &str = "\
\n/play/capsule/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/tile/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/contrast/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/seam/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/text/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/input/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'
";

pub const CLOUDFLARE_HEADERS_ISLAND_SECTION: &str = "\
\n/play/studio/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'
";

pub const CLOUDFLARE_HEADERS_FLAGSHIP_SECTION: &str = "\
\n/play/skyrail/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/prism/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/shatter/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/beacon/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/ricochet/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/apex/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/pulsar/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/prismputt/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/prismcue/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/prismbowl/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/prismrink/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/prismstack/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/prismmaze/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/prismcycle/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/prismroll/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/prismcross/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/prismtank/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/prismhop/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/prisminvade/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/prismbomber/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/prismmeteor/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/prismmissile/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/prismlander/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/prismviper/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/prismvortex/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/prismdig/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/prismdefend/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/prismjoust/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/prismclimb/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/prismblitz/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/prismslice/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/play/prismburst/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'
";

pub const CLOUDFLARE_REDIRECTS: &str = "\
/design/* /docs/design/:splat 301
/specs/* /docs/specs/:splat 301
/adr/* /docs/adr/:splat 301
/gates/ /proofs/ 301
/gates /proofs/ 301
/benchmarks/ /proofs/ 301
/benchmarks /proofs/ 301
/investors https://tantrh.com/investors/ 301
/investors/* https://tantrh.com/investors/ 301
";

pub fn build_sitemap_xml(urls: &[String], lastmod: &str) -> String {
    let mut sorted = urls.to_vec();
    sorted.sort();
    let escaped_mod = xml_escape(lastmod);
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for u in &sorted {
        out.push_str(&format!(
            "  <url><loc>{}</loc><lastmod>{escaped_mod}</lastmod></url>\n",
            html_escape(u)
        ));
    }
    out.push_str("</urlset>\n");
    out
}

fn is_iso_date(raw: &str) -> bool {
    let b = raw.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b[..4].iter().all(u8::is_ascii_digit)
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[8..10].iter().all(u8::is_ascii_digit)
}

fn unix_secs_to_iso_date(secs: i64) -> String {
    let z = secs.div_euclid(86_400) + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = y + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Resolves deterministic `sitemap.xml` `<lastmod>` date (`O(1)`):
/// 1. `SOURCE_DATE_EPOCH` env var, 2. `git show -s --format=%cs HEAD`, 3. latest `CHANGELOG.md` date.
pub fn resolve_lastmod_date(repo_root: &Path, changelog_md: &str) -> (String, &'static str) {
    if let Ok(raw) = std::env::var("SOURCE_DATE_EPOCH")
        && let Ok(secs) = raw.trim().parse::<i64>()
        && secs >= 0
    {
        return (unix_secs_to_iso_date(secs), "source_date_epoch");
    }
    if let Ok(output) = std::process::Command::new("git")
        .args(["show", "-s", "--format=%cs", "HEAD"])
        .current_dir(repo_root)
        .output()
        && output.status.success()
        && let Ok(text) = String::from_utf8(output.stdout)
    {
        let trimmed = text.trim();
        if is_iso_date(trimmed) {
            return (trimmed.to_owned(), "git_head");
        }
    }
    for line in changelog_md.lines() {
        if let Some(heading) = line.strip_prefix("## [")
            && let Some((_, d)) = heading.split_once("] - ")
        {
            let trimmed = d.trim();
            if is_iso_date(trimmed) {
                return (trimmed.to_owned(), "changelog");
            }
        }
    }
    ("1970-01-01".to_owned(), "fallback")
}

pub const GH_PAGES_CSP: &str = "default-src 'none'; script-src 'none'; style-src 'self'; img-src 'self'; media-src 'none'; font-src 'self'; connect-src 'none'; form-action 'none'; base-uri 'none'; object-src 'none'";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SiteTarget {
    #[default]
    Website,
    GhPages,
}

impl SiteTarget {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Website => "website",
            Self::GhPages => "gh-pages",
        }
    }

    pub fn security_header_mode(self) -> &'static str {
        match self {
            Self::Website => "http_headers",
            Self::GhPages => "meta_csp_only",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, SiteError> {
        match raw {
            "website" => Ok(Self::Website),
            "gh-pages" => Ok(Self::GhPages),
            other => Err(SiteError::CliUsage(format!(
                "Invalid target '{other}'; expected 'website' or 'gh-pages'."
            ))),
        }
    }
}

pub fn build_robots_txt(resolver: &UrlResolver) -> String {
    build_robots_txt_for_target(resolver, SiteTarget::Website)
}

pub fn build_robots_txt_for_target(resolver: &UrlResolver, target: SiteTarget) -> String {
    match target {
        SiteTarget::Website => format!(
            "User-agent: *\nAllow: /\nSitemap: {}\n",
            resolver.canonical("/sitemap.xml")
        ),
        SiteTarget::GhPages => "User-agent: *\nAllow: /\n".to_owned(),
    }
}

pub fn xml_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn json_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn rfc2822_date(iso: &str) -> Option<String> {
    let mut parts = iso.trim().split('-');
    let year: i32 = parts.next()?.parse().ok()?;
    let month: usize = parts.next()?.parse().ok()?;
    let day: i32 = parts.next()?.parse().ok()?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    const OFFSETS: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if month < 3 { year - 1 } else { year };
    let dow = (y + y / 4 - y / 100 + y / 400 + OFFSETS[month - 1] + day).rem_euclid(7) as usize;
    Some(format!(
        "{}, {:02} {} {:04} 00:00:00 +0000",
        DAYS[dow],
        day,
        MONTHS[month - 1],
        year
    ))
}

pub fn build_changelog_rss(
    title: &str,
    description: &str,
    changelog_md: &str,
    changelog_url: &str,
    resolver: &UrlResolver,
    version: &str,
    guid_prefix: &str,
) -> String {
    let mut sections: Vec<(String, Option<String>, String)> = Vec::new();
    let mut cur_title: Option<String> = None;
    let mut cur_date: Option<String> = None;
    let mut cur_body = String::new();
    for line in changelog_md.lines() {
        if let Some(heading) = line.strip_prefix("## [") {
            if let Some(t) = cur_title.take() {
                sections.push((t, cur_date.take(), std::mem::take(&mut cur_body)));
            }
            let item_title = format!("[{heading}");
            let date = heading
                .split_once("] - ")
                .map(|(_, d)| d.trim().to_owned())
                .filter(|d| d.len() == 10);
            cur_title = Some(item_title);
            cur_date = date;
        } else if cur_title.is_some() {
            cur_body.push_str(line);
            cur_body.push('\n');
        }
    }
    if let Some(t) = cur_title {
        sections.push((t, cur_date, cur_body));
    }

    let site_url = resolver.canonical("/");
    let mut xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<rss version=\"2.0\">\n\
  <channel>\n\
    <title>{} (v{})</title>\n\
    <link>{}</link>\n\
    <description>{}</description>\n",
        xml_escape(title),
        xml_escape(version),
        xml_escape(&site_url),
        xml_escape(description),
    );
    for (idx, (item_title, date_opt, body)) in sections.iter().enumerate() {
        let trimmed = body.trim();
        let desc: String = if trimmed.chars().count() > 1200 {
            let prefix: String = trimmed.chars().take(1197).collect();
            format!("{prefix}...")
        } else {
            trimmed.to_owned()
        };
        let guid = format!("{guid_prefix}-{idx}-{}", item_title.replace(' ', "-"));
        xml.push_str("    <item>\n");
        xml.push_str(&format!(
            "      <title>{}</title>\n",
            xml_escape(item_title)
        ));
        xml.push_str(&format!(
            "      <link>{}</link>\n",
            xml_escape(changelog_url)
        ));
        xml.push_str(&format!(
            "      <guid isPermaLink=\"false\">{}</guid>\n",
            xml_escape(&guid)
        ));
        if let Some(d) = date_opt.as_deref().and_then(rfc2822_date) {
            xml.push_str(&format!("      <pubDate>{d}</pubDate>\n"));
        }
        xml.push_str(&format!(
            "      <description>{}</description>\n",
            xml_escape(&desc)
        ));
        xml.push_str("    </item>\n");
    }
    xml.push_str("  </channel>\n</rss>\n");
    xml
}

#[derive(Debug, Clone)]
pub enum ManifestVal {
    Str(String),
    Int(u64),
    Bool(bool),
    Float(f64),
    RawJson(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CssAssetEntry {
    pub path: String,
    pub raw_bytes: u64,
    pub gzip_bytes: u64,
    pub sha256: String,
}

#[derive(Debug, Clone)]
pub struct BuildManifest {
    pub git_sha: String,
    pub version: String,
    pub origin: String,
    pub base_path: String,
    pub route_count: usize,
    pub js_file_count: usize,
    pub wasm_file_count: usize,
    pub max_page_gzip_bytes: usize,
    pub total_bytes: u64,
    pub broken_link_count: usize,
    pub nx_css_sha256: String,
    pub tier1_js_bytes: u64,
    pub css_assets: Vec<CssAssetEntry>,
    pub extras: BTreeMap<String, ManifestVal>,
}

impl BuildManifest {
    pub fn to_json_string(&self) -> String {
        let mut out = String::from("{\n");
        let push_kv = |buf: &mut String, key: &str, val: &str, comma: bool| {
            buf.push_str("  \"");
            buf.push_str(&json_escape(key));
            buf.push_str("\": ");
            buf.push_str(val);
            if comma {
                buf.push(',');
            }
            buf.push('\n');
        };
        push_kv(&mut out, "schema_version", "2", true);
        push_kv(
            &mut out,
            "git_sha",
            &format!("\"{}\"", json_escape(&self.git_sha)),
            true,
        );
        push_kv(
            &mut out,
            "version",
            &format!("\"{}\"", json_escape(&self.version)),
            true,
        );
        push_kv(
            &mut out,
            "origin",
            &format!("\"{}\"", json_escape(&self.origin)),
            true,
        );
        push_kv(
            &mut out,
            "base_path",
            &format!("\"{}\"", json_escape(&self.base_path)),
            true,
        );
        push_kv(&mut out, "route_count", &self.route_count.to_string(), true);
        push_kv(
            &mut out,
            "js_file_count",
            &self.js_file_count.to_string(),
            true,
        );
        push_kv(
            &mut out,
            "wasm_file_count",
            &self.wasm_file_count.to_string(),
            true,
        );
        push_kv(
            &mut out,
            "max_page_gzip_bytes",
            &self.max_page_gzip_bytes.to_string(),
            true,
        );
        push_kv(&mut out, "total_bytes", &self.total_bytes.to_string(), true);
        push_kv(
            &mut out,
            "broken_link_count",
            &self.broken_link_count.to_string(),
            true,
        );
        push_kv(
            &mut out,
            "nx_css_sha256",
            &format!("\"{}\"", json_escape(&self.nx_css_sha256)),
            true,
        );
        push_kv(
            &mut out,
            "tier1_js_bytes",
            &self.tier1_js_bytes.to_string(),
            true,
        );
        let mut sorted_css = self.css_assets.clone();
        sorted_css.sort_by(|a, b| a.path.cmp(&b.path));
        let mut css_json = String::from("[");
        for (idx, entry) in sorted_css.iter().enumerate() {
            if idx > 0 {
                css_json.push_str(", ");
            }
            css_json.push_str(&format!(
                "{{\"path\": \"{}\", \"raw_bytes\": {}, \"gzip_bytes\": {}, \"sha256\": \"{}\"}}",
                json_escape(&entry.path),
                entry.raw_bytes,
                entry.gzip_bytes,
                json_escape(&entry.sha256)
            ));
        }
        css_json.push(']');
        push_kv(&mut out, "css_assets", &css_json, !self.extras.is_empty());
        for (idx, (k, v)) in self.extras.iter().enumerate() {
            let formatted = match v {
                ManifestVal::Str(s) => format!("\"{}\"", json_escape(s)),
                ManifestVal::Int(n) => n.to_string(),
                ManifestVal::Bool(b) => b.to_string(),
                ManifestVal::Float(f) => format!("{f:.4}"),
                ManifestVal::RawJson(raw) => raw.clone(),
            };
            let more = idx + 1 < self.extras.len();
            push_kv(&mut out, k, &formatted, more);
        }
        out.push_str("}\n");
        out
    }

    pub fn write_to(&self, out_dir: &Path) -> Result<(), SiteError> {
        write_atomic_nofollow(
            &out_dir.join("build-manifest.json"),
            self.to_json_string().as_bytes(),
        )
    }
}

pub fn resolve_git_sha(repo_root: &Path) -> String {
    if let Ok(sha) = std::env::var("PN_GIT_SHA")
        && !sha.trim().is_empty()
    {
        return sha.trim().to_owned();
    }
    if let Ok(sha) = std::env::var("GITHUB_SHA")
        && !sha.trim().is_empty()
    {
        return sha.trim().to_owned();
    }
    if let Ok(output) = std::process::Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(repo_root)
        .output()
        && output.status.success()
        && let Ok(text) = String::from_utf8(output.stdout)
    {
        let trimmed = text.trim();
        if !trimmed.is_empty() {
            return trimmed.to_owned();
        }
    }
    "unknown".to_owned()
}

/// Pure-Rust FIPS 180-4 SHA-256 digest for Subresource Integrity (zero external crates).
pub fn sha256_bytes(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a_2f98,
        0x7137_4491,
        0xb5c0_fbcf,
        0xe9b5_dba5,
        0x3956_c25b,
        0x59f1_11f1,
        0x923f_82a4,
        0xab1c_5ed5,
        0xd807_aa98,
        0x1283_5b01,
        0x2431_85be,
        0x550c_7dc3,
        0x72be_5d74,
        0x80de_b1fe,
        0x9bdc_06a7,
        0xc19b_f174,
        0xe49b_69c1,
        0xefbe_4786,
        0x0fc1_9dc6,
        0x240c_a1cc,
        0x2de9_2c6f,
        0x4a74_84aa,
        0x5cb0_a9dc,
        0x76f9_88da,
        0x983e_5152,
        0xa831_c66d,
        0xb003_27c8,
        0xbf59_7fc7,
        0xc6e0_0bf3,
        0xd5a7_9147,
        0x06ca_6351,
        0x1429_2967,
        0x27b7_0a85,
        0x2e1b_2138,
        0x4d2c_6dfc,
        0x5338_0d13,
        0x650a_7354,
        0x766a_0abb,
        0x81c2_c92e,
        0x9272_2c85,
        0xa2bf_e8a1,
        0xa81a_664b,
        0xc24b_8b70,
        0xc76c_51a3,
        0xd192_e819,
        0xd699_0624,
        0xf40e_3585,
        0x106a_a070,
        0x19a4_c116,
        0x1e37_6c08,
        0x2748_774c,
        0x34b0_bcb5,
        0x391c_0cb3,
        0x4ed8_aa4a,
        0x5b9c_ca4f,
        0x682e_6ff3,
        0x748f_82ee,
        0x78a5_636f,
        0x84c8_7814,
        0x8cc7_0208,
        0x90be_fffa,
        0xa450_6ceb,
        0xbef9_a3f7,
        0xc671_78f2,
    ];
    let mut state: [u32; 8] = [
        0x6a09_e667,
        0xbb67_ae85,
        0x3c6e_f372,
        0xa54f_f53a,
        0x510e_527f,
        0x9b05_688c,
        0x1f83_d9ab,
        0x5be0_cd19,
    ];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut padded = Vec::with_capacity(data.len() + 72);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while padded.len() % 64 != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());
    for block in padded.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for (i, slot) in w[..16].iter_mut().enumerate() {
            let b = &block[i * 4..i * 4 + 4];
            *slot = u32::from_be_bytes([b[0], b[1], b[2], b[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = state;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        state[0] = state[0].wrapping_add(a);
        state[1] = state[1].wrapping_add(b);
        state[2] = state[2].wrapping_add(c);
        state[3] = state[3].wrapping_add(d);
        state[4] = state[4].wrapping_add(e);
        state[5] = state[5].wrapping_add(f);
        state[6] = state[6].wrapping_add(g);
        state[7] = state[7].wrapping_add(h);
    }
    let mut out = [0u8; 32];
    for (i, word) in state.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

/// Encode raw bytes as standard RFC 4648 base64.
pub fn base64_encode(bytes: &[u8]) -> String {
    const LUT: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = if chunk.len() > 1 {
            u32::from(chunk[1])
        } else {
            0
        };
        let b2 = if chunk.len() > 2 {
            u32::from(chunk[2])
        } else {
            0
        };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(LUT[((triple >> 18) & 0x3f) as usize] as char);
        out.push(LUT[((triple >> 12) & 0x3f) as usize] as char);
        out.push(if chunk.len() > 1 {
            LUT[((triple >> 6) & 0x3f) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            LUT[(triple & 0x3f) as usize] as char
        } else {
            '='
        });
    }
    out
}

/// Compute `sha256-<base64>` SRI digest for an asset byte slice.
pub fn sha256_sri(bytes: &[u8]) -> String {
    format!("sha256-{}", base64_encode(&sha256_bytes(bytes)))
}

/// Compute lowercase 64-hex-char SHA-256 digest.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = sha256_bytes(bytes);
    let mut out = String::with_capacity(64);
    for byte in &digest {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// Compute lowercase 12-hex-char SHA-256 content-address prefix.
pub fn sha256_hex12(bytes: &[u8]) -> String {
    let digest = sha256_bytes(bytes);
    let mut out = String::with_capacity(12);
    for byte in &digest[..6] {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

#[cfg(test)]
mod feed_tests {
    use super::*;

    #[test]
    fn changelog_rss_truncates_at_1200_chars_and_emits_rfc2822_pubdate() {
        let long_body = "x".repeat(1500);
        let md = format!("## [0.0.1] - 2026-12-25\n{long_body}\n");
        let resolver = UrlResolver {
            origin: "https://prangri.dev".to_owned(),
            base_path: String::new(),
            asset_versions: BTreeMap::new(),
        };
        let xml = build_changelog_rss(
            "Prangri Changelog",
            "Release feed.",
            &md,
            "https://github.com/Tantrh/prangri/blob/main/CHANGELOG.md",
            &resolver,
            "0.0.1",
            "prangri-changelog",
        );
        assert!(xml.contains("<pubDate>Fri, 25 Dec 2026 00:00:00 +0000</pubDate>"));
        assert!(xml.contains("prangri-changelog-0-[0.0.1]---2026-12-25"));
        let start = xml.rfind("<description>").map(|i| i + 13).unwrap_or(0);
        let end = xml[start..].find("</description>").unwrap_or(0);
        assert_eq!(xml[start..start + end].chars().count(), 1200);
        assert!(xml[start..start + end].ends_with("..."));
    }

    #[test]
    fn cloudflare_headers_mark_hashed_css_stems_immutable() {
        for stem in [
            "/assets/site.*",
            "/assets/themes.*",
            "/assets/nx.*",
            "/assets/flagship.*",
        ] {
            let block = format!(
                "{stem}\n  ! Cache-Control\n  Cache-Control: public, max-age=31536000, immutable"
            );
            assert!(
                CLOUDFLARE_HEADERS.contains(&block),
                "missing immutable header rule for {stem}"
            );
        }
    }
}
