use crate::core::edge::{CssAssetEntry, SiteTarget, sha256_hex};
use crate::core::error::SiteError;
use crate::core::png::{
    PNG_SIGNATURE, probe_image_dimensions, probe_png_dims, read_regular_file_capped,
};
use flate2::{Compression, GzBuilder};
use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

const MAX_VERIFY_SCAN_DEPTH: usize = 32;
const MAX_VERIFY_SCAN_ENTRIES: usize = 32_768;
const MAX_VERIFY_ASSET_BYTES: u64 = 16 * 1024 * 1024;
const MAX_VERIFY_TEXT_BYTES: u64 = 8 * 1024 * 1024;

fn is_real_dir(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| !m.file_type().is_symlink() && m.file_type().is_dir())
}

fn is_real_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| !m.file_type().is_symlink() && m.file_type().is_file())
}

fn is_extended_invisible(ch: char) -> bool {
    matches!(
        ch,
        '\u{00AD}'
            | '\u{034F}'
            | '\u{0600}'..='\u{0605}'
            | '\u{061C}'
            | '\u{06DD}'
            | '\u{070F}'
            | '\u{0890}'..='\u{0891}'
            | '\u{08E2}'
            | '\u{115F}'..='\u{1160}'
            | '\u{17B4}'..='\u{17B5}'
            | '\u{180B}'..='\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{3164}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{FFF9}'..='\u{FFFB}'
            | '\u{1BCA0}'..='\u{1BCA3}'
            | '\u{1D173}'..='\u{1D17A}'
            | '\u{E0000}'..='\u{E007F}'
    )
}

fn is_safe_local_asset_url(url: &str, expected_rel: &str) -> bool {
    if url.is_empty()
        || url.contains("://")
        || url.starts_with("//")
        || url.contains('\\')
        || url.contains('#')
        || url.contains("..")
        || url
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || is_extended_invisible(c))
    {
        return false;
    }
    let (path_part, query_ok) = match url.split_once('?') {
        Some((p, q)) => (
            p,
            q.strip_prefix("v=").is_some_and(|v| {
                !v.is_empty() && v.len() <= 16 && v.bytes().all(|b| b.is_ascii_hexdigit())
            }),
        ),
        None => (url, true),
    };
    let expected_slash = format!("/{expected_rel}");
    query_ok
        && (path_part == expected_rel
            || path_part == expected_slash
            || path_part.ends_with(&expected_slash))
}

fn find_html_tag_end(s: &str) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut i = 0usize;
    let mut quote: Option<u8> = None;
    while i < bytes.len() {
        let b = bytes[i];
        match quote {
            Some(q) => {
                if b == q {
                    quote = None;
                }
            }
            None => match b {
                b'"' | b'\'' => quote = Some(b),
                b'>' => return Some(i),
                _ => {}
            },
        }
        i += 1;
    }
    None
}

fn extract_tag_attr(tag: &str, attr: &str) -> Option<String> {
    let bytes = tag.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() && !bytes[i].is_ascii_whitespace() && !matches!(bytes[i], b'>' | b'/') {
        i += 1;
    }
    let mut found: Option<String> = None;
    let mut after_quoted = false;
    while i < bytes.len() {
        let saw_sep = bytes[i].is_ascii_whitespace() || bytes[i] == b'/';
        while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == b'/') {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] == b'>' {
            break;
        }
        if !saw_sep && !after_quoted {
            return None;
        }
        let name_start = i;
        while i < bytes.len()
            && !bytes[i].is_ascii_whitespace()
            && !matches!(bytes[i], b'=' | b'>' | b'/')
        {
            i += 1;
        }
        let name = &tag[name_start..i];
        after_quoted = false;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] != b'=' {
            if name.eq_ignore_ascii_case(attr) {
                return None;
            }
            continue;
        }
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let val = if i < bytes.len() && matches!(bytes[i], b'"' | b'\'') {
            let quote = bytes[i];
            i += 1;
            let val_start = i;
            while i < bytes.len() && bytes[i] != quote {
                i += 1;
            }
            if i >= bytes.len() {
                return None;
            }
            let v = &tag[val_start..i];
            i += 1;
            after_quoted = true;
            v
        } else {
            let val_start = i;
            while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' {
                i += 1;
            }
            &tag[val_start..i]
        };
        if name.eq_ignore_ascii_case(attr) {
            if found.is_some() {
                return None;
            }
            found = Some(val.to_owned());
        }
    }
    found
}

fn tag_has_event_handler_attr(tag: &str) -> bool {
    let bytes = tag.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() && !bytes[i].is_ascii_whitespace() && !matches!(bytes[i], b'>' | b'/') {
        i += 1;
    }
    while i < bytes.len() {
        while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == b'/') {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] == b'>' {
            break;
        }
        let name_start = i;
        while i < bytes.len()
            && !bytes[i].is_ascii_whitespace()
            && !matches!(bytes[i], b'=' | b'>' | b'/')
        {
            i += 1;
        }
        let name = &tag[name_start..i];
        if name.len() >= 2 && name[..2].eq_ignore_ascii_case("on") {
            return true;
        }
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] != b'=' {
            continue;
        }
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i < bytes.len() && matches!(bytes[i], b'"' | b'\'') {
            let quote = bytes[i];
            i += 1;
            while i < bytes.len() && bytes[i] != quote {
                i += 1;
            }
            if i >= bytes.len() {
                return true;
            }
            i += 1;
        } else {
            while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' {
                i += 1;
            }
        }
    }
    false
}

fn read_verify_utf8_capped(path: &Path, max_bytes: u64) -> Result<String, SiteError> {
    let bytes = read_regular_file_capped(path, max_bytes)?;
    String::from_utf8(bytes).map_err(|e| {
        SiteError::InvalidInput(format!("file '{}' is not valid UTF-8: {e}", path.display()))
    })
}

pub const PAGE_GZIP_SOFT_WARN: usize = 61_440;
pub const PAGE_GZIP_HARD_CAP: usize = 153_600;
pub const SITE_CSS_GZIP_HARD_CAP: usize = 32_768;
pub const NX_CSS_GZIP_HARD_CAP: usize = 12_288;
pub const EXPECTED_NX_CSS_SHA256: &str =
    "1104b91ba98b2af55f69ebdbb8181480f865d9683bcb1638866111870ca37b1f";
pub const PROOF_PNG_HARD_CAP: u64 = 102_400;
pub const SITE_TOTAL_HARD_CAP: u64 = 16 * 1024 * 1024;
pub const WEBSITE_TOTAL_HARD_CAP: u64 = 32 * 1024 * 1024;
pub const ARCADE_WASM_GZIP_HARD_CAP: usize = 512_000;
pub const ARCADE_BOOT_JS_GZIP_HARD_CAP: usize = 4_096;
pub const ISLAND_WASM_GZIP_HARD_CAP: usize = 122_880;
pub const ISLAND_BOOT_JS_GZIP_HARD_CAP: usize = 4_096;
pub const FLAGSHIP_WASM_GZIP_HARD_CAP: usize = 512_000;
pub const FLAGSHIP_BOOT_JS_GZIP_HARD_CAP: usize = 12_288;
pub const FLAGSHIP_CSS_GZIP_HARD_CAP: usize = 16_384;
const FLAGSHIP_PREFIX: &str = "assets/flagship/";
const FLAGSHIP_JS_SUFFIX: &str = "-pn_flagship.js";
const FLAGSHIP_WASM_SUFFIX: &str = "-pn_flagship.wasm";
const FLAGSHIP_ROUTES: &[(&str, &str, &str, &str)] = &[
    ("play/skyrail/index.html", "/play/skyrail/*", "1", "8"),
    ("play/prism/index.html", "/play/prism/*", "2", "9"),
    ("play/shatter/index.html", "/play/shatter/*", "3", "8"),
    ("play/beacon/index.html", "/play/beacon/*", "4", "8"),
    ("play/ricochet/index.html", "/play/ricochet/*", "5", "8"),
    ("play/apex/index.html", "/play/apex/*", "6", "8"),
    ("play/pulsar/index.html", "/play/pulsar/*", "7", "8"),
    ("play/prismputt/index.html", "/play/prismputt/*", "8", "8"),
    ("play/prismcue/index.html", "/play/prismcue/*", "9", "8"),
    ("play/prismbowl/index.html", "/play/prismbowl/*", "10", "8"),
    ("play/prismrink/index.html", "/play/prismrink/*", "11", "8"),
    (
        "play/prismstack/index.html",
        "/play/prismstack/*",
        "12",
        "8",
    ),
    ("play/prismmaze/index.html", "/play/prismmaze/*", "13", "8"),
    (
        "play/prismcycle/index.html",
        "/play/prismcycle/*",
        "14",
        "8",
    ),
    ("play/prismroll/index.html", "/play/prismroll/*", "15", "8"),
    (
        "play/prismcross/index.html",
        "/play/prismcross/*",
        "16",
        "8",
    ),
    ("play/prismtank/index.html", "/play/prismtank/*", "17", "8"),
    ("play/prismhop/index.html", "/play/prismhop/*", "18", "8"),
    (
        "play/prisminvade/index.html",
        "/play/prisminvade/*",
        "19",
        "8",
    ),
    (
        "play/prismbomber/index.html",
        "/play/prismbomber/*",
        "20",
        "8",
    ),
    (
        "play/prismmeteor/index.html",
        "/play/prismmeteor/*",
        "21",
        "8",
    ),
    (
        "play/prismmissile/index.html",
        "/play/prismmissile/*",
        "22",
        "8",
    ),
    (
        "play/prismlander/index.html",
        "/play/prismlander/*",
        "23",
        "8",
    ),
    (
        "play/prismviper/index.html",
        "/play/prismviper/*",
        "24",
        "8",
    ),
    (
        "play/prismvortex/index.html",
        "/play/prismvortex/*",
        "25",
        "8",
    ),
    ("play/prismdig/index.html", "/play/prismdig/*", "26", "8"),
    (
        "play/prismdefend/index.html",
        "/play/prismdefend/*",
        "27",
        "8",
    ),
    (
        "play/prismjoust/index.html",
        "/play/prismjoust/*",
        "28",
        "8",
    ),
    (
        "play/prismclimb/index.html",
        "/play/prismclimb/*",
        "29",
        "8",
    ),
    (
        "play/prismblitz/index.html",
        "/play/prismblitz/*",
        "30",
        "8",
    ),
    (
        "play/prismslice/index.html",
        "/play/prismslice/*",
        "31",
        "8",
    ),
    (
        "play/prismburst/index.html",
        "/play/prismburst/*",
        "32",
        "8",
    ),
];
const ISLAND_ROUTE_REL: &str = "play/studio/index.html";
const ISLAND_HEADER_PAT: &str = "/play/studio/*";
const ISLAND_PREFIX: &str = "assets/islands/";
const ISLAND_JS_SUFFIX: &str = "-pn_island.js";
const ISLAND_WASM_SUFFIX: &str = "-pn_island.wasm";
const ARCADE_ROUTES: &[(&str, &str, &str)] = &[
    ("play/capsule/index.html", "/play/capsule/*", "1"),
    ("play/tile/index.html", "/play/tile/*", "2"),
    ("play/contrast/index.html", "/play/contrast/*", "3"),
    ("play/seam/index.html", "/play/seam/*", "4"),
    ("play/text/index.html", "/play/text/*", "5"),
    ("play/input/index.html", "/play/input/*", "6"),
];
const ARCADE_BOOT_REL: &str = "assets/arcade/boot.js";
const ARCADE_WASM_REL: &str = "assets/arcade/pn_arcade.wasm";

fn arcade_route_meta(rel_out: &str) -> Option<(&'static str, &'static str, &'static str)> {
    ARCADE_ROUTES
        .iter()
        .copied()
        .find(|(r, _, _)| *r == rel_out)
}

#[derive(Debug, Clone)]
pub struct VerifyStats {
    pub js_file_count: usize,
    pub wasm_file_count: usize,
    pub max_page_gzip_bytes: usize,
    pub total_bytes: u64,
    pub broken_link_count: usize,
    pub tier1_js_bytes: u64,
    pub css_assets: Vec<CssAssetEntry>,
}

pub fn deterministic_gzip_len(bytes: &[u8]) -> Result<usize, SiteError> {
    let mut encoder = GzBuilder::new()
        .mtime(0)
        .operating_system(0)
        .write(Vec::new(), Compression::best());
    encoder.write_all(bytes)?;
    Ok(encoder.finish()?.len())
}

fn verify_favicons(out_dir: &Path) -> Result<(), SiteError> {
    let cap = crate::core::og::FAVICON_HARD_CAP;
    for rel in [
        "favicon.ico",
        "assets/favicon-32x32.png",
        "assets/apple-touch-icon.png",
    ] {
        let p = out_dir.join(rel);
        if !is_real_file(&p) {
            return Err(SiteError::InvalidInput(format!(
                "Missing required favicon artifact '{rel}'."
            )));
        }
        let bytes = read_regular_file_capped(&p, cap as u64)?;
        if bytes.is_empty() || bytes.len() > cap {
            return Err(SiteError::BudgetExceeded(format!(
                "Favicon '{rel}' size {} B out of range (1..={cap} B).",
                bytes.len()
            )));
        }
        if rel.ends_with(".ico") {
            if bytes.len() <= 22
                || bytes[..8] != [0, 0, 1, 0, 1, 0, 32, 32]
                || !bytes[22..].starts_with(PNG_SIGNATURE)
            {
                return Err(SiteError::InvalidInput(format!(
                    "Favicon '{rel}' missing valid PNG-in-ICO header."
                )));
            }
        } else if !bytes.starts_with(PNG_SIGNATURE) {
            return Err(SiteError::InvalidInput(format!(
                "Favicon '{rel}' has invalid PNG signature."
            )));
        }
    }
    Ok(())
}

const OG_CARD_HARD_CAP: usize = 65_536;

fn verify_route_og_cards(out_dir: &Path) -> Result<(), SiteError> {
    let og_dir = out_dir.join("assets/og");
    if !is_real_dir(&og_dir) {
        return Err(SiteError::SecurityViolation(
            "OG card directory 'assets/og' must be a regular non-symlink directory.".to_owned(),
        ));
    }
    for name in ["studio.png", "proofs.png"] {
        let p = og_dir.join(name);
        if !is_real_file(&p) {
            return Err(SiteError::InvalidInput(format!(
                "Missing required route OG card 'assets/og/{name}'."
            )));
        }
    }
    for (idx, entry) in fs::read_dir(&og_dir)?.enumerate() {
        if idx >= MAX_VERIFY_SCAN_ENTRIES {
            return Err(SiteError::BudgetExceeded(format!(
                "OG card directory '{}' exceeded {MAX_VERIFY_SCAN_ENTRIES} entries.",
                og_dir.display()
            )));
        }
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("png") {
            continue;
        }
        let bytes = read_regular_file_capped(&path, OG_CARD_HARD_CAP as u64)?;
        if bytes.is_empty() || bytes.len() > OG_CARD_HARD_CAP {
            return Err(SiteError::BudgetExceeded(format!(
                "OG card '{}' size {} B is out of range (1..={OG_CARD_HARD_CAP} B).",
                path.display(),
                bytes.len()
            )));
        }
        if !bytes.starts_with(PNG_SIGNATURE) {
            return Err(SiteError::InvalidInput(format!(
                "OG card '{}' has invalid PNG signature.",
                path.display()
            )));
        }
    }
    Ok(())
}

pub fn verify_site(
    repo_root: &Path,
    out_dir: &Path,
    base_path: &str,
) -> Result<VerifyStats, SiteError> {
    verify_site_with_arcade(repo_root, out_dir, base_path, false)
}

pub fn verify_site_with_arcade(
    repo_root: &Path,
    out_dir: &Path,
    base_path: &str,
    arcade_active: bool,
) -> Result<VerifyStats, SiteError> {
    verify_site_for_target(
        repo_root,
        out_dir,
        base_path,
        arcade_active,
        SiteTarget::Website,
    )
}

pub fn verify_site_for_target(
    repo_root: &Path,
    out_dir: &Path,
    base_path: &str,
    arcade_active: bool,
    target: SiteTarget,
) -> Result<VerifyStats, SiteError> {
    verify_site_full(repo_root, out_dir, base_path, arcade_active, false, target)
}

pub fn verify_site_full(
    repo_root: &Path,
    out_dir: &Path,
    base_path: &str,
    arcade_active: bool,
    island_active: bool,
    target: SiteTarget,
) -> Result<VerifyStats, SiteError> {
    verify_site_all(
        repo_root,
        out_dir,
        base_path,
        arcade_active,
        island_active,
        false,
        target,
    )
}

pub fn verify_site_all(
    repo_root: &Path,
    out_dir: &Path,
    base_path: &str,
    arcade_active: bool,
    island_active: bool,
    flagship_active: bool,
    target: SiteTarget,
) -> Result<VerifyStats, SiteError> {
    let repo_js = count_repo_js_files(repo_root)?;
    if repo_js > 0 {
        return Err(SiteError::SecurityViolation(format!(
            "Repository contains {repo_js} tracked/source .js file(s)."
        )));
    }

    let allow_flagship = target == SiteTarget::Website && flagship_active;
    let mut acc = WalkAcc::default();
    let mut visited = 0usize;
    walk_out(out_dir, out_dir, 0, &mut visited, &mut acc)?;

    let mut island_js_rels = Vec::new();
    let mut island_wasm_rels = Vec::new();
    let mut flagship_js_rels = Vec::new();
    let mut flagship_wasm_rels = Vec::new();
    for rel in &acc.js_files {
        if arcade_active && rel == ARCADE_BOOT_REL {
            continue;
        }
        if island_active && rel.starts_with(ISLAND_PREFIX) && rel.ends_with(ISLAND_JS_SUFFIX) {
            island_js_rels.push(rel.clone());
            continue;
        }
        if allow_flagship && rel.starts_with(FLAGSHIP_PREFIX) && rel.ends_with(FLAGSHIP_JS_SUFFIX) {
            flagship_js_rels.push(rel.clone());
            continue;
        }
        return Err(SiteError::SecurityViolation(format!(
            "Unexpected .js file '{rel}' in static output."
        )));
    }
    let tier1_js_bytes = 0u64;
    for rel in &acc.wasm_files {
        if arcade_active && rel == ARCADE_WASM_REL {
            continue;
        }
        if island_active && rel.starts_with(ISLAND_PREFIX) && rel.ends_with(ISLAND_WASM_SUFFIX) {
            island_wasm_rels.push(rel.clone());
            continue;
        }
        if allow_flagship && rel.starts_with(FLAGSHIP_PREFIX) && rel.ends_with(FLAGSHIP_WASM_SUFFIX)
        {
            flagship_wasm_rels.push(rel.clone());
            continue;
        }
        return Err(SiteError::SecurityViolation(format!(
            "Unexpected .wasm file '{rel}' in static output."
        )));
    }
    let flagship_pair = if allow_flagship {
        if flagship_js_rels.len() != 1 || flagship_wasm_rels.len() != 1 {
            return Err(SiteError::SecurityViolation(format!(
                "Flagship mode expects 1 JS and 1 WASM under {FLAGSHIP_PREFIX}, found js={} wasm={}.",
                flagship_js_rels.len(),
                flagship_wasm_rels.len()
            )));
        }
        let js_rel = flagship_js_rels[0].clone();
        let wasm_rel = flagship_wasm_rels[0].clone();
        verify_content_addressed_asset(
            out_dir,
            &js_rel,
            FLAGSHIP_PREFIX,
            FLAGSHIP_JS_SUFFIX,
            FLAGSHIP_BOOT_JS_GZIP_HARD_CAP,
        )?;
        verify_content_addressed_asset(
            out_dir,
            &wasm_rel,
            FLAGSHIP_PREFIX,
            FLAGSHIP_WASM_SUFFIX,
            FLAGSHIP_WASM_GZIP_HARD_CAP,
        )?;
        Some((js_rel, wasm_rel))
    } else {
        None
    };
    let island_pair = if island_active {
        if island_js_rels.len() != 1 || island_wasm_rels.len() != 1 {
            return Err(SiteError::SecurityViolation(format!(
                "Island mode expects exactly 1 JS and 1 WASM under {ISLAND_PREFIX}, found js={} wasm={}.",
                island_js_rels.len(),
                island_wasm_rels.len()
            )));
        }
        let js_rel = island_js_rels[0].clone();
        let wasm_rel = island_wasm_rels[0].clone();
        verify_content_addressed_asset(
            out_dir,
            &js_rel,
            ISLAND_PREFIX,
            ISLAND_JS_SUFFIX,
            ISLAND_BOOT_JS_GZIP_HARD_CAP,
        )?;
        verify_content_addressed_asset(
            out_dir,
            &wasm_rel,
            ISLAND_PREFIX,
            ISLAND_WASM_SUFFIX,
            ISLAND_WASM_GZIP_HARD_CAP,
        )?;
        Some((js_rel, wasm_rel))
    } else {
        None
    };
    if arcade_active {
        let wasm_path = out_dir.join(ARCADE_WASM_REL);
        let boot_path = out_dir.join(ARCADE_BOOT_REL);
        if !is_real_file(&wasm_path) || !is_real_file(&boot_path) {
            return Err(SiteError::SecurityViolation(
                "Arcade mode enabled but staged assets/arcade/ files are missing.".to_owned(),
            ));
        }
        let wasm_gz = deterministic_gzip_len(&read_regular_file_capped(
            &wasm_path,
            MAX_VERIFY_ASSET_BYTES,
        )?)?;
        let boot_gz = deterministic_gzip_len(&read_regular_file_capped(
            &boot_path,
            MAX_VERIFY_TEXT_BYTES,
        )?)?;
        if wasm_gz > ARCADE_WASM_GZIP_HARD_CAP {
            return Err(SiteError::BudgetExceeded(format!(
                "{ARCADE_WASM_REL} gzip {wasm_gz} B exceeds {ARCADE_WASM_GZIP_HARD_CAP} B cap."
            )));
        }
        if boot_gz > ARCADE_BOOT_JS_GZIP_HARD_CAP {
            return Err(SiteError::BudgetExceeded(format!(
                "{ARCADE_BOOT_REL} gzip {boot_gz} B exceeds {ARCADE_BOOT_JS_GZIP_HARD_CAP} B cap."
            )));
        }
    }
    let js_count = acc.js_files.len();
    let wasm_count = acc.wasm_files.len();
    let total_bytes = acc.total_bytes;
    let html_files = acc.html_files;
    let all_rel_paths = acc.all_rel_paths;

    for rel in &all_rel_paths {
        if rel.contains("brand/drafts/") || rel.contains("brand/social/") {
            return Err(SiteError::SecurityViolation(format!(
                "Forbidden archive asset leaked into output: {rel}"
            )));
        }
        if rel.ends_with(".html")
            || rel.ends_with(".xml")
            || rel.ends_with(".txt")
            || rel.ends_with(".svg")
        {
            let full = out_dir.join(rel);
            let raw = read_regular_file_capped(&full, MAX_VERIFY_TEXT_BYTES)?;
            let text = String::from_utf8_lossy(&raw);
            check_legacy_sharbhdev_urls(rel, &text)?;
        }
        if rel.starts_with("assets/proofs/") && rel.ends_with(".png") {
            let full = out_dir.join(rel);
            let bytes = read_regular_file_capped(&full, PROOF_PNG_HARD_CAP)?;
            if bytes.len() as u64 > PROOF_PNG_HARD_CAP {
                return Err(SiteError::BudgetExceeded(format!(
                    "Proof PNG {rel} ({} B) exceeds {PROOF_PNG_HARD_CAP} B cap.",
                    bytes.len()
                )));
            }
            if !bytes.starts_with(PNG_SIGNATURE) || probe_png_dims(&bytes).is_none() {
                return Err(SiteError::InvalidInput(format!(
                    "Proof PNG {rel} has invalid PNG header."
                )));
            }
        }
    }

    verify_route_og_cards(out_dir)?;
    verify_favicons(out_dir)?;

    let total_cap = match target {
        SiteTarget::Website => WEBSITE_TOTAL_HARD_CAP,
        SiteTarget::GhPages => SITE_TOTAL_HARD_CAP,
    };
    if total_bytes > total_cap {
        return Err(SiteError::BudgetExceeded(format!(
            "Output size {total_bytes} B exceeds {total_cap} B cap."
        )));
    }

    match target {
        SiteTarget::Website => {
            let headers_path = out_dir.join("_headers");
            if !is_real_file(&headers_path) {
                return Err(SiteError::SecurityViolation(
                    "Output missing Cloudflare _headers file.".to_owned(),
                ));
            }
            let headers = read_verify_utf8_capped(&headers_path, MAX_VERIFY_TEXT_BYTES)?;
            verify_cloudflare_headers_all(&headers, arcade_active, island_active, allow_flagship)?;
            let redirects_path = out_dir.join("_redirects");
            if !is_real_file(&redirects_path) {
                return Err(SiteError::SecurityViolation(
                    "Output missing Cloudflare _redirects file.".to_owned(),
                ));
            }
            let redirects = read_verify_utf8_capped(&redirects_path, MAX_VERIFY_TEXT_BYTES)?;
            let html_rels: Vec<String> = html_files
                .iter()
                .map(|p| {
                    p.strip_prefix(out_dir)
                        .unwrap_or(p)
                        .to_string_lossy()
                        .replace('\\', "/")
                })
                .collect();
            verify_redirects_no_static_shadowing(&redirects, &html_rels)?;
        }
        SiteTarget::GhPages => {
            if !is_real_file(&out_dir.join(".nojekyll")) {
                return Err(SiteError::SecurityViolation(
                    "gh-pages output missing .nojekyll file.".to_owned(),
                ));
            }
            if fs::symlink_metadata(out_dir.join("_headers")).is_ok() {
                return Err(SiteError::SecurityViolation(
                    "gh-pages output must not include Cloudflare _headers.".to_owned(),
                ));
            }
        }
    }

    let css_assets = verify_top_level_css_assets(out_dir, allow_flagship)?;

    let mut broken = 0usize;
    let mut max_gzip = 0usize;
    let mut seen_titles: BTreeSet<String> = BTreeSet::new();

    for path in &html_files {
        let bytes = read_regular_file_capped(path, MAX_VERIFY_TEXT_BYTES)?;
        let html = String::from_utf8_lossy(&bytes).into_owned();
        let lower = html.to_ascii_lowercase();
        let rel_out = path
            .strip_prefix(out_dir)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");

        if arcade_active && let Some((_, _, expected_gid)) = arcade_route_meta(&rel_out) {
            verify_arcade_script_tag(out_dir, &rel_out, &html, expected_gid)?;
            if lower.contains("<noscript") {
                return Err(SiteError::SecurityViolation(format!(
                    "{rel_out}: forbidden <noscript> tag; use normal-DOM fallback."
                )));
            }
        } else if let Some((ref js_rel, ref wasm_rel)) = island_pair
            && rel_out == ISLAND_ROUTE_REL
        {
            verify_island_script_tag(out_dir, &rel_out, &html, js_rel, wasm_rel)?;
            if lower.contains("<noscript") {
                return Err(SiteError::SecurityViolation(format!(
                    "{rel_out}: forbidden <noscript> tag; use normal-DOM fallback."
                )));
            }
        } else if let Some((ref js_rel, ref wasm_rel)) = flagship_pair
            && let Some((_, _, gid, grid)) = FLAGSHIP_ROUTES
                .iter()
                .copied()
                .find(|(r, _, _, _)| *r == rel_out)
        {
            verify_flagship_script_tag(out_dir, &rel_out, &html, js_rel, wasm_rel, gid, grid)?;
            if lower.contains("<noscript") {
                return Err(SiteError::SecurityViolation(format!(
                    "{rel_out}: forbidden <noscript> tag; use normal-DOM fallback."
                )));
            }
        } else {
            verify_tier1_no_executable_scripts(Path::new(&rel_out), &html)?;
        }

        for banned in [
            "href=\"javascript:",
            "src=\"javascript:",
            "action=\"javascript:",
            "formaction=\"javascript:",
            "vbscript:",
            "data:text/html",
            "<base",
            "srcdoc=",
            "<iframe",
            "<object",
            "<embed",
            "<applet",
            "style=\"",
            "assets/brand/drafts/",
            "assets/brand/social/",
        ] {
            if lower.contains(banned) {
                return Err(SiteError::SecurityViolation(format!(
                    "{rel_out}: forbidden token '{banned}' detected."
                )));
            }
        }
        if let Some(attr) = find_inline_event_handler(&lower) {
            return Err(SiteError::SecurityViolation(format!(
                "{rel_out}: forbidden inline event handler '{attr}' detected."
            )));
        }

        if target == SiteTarget::GhPages {
            for req in [
                "<meta http-equiv=\"content-security-policy\"",
                "script-src 'none'",
                "<meta name=\"robots\" content=\"noindex",
            ] {
                if !lower.contains(req) {
                    return Err(SiteError::SecurityViolation(format!(
                        "{rel_out}: gh-pages output missing required '{req}'."
                    )));
                }
            }
            if let Some(meta_start) = lower.find("<meta http-equiv=\"content-security-policy\"")
                && let Some(meta_end) = lower[meta_start..].find('>')
                && lower[meta_start..meta_start + meta_end].contains("frame-ancestors")
            {
                return Err(SiteError::SecurityViolation(format!(
                    "{rel_out}: gh-pages meta CSP must not contain 'frame-ancestors'."
                )));
            }
        }

        check_external_assets(&rel_out, &html)?;
        check_pre_ga_html_links(&rel_out, &html)?;
        check_img_dimensions(&rel_out, out_dir, &html, base_path)?;
        check_internal_links(out_dir, &rel_out, &html, base_path, &mut broken)?;
        check_unguarded_emails(&rel_out, &html)?;
        check_m4_selectors_and_hero(&rel_out, &html)?;

        let visible = strip_style_and_svg(&html).to_ascii_lowercase();
        if rel_out == "index.html" {
            check_zone1_terms(&rel_out, &visible)?;
        } else if rel_out == "brand/index.html"
            && let Some(origin_idx) = visible.find("id=\"origin\"")
        {
            let slice = &visible[origin_idx..];
            let end = slice.find("</main>").unwrap_or(slice.len());
            check_zone1_terms("brand/index.html#origin", &slice[..end])?;
        }
        if contains_word_token(&visible, "prx") {
            return Err(SiteError::SecurityViolation(format!(
                "{rel_out}: forbidden legacy prefix 'prx' detected in visible text."
            )));
        }
        for banned_jargon in [
            "goldfish",
            "egm-zoom-out",
            "egm-synthesizer",
            "reviewed via egm",
        ] {
            if visible.contains(banned_jargon) {
                return Err(SiteError::SecurityViolation(format!(
                    "{rel_out}: forbidden internal workflow jargon '{banned_jargon}' detected."
                )));
            }
        }

        let gz_len = deterministic_gzip_len(&bytes)?;
        if gz_len > max_gzip {
            max_gzip = gz_len;
        }
        if rel_out == "reference/index.html" && gz_len > 61_440 {
            return Err(SiteError::BudgetExceeded(format!(
                "{rel_out} gzip size {gz_len} B exceeds 61440 B (60 KiB) cap."
            )));
        }
        if rel_out == "docs/search/index.html" && gz_len > 122_880 {
            return Err(SiteError::BudgetExceeded(format!(
                "{rel_out} gzip size {gz_len} B exceeds 122880 B (120 KiB) cap."
            )));
        }
        if gz_len > PAGE_GZIP_SOFT_WARN && gz_len <= PAGE_GZIP_HARD_CAP {
            eprintln!(
                "WARN: {rel_out} gzip size {gz_len} B exceeds soft target {PAGE_GZIP_SOFT_WARN} B."
            );
        }
        if gz_len > PAGE_GZIP_HARD_CAP {
            return Err(SiteError::BudgetExceeded(format!(
                "{rel_out} gzip size {gz_len} B exceeds {PAGE_GZIP_HARD_CAP} B cap."
            )));
        }

        if rel_out != "404.html"
            && let Some(title) = extract_title(&html)
            && !seen_titles.insert(title.clone())
        {
            return Err(SiteError::InvalidInput(format!(
                "Duplicate <title> '{title}' detected in '{rel_out}'."
            )));
        }
    }

    let llms_path = out_dir.join("llms.txt");
    if is_real_file(&llms_path) {
        let llms = read_verify_utf8_capped(&llms_path, MAX_VERIFY_TEXT_BYTES)?;
        check_pre_ga_markdown_links("llms.txt", &llms)?;
        check_zone1_terms("llms.txt", &llms.to_ascii_lowercase())?;
    }

    if broken > 0 {
        return Err(SiteError::BrokenLink(format!(
            "Found {broken} broken internal link(s)."
        )));
    }

    verify_corpus_propagation(repo_root, out_dir)?;

    Ok(VerifyStats {
        js_file_count: repo_js + js_count,
        wasm_file_count: wasm_count,
        max_page_gzip_bytes: max_gzip,
        total_bytes,
        broken_link_count: broken,
        tier1_js_bytes,
        css_assets,
    })
}

fn verify_corpus_propagation(repo_root: &Path, out_dir: &Path) -> Result<(), SiteError> {
    if !repo_root.join("design").is_dir() {
        return Ok(());
    }
    for subdir in [
        "design",
        "specs",
        "adr",
        "principles",
        "features",
        "research",
        "learn",
    ] {
        let dir = repo_root.join(subdir);
        if !dir.is_dir() {
            continue;
        }
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.ends_with(".md") || name.eq_ignore_ascii_case("README.md") {
                continue;
            }
            let stem = name.trim_end_matches(".md");
            let emitted = out_dir
                .join("docs")
                .join(subdir)
                .join(stem)
                .join("index.html");
            if !emitted.is_file() {
                return Err(SiteError::InvalidInput(format!(
                    "Missing propagated doc route for '{subdir}/{name}' ({}).",
                    emitted.display()
                )));
            }
        }
    }
    let dossiers_dir = repo_root.join("dossiers");
    if dossiers_dir.is_dir() {
        for entry in fs::read_dir(&dossiers_dir)? {
            let entry = entry?;
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            let slug = if path.is_dir() && path.join("README.md").is_file() {
                name
            } else if path.is_file() && name == "sources.md" {
                "sources".to_owned()
            } else {
                continue;
            };
            let emitted = out_dir.join("docs/dossiers").join(&slug).join("index.html");
            if !emitted.is_file() {
                return Err(SiteError::InvalidInput(format!(
                    "Missing propagated dossier route for 'dossiers/{slug}' ({}).",
                    emitted.display()
                )));
            }
        }
    }
    for (subdir, prefix) in [("plan/epics", "epic"), ("plan/tasks", "task")] {
        let dir = repo_root.join(subdir);
        if !dir.is_dir() {
            continue;
        }
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.ends_with(".md") {
                continue;
            }
            let stem = name.trim_end_matches(".md");
            let emitted = out_dir
                .join("docs/plan")
                .join(format!("{prefix}-{stem}"))
                .join("index.html");
            if !emitted.is_file() {
                return Err(SiteError::InvalidInput(format!(
                    "Missing propagated plan route for '{subdir}/{name}' ({}).",
                    emitted.display()
                )));
            }
        }
    }
    Ok(())
}

fn verify_cloudflare_headers_all(
    headers: &str,
    allow_arcade: bool,
    allow_island: bool,
    allow_flagship: bool,
) -> Result<(), SiteError> {
    let mut sections: Vec<(String, Vec<String>)> = Vec::new();
    for line in headers.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if !line.starts_with(' ') && !line.starts_with('\t') {
            sections.push((trimmed.to_owned(), Vec::new()));
        } else if let Some((_, lines)) = sections.last_mut() {
            lines.push(trimmed.to_owned());
        }
    }
    let global = sections
        .iter()
        .find(|(pat, _)| pat == "/*")
        .map(|(_, l)| l.join("\n"))
        .ok_or_else(|| SiteError::SecurityViolation("_headers missing '/*' section.".to_owned()))?;
    for required in [
        "script-src 'none'",
        "img-src 'self'",
        "media-src 'none'",
        "font-src 'self'",
        "frame-ancestors 'none'",
        "form-action 'none'",
        "Cache-Control: no-cache, must-revalidate",
        "X-Frame-Options: DENY",
        "Cross-Origin-Opener-Policy: same-origin",
        "Strict-Transport-Security: max-age=31536000",
        "bluetooth=()",
    ] {
        if !global.contains(required) {
            return Err(SiteError::SecurityViolation(format!(
                "_headers '/*' missing required directive '{required}'."
            )));
        }
    }
    for forbidden in [
        "script-src 'self'",
        "'unsafe-inline'",
        "'unsafe-eval'",
        "'wasm-unsafe-eval'",
    ] {
        if global.contains(forbidden) {
            return Err(SiteError::SecurityViolation(format!(
                "_headers '/*' must not contain '{forbidden}'."
            )));
        }
    }
    if headers.contains("https://sharbh.dev") {
        return Err(SiteError::SecurityViolation(
            "_headers must remain standalone and must not allow https://sharbh.dev.".to_owned(),
        ));
    }
    if allow_arcade {
        for &(_, pat, _) in ARCADE_ROUTES {
            let (_, lines) = sections.iter().find(|(p, _)| p == pat).ok_or_else(|| {
                SiteError::SecurityViolation(format!("_headers missing '{pat}' section."))
            })?;
            let joined = lines.join("\n");
            for req in [
                "! Content-Security-Policy",
                "'wasm-unsafe-eval'",
                "connect-src 'self'",
                "worker-src 'none'",
                "frame-ancestors 'none'",
            ] {
                if !joined.contains(req) {
                    return Err(SiteError::SecurityViolation(format!(
                        "_headers '{pat}' missing '{req}'."
                    )));
                }
            }
            if joined.contains("blob:") || joined.contains("data:") {
                return Err(SiteError::SecurityViolation(format!(
                    "_headers '{pat}' must not allow blob: or data:."
                )));
            }
            for line in lines {
                if let Some((name, _)) = line.split_once(':')
                    && !name.trim().eq_ignore_ascii_case("content-security-policy")
                {
                    return Err(SiteError::SecurityViolation(format!(
                        "_headers '{pat}' duplicates non-CSP header '{}'.",
                        name.trim()
                    )));
                }
            }
        }
    } else if (!allow_island && !allow_flagship && headers.contains("wasm-unsafe-eval"))
        || ARCADE_ROUTES
            .iter()
            .any(|&(_, pat, _)| sections.iter().any(|(p, _)| p == pat))
    {
        return Err(SiteError::SecurityViolation(
            "Non-arcade _headers must not contain wasm-unsafe-eval or arcade route override."
                .to_owned(),
        ));
    }
    if allow_island {
        let (_, lines) = sections
            .iter()
            .find(|(p, _)| p == ISLAND_HEADER_PAT)
            .ok_or_else(|| {
                SiteError::SecurityViolation(format!(
                    "_headers missing '{ISLAND_HEADER_PAT}' section."
                ))
            })?;
        let joined = lines.join("\n");
        for req in [
            "! Content-Security-Policy",
            "'wasm-unsafe-eval'",
            "connect-src 'self'",
            "worker-src 'none'",
            "frame-ancestors 'none'",
        ] {
            if !joined.contains(req) {
                return Err(SiteError::SecurityViolation(format!(
                    "_headers '{ISLAND_HEADER_PAT}' missing '{req}'."
                )));
            }
        }
        if joined.contains("blob:") || joined.contains("data:") {
            return Err(SiteError::SecurityViolation(format!(
                "_headers '{ISLAND_HEADER_PAT}' must not allow blob: or data:."
            )));
        }
    } else if sections.iter().any(|(p, _)| p == ISLAND_HEADER_PAT) {
        return Err(SiteError::SecurityViolation(format!(
            "Non-island _headers must not contain '{ISLAND_HEADER_PAT}'."
        )));
    }
    let (_, fonts_lines) = sections
        .iter()
        .find(|(p, _)| p == "/assets/fonts/*")
        .ok_or_else(|| {
            SiteError::SecurityViolation("_headers missing '/assets/fonts/*' section.".to_owned())
        })?;
    let fonts_joined = fonts_lines.join("\n");
    if !fonts_joined.contains("! Cache-Control") || !fonts_joined.contains("immutable") {
        return Err(SiteError::SecurityViolation(
            "_headers '/assets/fonts/*' must detach Cache-Control and set immutable.".to_owned(),
        ));
    }
    let (_, islands_lines) = sections
        .iter()
        .find(|(p, _)| p == "/assets/islands/*")
        .ok_or_else(|| {
            SiteError::SecurityViolation("_headers missing '/assets/islands/*' section.".to_owned())
        })?;
    let islands_joined = islands_lines.join("\n");
    if !islands_joined.contains("! Cache-Control") || !islands_joined.contains("immutable") {
        return Err(SiteError::SecurityViolation(
            "_headers '/assets/islands/*' must detach Cache-Control and set immutable.".to_owned(),
        ));
    }
    if allow_flagship {
        for &(_, pat, _, _) in FLAGSHIP_ROUTES {
            let (_, lines) = sections.iter().find(|(p, _)| p == pat).ok_or_else(|| {
                SiteError::SecurityViolation(format!("_headers missing '{pat}' section."))
            })?;
            let joined = lines.join("\n");
            for req in [
                "! Content-Security-Policy",
                "'wasm-unsafe-eval'",
                "connect-src 'self'",
                "worker-src 'none'",
                "frame-ancestors 'none'",
            ] {
                if !joined.contains(req) {
                    return Err(SiteError::SecurityViolation(format!(
                        "_headers '{pat}' missing '{req}'."
                    )));
                }
            }
            if joined.contains("blob:") || joined.contains("data:") {
                return Err(SiteError::SecurityViolation(format!(
                    "_headers '{pat}' must not allow blob: or data:."
                )));
            }
        }
    } else if FLAGSHIP_ROUTES
        .iter()
        .any(|&(_, pat, _, _)| sections.iter().any(|(p, _)| p == pat))
    {
        return Err(SiteError::SecurityViolation(
            "Non-flagship _headers must not contain flagship route override.".to_owned(),
        ));
    }
    Ok(())
}

fn verify_redirects_no_static_shadowing(
    redirects: &str,
    html_rels: &[String],
) -> Result<(), SiteError> {
    let mut rules: Vec<(String, String)> = Vec::new();
    for raw in redirects.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 3 {
            continue;
        }
        let source = parts[0];
        let status = parts[2].trim_end_matches('!');
        if (status == "301" || status == "302") && source.starts_with('/') {
            rules.push((source.to_owned(), status.to_owned()));
        }
    }
    for rel in html_rels {
        let norm_rel = rel.trim_start_matches('/');
        let mut routes: Vec<String> = Vec::new();
        if norm_rel == "index.html" {
            routes.push("/".to_owned());
        } else if let Some(dir) = norm_rel.strip_suffix("/index.html") {
            routes.push(format!("/{dir}/"));
            routes.push(format!("/{dir}"));
        } else if let Some(stem) = norm_rel.strip_suffix(".html") {
            routes.push(format!("/{norm_rel}"));
            routes.push(format!("/{stem}"));
        } else {
            routes.push(format!("/{norm_rel}"));
        }
        for (source, status) in &rules {
            let shadowed = if let Some(prefix_no_star) = source.strip_suffix("/*") {
                let prefix_slash = format!("{prefix_no_star}/");
                routes
                    .iter()
                    .any(|r| r == prefix_no_star || r.starts_with(&prefix_slash))
            } else if let Some((prefix, _)) = source.split_once('*') {
                !prefix.is_empty() && prefix != "/" && routes.iter().any(|r| r.starts_with(prefix))
            } else if source == "/" {
                routes.iter().any(|r| r == "/")
            } else {
                let trimmed = source.trim_end_matches('/');
                let with_slash = format!("{trimmed}/");
                routes.iter().any(|r| r == trimmed || r == &with_slash)
            };
            if shadowed {
                return Err(SiteError::SecurityViolation(format!(
                    "Static file '{norm_rel}' shadows _redirects {status} rule '{source}'."
                )));
            }
        }
    }
    Ok(())
}

fn verify_webfonts_and_css_urls(out_dir: &Path, css: &str) -> Result<(), SiteError> {
    let fonts_dir = out_dir.join("assets/fonts");
    let brand_dir = out_dir.join("assets/brand");
    let mut rest = css;
    while let Some(idx) = rest.find("url(") {
        let after = &rest[idx + 4..];
        let Some(end) = after.find(')') else {
            break;
        };
        let raw = after[..end].trim().trim_matches('\'').trim_matches('"');
        if let Some(rel) = raw.strip_prefix("./fonts/") {
            if rel.is_empty() || rel.contains("..") || rel.contains('/') || rel.contains('\\') {
                return Err(SiteError::SecurityViolation(format!(
                    "Unsafe CSS webfont URL '{raw}'."
                )));
            }
            let target = fonts_dir.join(rel);
            if !target.is_file() {
                return Err(SiteError::BrokenLink(format!(
                    "CSS references missing webfont '{raw}'."
                )));
            }
            let bytes = fs::read(&target)?;
            if !bytes.starts_with(b"wOFF") {
                return Err(SiteError::SecurityViolation(format!(
                    "Webfont '{raw}' does not have WOFF 1.0 magic header."
                )));
            }
        } else if let Some(rel) = raw
            .strip_prefix("brand/")
            .or_else(|| raw.strip_prefix("./brand/"))
        {
            if rel.is_empty() || rel.contains("..") || rel.contains('/') || rel.contains('\\') {
                return Err(SiteError::SecurityViolation(format!(
                    "Unsafe CSS brand asset URL '{raw}'."
                )));
            }
            let target = brand_dir.join(rel);
            if !target.is_file() {
                return Err(SiteError::BrokenLink(format!(
                    "CSS references missing brand asset '{raw}'."
                )));
            }
            if rel.to_ascii_lowercase().ends_with(".svg") {
                let bytes = read_regular_file_capped(&target, 3 * 1024)?;
                let text = String::from_utf8_lossy(&bytes)
                    .to_ascii_lowercase()
                    .replace("xmlns=\"http://www.w3.org/2000/svg\"", "")
                    .replace("xmlns='http://www.w3.org/2000/svg'", "");
                if text.contains("<script")
                    || text.contains("data:")
                    || text.contains("http://")
                    || text.contains("https://")
                {
                    return Err(SiteError::SecurityViolation(format!(
                        "CSS SVG backdrop '{raw}' contains forbidden script, data:, or external URL."
                    )));
                }
            }
        }
        rest = &after[end + 1..];
    }
    if fonts_dir.is_dir() {
        let mut total = 0u64;
        for entry in fs::read_dir(&fonts_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("woff") {
                let bytes = fs::read(&path)?;
                if !bytes.starts_with(b"wOFF") {
                    return Err(SiteError::SecurityViolation(format!(
                        "Webfont '{}' does not have WOFF 1.0 magic header.",
                        path.display()
                    )));
                }
                total = total.saturating_add(bytes.len() as u64);
            }
        }
        if total > crate::core::webfont::MAX_WEBFONT_TOTAL_BYTES {
            return Err(SiteError::BudgetExceeded(format!(
                "assets/fonts/ total {total} B exceeds {} B cap.",
                crate::core::webfont::MAX_WEBFONT_TOTAL_BYTES
            )));
        }
    }
    Ok(())
}

fn verify_content_addressed_asset(
    out_dir: &Path,
    rel: &str,
    dir_prefix: &str,
    suffix: &str,
    gzip_cap: usize,
) -> Result<(), SiteError> {
    let name = rel
        .strip_prefix(dir_prefix)
        .ok_or_else(|| SiteError::SecurityViolation(format!("Bad asset path '{rel}'.")))?;
    let prefix = name
        .strip_suffix(suffix)
        .ok_or_else(|| SiteError::SecurityViolation(format!("Bad asset suffix '{rel}'.")))?;
    if prefix.len() != 12 || !prefix.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(SiteError::SecurityViolation(format!(
            "Asset '{rel}' must use a 12-hex content-address prefix."
        )));
    }
    let bytes = read_regular_file_capped(&out_dir.join(rel), MAX_VERIFY_ASSET_BYTES)?;
    let actual = crate::core::edge::sha256_hex12(&bytes);
    if prefix != actual {
        return Err(SiteError::SecurityViolation(format!(
            "Asset content-address mismatch for '{rel}': filename has '{prefix}', SHA-256 is '{actual}'."
        )));
    }
    let gz = deterministic_gzip_len(&bytes)?;
    if gz > gzip_cap {
        return Err(SiteError::BudgetExceeded(format!(
            "Asset '{rel}' gzip {gz} B exceeds {gzip_cap} B cap."
        )));
    }
    Ok(())
}

fn verify_top_level_css_assets(
    out_dir: &Path,
    require_flagship: bool,
) -> Result<Vec<CssAssetEntry>, SiteError> {
    let assets_dir = out_dir.join("assets");
    if !is_real_dir(&assets_dir) {
        if require_flagship {
            return Err(SiteError::SecurityViolation(
                "Flagship mode enabled but assets/ directory is missing.".to_owned(),
            ));
        }
        return Ok(Vec::new());
    }
    let mut entries = Vec::new();
    for entry in fs::read_dir(&assets_dir)? {
        if entries.len() >= MAX_VERIFY_SCAN_ENTRIES {
            return Err(SiteError::BudgetExceeded(format!(
                "assets/ directory '{}' exceeded {MAX_VERIFY_SCAN_ENTRIES} entries.",
                assets_dir.display()
            )));
        }
        entries.push(entry?);
    }
    entries.sort_by_key(|e| e.file_name());

    let mut css_assets = Vec::new();
    let mut seen_keyframes = BTreeSet::new();
    let mut found_flagship = false;
    let mut nx_count = 0usize;
    for entry in entries {
        let path = entry.path();
        let meta = fs::symlink_metadata(&path)?;
        if meta.file_type().is_symlink() || !meta.file_type().is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        if !name.ends_with(".css") {
            continue;
        }
        let Some((stem, file_hash)) = crate::core::url::split_hashed_css_filename(name) else {
            return Err(SiteError::SecurityViolation(format!(
                "Top-level CSS asset 'assets/{name}' must use immutable <stem>.<sha12>.css naming."
            )));
        };
        let bytes = read_regular_file_capped(&path, MAX_VERIFY_TEXT_BYTES)?;
        let css = String::from_utf8(bytes).map_err(|e| {
            SiteError::InvalidInput(format!("file '{}' is not valid UTF-8: {e}", path.display()))
        })?;
        let digest = sha256_hex(css.as_bytes());
        if &digest[..12] != file_hash {
            return Err(SiteError::SecurityViolation(format!(
                "CSS asset 'assets/{name}' content-address mismatch: filename has '{file_hash}', SHA-256 is '{}'.",
                &digest[..12]
            )));
        }
        let gz_len = deterministic_gzip_len(css.as_bytes())?;
        if stem == "site" && gz_len > SITE_CSS_GZIP_HARD_CAP {
            return Err(SiteError::BudgetExceeded(format!(
                "assets/{name} gzip size {gz_len} B exceeds {SITE_CSS_GZIP_HARD_CAP} B cap."
            )));
        }
        if stem == "nx" {
            nx_count += 1;
            if digest != EXPECTED_NX_CSS_SHA256 {
                return Err(SiteError::SecurityViolation(format!(
                    "assets/{name} SHA-256 mismatch: expected '{EXPECTED_NX_CSS_SHA256}', got '{digest}'."
                )));
            }
            if gz_len > NX_CSS_GZIP_HARD_CAP {
                return Err(SiteError::BudgetExceeded(format!(
                    "assets/{name} gzip size {gz_len} B exceeds {NX_CSS_GZIP_HARD_CAP} B cap."
                )));
            }
        }
        if stem == "flagship" {
            found_flagship = true;
            if gz_len > FLAGSHIP_CSS_GZIP_HARD_CAP {
                return Err(SiteError::BudgetExceeded(format!(
                    "assets/{name} gzip size {gz_len} B exceeds {FLAGSHIP_CSS_GZIP_HARD_CAP} B cap."
                )));
            }
        }
        check_duplicate_keyframes_into(&path, &css, &mut seen_keyframes)?;
        verify_webfonts_and_css_urls(out_dir, &css)?;
        if stem == "site" {
            for legacy in [
                ".ade-stage",
                ".ade-topbar",
                ".ade-tab",
                ".ade-pane",
                ".stage-frame",
                ".btn--primary",
                ".cli-strip-lbl",
                ".cli-label",
            ] {
                if css.contains(legacy) {
                    return Err(SiteError::InvalidInput(format!(
                        "assets/{name} contains legacy selector '{legacy}'."
                    )));
                }
            }
        }
        css_assets.push(CssAssetEntry {
            path: format!("assets/{name}"),
            raw_bytes: css.len() as u64,
            gzip_bytes: gz_len as u64,
            sha256: digest,
        });
    }
    if nx_count != 1 {
        return Err(SiteError::SecurityViolation(format!(
            "Expected exactly 1 hashed assets/nx.<sha12>.css, found {nx_count}."
        )));
    }
    if require_flagship && !found_flagship {
        return Err(SiteError::SecurityViolation(
            "Flagship mode enabled but hashed assets/flagship.<sha12>.css is missing.".to_owned(),
        ));
    }
    css_assets.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(css_assets)
}

fn verify_flagship_script_tag(
    out_dir: &Path,
    rel_out: &str,
    html: &str,
    js_rel: &str,
    wasm_rel: &str,
    expected_gid: &str,
    expected_grid: &str,
) -> Result<(), SiteError> {
    let no_ld = strip_and_verify_json_ld(Path::new(rel_out), html)?;
    let html = no_ld.as_str();
    let lower = html.to_ascii_lowercase();
    let count = lower.matches("<script").count();
    if count != 1 {
        return Err(SiteError::SecurityViolation(format!(
            "{rel_out}: expected 1 <script> tag on flagship page, found {count}."
        )));
    }
    let start = lower.find("<script").unwrap_or(0);
    let end_open = find_html_tag_end(&html[start..])
        .ok_or_else(|| SiteError::SecurityViolation("Unclosed <script> tag.".to_owned()))?;
    let tag = &html[start..start + end_open + 1];
    let after_open = &html[start + end_open + 1..];
    let Some(close_idx) = after_open.to_ascii_lowercase().find("</script>") else {
        return Err(SiteError::SecurityViolation(
            "Missing </script> closing tag on flagship page.".to_owned(),
        ));
    };
    if !after_open[..close_idx].trim().is_empty() {
        return Err(SiteError::SecurityViolation(
            "Flagship <script> tag must have an empty body.".to_owned(),
        ));
    }
    if extract_tag_attr(tag, "type").as_deref() != Some("module") {
        return Err(SiteError::SecurityViolation(
            "Flagship <script> tag missing 'type=\"module\"'.".to_owned(),
        ));
    }
    if extract_tag_attr(tag, "crossorigin").as_deref() != Some("anonymous") {
        return Err(SiteError::SecurityViolation(
            "Flagship <script> tag missing 'crossorigin=\"anonymous\"'.".to_owned(),
        ));
    }
    if extract_tag_attr(tag, "data-game-id").as_deref() != Some(expected_gid) {
        return Err(SiteError::SecurityViolation(format!(
            "{rel_out}: flagship <script> tag missing 'data-game-id=\"{expected_gid}\"'."
        )));
    }
    if extract_tag_attr(tag, "data-grid").as_deref() != Some(expected_grid) {
        return Err(SiteError::SecurityViolation(format!(
            "{rel_out}: flagship <script> tag missing 'data-grid=\"{expected_grid}\"'."
        )));
    }
    if tag_has_event_handler_attr(tag) {
        return Err(SiteError::SecurityViolation(format!(
            "{rel_out}: flagship <script> tag must not contain event handler attributes."
        )));
    }
    let src = extract_tag_attr(tag, "src")
        .ok_or_else(|| SiteError::SecurityViolation("Missing flagship script src.".to_owned()))?;
    let wasm_url = extract_tag_attr(tag, "data-wasm")
        .ok_or_else(|| SiteError::SecurityViolation("Missing flagship wasm URL.".to_owned()))?;
    if !is_safe_local_asset_url(&src, js_rel) {
        return Err(SiteError::SecurityViolation(format!(
            "Flagship script src '{src}' is unsafe or does not reference '{js_rel}'."
        )));
    }
    if !is_safe_local_asset_url(&wasm_url, wasm_rel) {
        return Err(SiteError::SecurityViolation(format!(
            "Flagship wasm URL '{wasm_url}' is unsafe or does not reference '{wasm_rel}'."
        )));
    }
    let boot_sri = extract_tag_attr(tag, "integrity")
        .ok_or_else(|| SiteError::SecurityViolation("Missing flagship JS integrity.".to_owned()))?;
    let wasm_sri = extract_tag_attr(tag, "data-wasm-sri").ok_or_else(|| {
        SiteError::SecurityViolation("Missing flagship WASM integrity.".to_owned())
    })?;
    if !boot_sri.starts_with("sha256-") {
        return Err(SiteError::SecurityViolation(
            "Flagship <script> tag missing 'integrity=\"sha256-'.".to_owned(),
        ));
    }
    if !wasm_sri.starts_with("sha256-") {
        return Err(SiteError::SecurityViolation(
            "Flagship <script> tag missing 'data-wasm-sri=\"sha256-'.".to_owned(),
        ));
    }
    let expected_boot = crate::core::edge::sha256_sri(&read_regular_file_capped(
        &out_dir.join(js_rel),
        MAX_VERIFY_TEXT_BYTES,
    )?);
    let expected_wasm = crate::core::edge::sha256_sri(&read_regular_file_capped(
        &out_dir.join(wasm_rel),
        MAX_VERIFY_ASSET_BYTES,
    )?);
    if boot_sri != expected_boot {
        return Err(SiteError::SecurityViolation(format!(
            "Flagship JS SRI mismatch: HTML has '{boot_sri}', disk is '{expected_boot}'."
        )));
    }
    if wasm_sri != expected_wasm {
        return Err(SiteError::SecurityViolation(format!(
            "Flagship WASM SRI mismatch: HTML has '{wasm_sri}', disk is '{expected_wasm}'."
        )));
    }
    Ok(())
}

fn verify_island_script_tag(
    out_dir: &Path,
    rel_out: &str,
    html: &str,
    js_rel: &str,
    wasm_rel: &str,
) -> Result<(), SiteError> {
    let no_ld = strip_and_verify_json_ld(Path::new(rel_out), html)?;
    let html = no_ld.as_str();
    let lower = html.to_ascii_lowercase();
    let count = lower.matches("<script").count();
    if count != 1 {
        return Err(SiteError::SecurityViolation(format!(
            "{rel_out}: expected exactly 1 <script> tag on studio page, found {count}."
        )));
    }
    let start = lower.find("<script").unwrap_or(0);
    let end_open = find_html_tag_end(&html[start..])
        .ok_or_else(|| SiteError::SecurityViolation("Unclosed <script> tag.".to_owned()))?;
    let tag = &html[start..start + end_open + 1];
    let after_open = &html[start + end_open + 1..];
    let Some(close_idx) = after_open.to_ascii_lowercase().find("</script>") else {
        return Err(SiteError::SecurityViolation(
            "Missing </script> closing tag on studio page.".to_owned(),
        ));
    };
    if !after_open[..close_idx].trim().is_empty() {
        return Err(SiteError::SecurityViolation(
            "Studio <script> tag must have an empty body.".to_owned(),
        ));
    }
    if extract_tag_attr(tag, "type").as_deref() != Some("module") {
        return Err(SiteError::SecurityViolation(
            "Studio <script> tag missing 'type=\"module\"'.".to_owned(),
        ));
    }
    if extract_tag_attr(tag, "data-island").as_deref() != Some("studio") {
        return Err(SiteError::SecurityViolation(
            "Studio <script> tag missing 'data-island=\"studio\"'.".to_owned(),
        ));
    }
    if extract_tag_attr(tag, "crossorigin").as_deref() != Some("anonymous") {
        return Err(SiteError::SecurityViolation(
            "Studio <script> tag missing 'crossorigin=\"anonymous\"'.".to_owned(),
        ));
    }
    if tag_has_event_handler_attr(tag) {
        return Err(SiteError::SecurityViolation(format!(
            "{rel_out}: studio <script> tag must not contain event handler attributes."
        )));
    }
    let src = extract_tag_attr(tag, "src")
        .ok_or_else(|| SiteError::SecurityViolation("Missing studio script src.".to_owned()))?;
    let wasm_url = extract_tag_attr(tag, "data-wasm-url")
        .ok_or_else(|| SiteError::SecurityViolation("Missing studio wasm URL.".to_owned()))?;
    if !is_safe_local_asset_url(&src, js_rel) {
        return Err(SiteError::SecurityViolation(format!(
            "Studio script src '{src}' is unsafe or does not reference '{js_rel}'."
        )));
    }
    if !is_safe_local_asset_url(&wasm_url, wasm_rel) {
        return Err(SiteError::SecurityViolation(format!(
            "Studio wasm URL '{wasm_url}' is unsafe or does not reference '{wasm_rel}'."
        )));
    }
    let boot_sri = extract_tag_attr(tag, "integrity")
        .ok_or_else(|| SiteError::SecurityViolation("Missing studio JS integrity.".to_owned()))?;
    let wasm_sri = extract_tag_attr(tag, "data-wasm-integrity")
        .ok_or_else(|| SiteError::SecurityViolation("Missing studio WASM integrity.".to_owned()))?;
    if !boot_sri.starts_with("sha256-") {
        return Err(SiteError::SecurityViolation(
            "Studio <script> tag missing 'integrity=\"sha256-'.".to_owned(),
        ));
    }
    if !wasm_sri.starts_with("sha256-") {
        return Err(SiteError::SecurityViolation(
            "Studio <script> tag missing 'data-wasm-integrity=\"sha256-'.".to_owned(),
        ));
    }
    let expected_boot = crate::core::edge::sha256_sri(&read_regular_file_capped(
        &out_dir.join(js_rel),
        MAX_VERIFY_TEXT_BYTES,
    )?);
    let expected_wasm = crate::core::edge::sha256_sri(&read_regular_file_capped(
        &out_dir.join(wasm_rel),
        MAX_VERIFY_ASSET_BYTES,
    )?);
    if boot_sri != expected_boot {
        return Err(SiteError::SecurityViolation(format!(
            "Studio JS SRI mismatch: HTML has '{boot_sri}', disk is '{expected_boot}'."
        )));
    }
    if wasm_sri != expected_wasm {
        return Err(SiteError::SecurityViolation(format!(
            "Studio WASM SRI mismatch: HTML has '{wasm_sri}', disk is '{expected_wasm}'."
        )));
    }
    Ok(())
}

fn verify_arcade_script_tag(
    out_dir: &Path,
    rel_out: &str,
    html: &str,
    expected_gid: &str,
) -> Result<(), SiteError> {
    let no_ld = strip_and_verify_json_ld(Path::new(rel_out), html)?;
    let html = no_ld.as_str();
    let lower = html.to_ascii_lowercase();
    let count = lower.matches("<script").count();
    if count != 1 {
        return Err(SiteError::SecurityViolation(format!(
            "{rel_out}: expected exactly 1 <script> tag on arcade page, found {count}."
        )));
    }
    let start = lower.find("<script").unwrap_or(0);
    let end_open = find_html_tag_end(&html[start..])
        .ok_or_else(|| SiteError::SecurityViolation("Unclosed <script> tag.".to_owned()))?;
    let tag = &html[start..start + end_open + 1];
    let after_open = &html[start + end_open + 1..];
    let Some(close_idx) = after_open.to_ascii_lowercase().find("</script>") else {
        return Err(SiteError::SecurityViolation(
            "Missing </script> closing tag on arcade page.".to_owned(),
        ));
    };
    if !after_open[..close_idx].trim().is_empty() {
        return Err(SiteError::SecurityViolation(
            "Arcade <script> tag must have an empty body.".to_owned(),
        ));
    }
    if extract_tag_attr(tag, "type").as_deref() != Some("module") {
        return Err(SiteError::SecurityViolation(
            "Arcade <script> tag missing 'type=\"module\"'.".to_owned(),
        ));
    }
    if extract_tag_attr(tag, "crossorigin").as_deref() != Some("anonymous") {
        return Err(SiteError::SecurityViolation(
            "Arcade <script> tag missing 'crossorigin=\"anonymous\"'.".to_owned(),
        ));
    }
    if extract_tag_attr(tag, "data-game-id").as_deref() != Some(expected_gid) {
        return Err(SiteError::SecurityViolation(format!(
            "{rel_out}: missing expected 'data-game-id=\"{expected_gid}\"'."
        )));
    }
    if tag_has_event_handler_attr(tag) {
        return Err(SiteError::SecurityViolation(format!(
            "{rel_out}: arcade <script> tag must not contain event handler attributes."
        )));
    }
    let src = extract_tag_attr(tag, "src")
        .ok_or_else(|| SiteError::SecurityViolation("Missing arcade script src.".to_owned()))?;
    let wasm_url = extract_tag_attr(tag, "data-wasm-url")
        .ok_or_else(|| SiteError::SecurityViolation("Missing arcade wasm URL.".to_owned()))?;
    if !is_safe_local_asset_url(&src, ARCADE_BOOT_REL) {
        return Err(SiteError::SecurityViolation(format!(
            "Arcade script src '{src}' is unsafe or does not reference '{ARCADE_BOOT_REL}'."
        )));
    }
    if !is_safe_local_asset_url(&wasm_url, ARCADE_WASM_REL) {
        return Err(SiteError::SecurityViolation(format!(
            "Arcade wasm URL '{wasm_url}' is unsafe or does not reference '{ARCADE_WASM_REL}'."
        )));
    }
    let boot_sri = extract_tag_attr(tag, "integrity")
        .ok_or_else(|| SiteError::SecurityViolation("Missing boot.js integrity.".to_owned()))?;
    let wasm_sri = extract_tag_attr(tag, "data-wasm-integrity").ok_or_else(|| {
        SiteError::SecurityViolation("Missing pn_arcade.wasm integrity.".to_owned())
    })?;
    if !boot_sri.starts_with("sha256-") {
        return Err(SiteError::SecurityViolation(
            "Arcade <script> tag missing 'integrity=\"sha256-'.".to_owned(),
        ));
    }
    if !wasm_sri.starts_with("sha256-") {
        return Err(SiteError::SecurityViolation(
            "Arcade <script> tag missing 'data-wasm-integrity=\"sha256-'.".to_owned(),
        ));
    }
    let expected_boot = crate::core::edge::sha256_sri(&read_regular_file_capped(
        &out_dir.join(ARCADE_BOOT_REL),
        MAX_VERIFY_TEXT_BYTES,
    )?);
    let expected_wasm = crate::core::edge::sha256_sri(&read_regular_file_capped(
        &out_dir.join(ARCADE_WASM_REL),
        MAX_VERIFY_ASSET_BYTES,
    )?);
    if boot_sri != expected_boot {
        return Err(SiteError::SecurityViolation(format!(
            "boot.js SRI mismatch: HTML has '{boot_sri}', disk is '{expected_boot}'."
        )));
    }
    if wasm_sri != expected_wasm {
        return Err(SiteError::SecurityViolation(format!(
            "pn_arcade.wasm SRI mismatch: HTML has '{wasm_sri}', disk is '{expected_wasm}'."
        )));
    }
    Ok(())
}

#[derive(Default)]
struct WalkAcc {
    js_files: Vec<String>,
    wasm_files: Vec<String>,
    total_bytes: u64,
    html_files: Vec<PathBuf>,
    all_rel_paths: Vec<String>,
}

fn count_repo_js_files(repo_root: &Path) -> Result<usize, SiteError> {
    let mut count = 0usize;
    let mut visited = 0usize;
    walk_repo_for_js(repo_root, 0, &mut visited, &mut count)?;
    Ok(count)
}

fn walk_repo_for_js(
    dir: &Path,
    depth: usize,
    visited: &mut usize,
    count: &mut usize,
) -> Result<(), SiteError> {
    if depth > MAX_VERIFY_SCAN_DEPTH {
        return Err(SiteError::BudgetExceeded(format!(
            "Repository JS scan depth exceeded {MAX_VERIFY_SCAN_DEPTH} at '{}'.",
            dir.display()
        )));
    }
    if !is_real_dir(dir) {
        return Ok(());
    }
    let mut entries = Vec::new();
    for entry in fs::read_dir(dir)? {
        if *visited >= MAX_VERIFY_SCAN_ENTRIES {
            return Err(SiteError::BudgetExceeded(format!(
                "Repository JS scan exceeded {MAX_VERIFY_SCAN_ENTRIES} entries at '{}'.",
                dir.display()
            )));
        }
        *visited += 1;
        entries.push(entry?);
    }
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let name = entry.file_name();
        let name_s = name.to_string_lossy();
        if matches!(
            name_s.as_ref(),
            ".git" | "target" | "dist" | "node_modules" | "third_party"
        ) {
            continue;
        }
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.file_type().is_dir() {
            walk_repo_for_js(&path, depth + 1, visited, count)?;
        } else if meta.file_type().is_file()
            && matches!(
                path.extension().and_then(|e| e.to_str()),
                Some("js") | Some("mjs")
            )
        {
            *count += 1;
        }
    }
    Ok(())
}

fn walk_out(
    root: &Path,
    dir: &Path,
    depth: usize,
    visited: &mut usize,
    acc: &mut WalkAcc,
) -> Result<(), SiteError> {
    if depth > MAX_VERIFY_SCAN_DEPTH {
        return Err(SiteError::BudgetExceeded(format!(
            "Output scan depth exceeded {MAX_VERIFY_SCAN_DEPTH} at '{}'.",
            dir.display()
        )));
    }
    let dir_meta = fs::symlink_metadata(dir)?;
    if dir_meta.file_type().is_symlink() || !dir_meta.file_type().is_dir() {
        return Err(SiteError::SecurityViolation(format!(
            "Output directory '{}' must be a regular non-symlink directory.",
            dir.display()
        )));
    }
    let mut entries = Vec::new();
    for entry in fs::read_dir(dir)? {
        if *visited >= MAX_VERIFY_SCAN_ENTRIES {
            return Err(SiteError::BudgetExceeded(format!(
                "Output scan exceeded {MAX_VERIFY_SCAN_ENTRIES} entries at '{}'.",
                dir.display()
            )));
        }
        *visited += 1;
        entries.push(entry?);
    }
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        let meta = fs::symlink_metadata(&path)?;
        if meta.file_type().is_symlink() {
            return Err(SiteError::SecurityViolation(format!(
                "Output entry '{}' must not be a symlink.",
                path.display()
            )));
        }
        if meta.file_type().is_dir() {
            walk_out(root, &path, depth + 1, visited, acc)?;
        } else if meta.file_type().is_file() {
            acc.total_bytes = acc.total_bytes.saturating_add(meta.len());
            let rel = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            match path.extension().and_then(|e| e.to_str()) {
                Some("js") | Some("mjs") => acc.js_files.push(rel.clone()),
                Some("wasm") => acc.wasm_files.push(rel.clone()),
                Some("html") => acc.html_files.push(path),
                _ => {}
            }
            acc.all_rel_paths.push(rel);
        }
    }
    Ok(())
}

fn find_inline_event_handler(lower_html: &str) -> Option<String> {
    let bytes = lower_html.as_bytes();
    let mut i = 0usize;
    let mut in_tag = false;
    while i < bytes.len() {
        if bytes[i] == b'<' {
            // Skip HTML comments
            if lower_html[i..].starts_with("<!--")
                && let Some(end) = lower_html[i + 4..].find("-->")
            {
                i += 4 + end + 3;
                continue;
            }
            in_tag = true;
            i += 1;
            continue;
        }
        if bytes[i] == b'>' {
            in_tag = false;
            i += 1;
            continue;
        }
        if in_tag
            && bytes[i].is_ascii_whitespace()
            && i + 3 < bytes.len()
            && bytes[i + 1] == b'o'
            && bytes[i + 2] == b'n'
        {
            let mut j = i + 3;
            while j < bytes.len() && bytes[j].is_ascii_alphabetic() {
                j += 1;
            }
            if j > i + 3 && j < bytes.len() && bytes[j] == b'=' {
                return Some(lower_html[i + 1..=j].to_owned());
            }
        }
        i += 1;
    }
    None
}

fn resolve_contained_real_file(out_dir: &Path, rel: &str) -> Option<PathBuf> {
    if rel.is_empty() || rel.contains('\\') || rel.starts_with('/') {
        return None;
    }
    let mut cur = out_dir.to_path_buf();
    let mut comps = Path::new(rel).components().peekable();
    let mut saw_normal = false;
    while let Some(comp) = comps.next() {
        let seg = match comp {
            std::path::Component::Normal(s) => s,
            std::path::Component::CurDir => continue,
            std::path::Component::ParentDir
            | std::path::Component::RootDir
            | std::path::Component::Prefix(_) => return None,
        };
        saw_normal = true;
        cur.push(seg);
        if comps.peek().is_some() {
            if !is_real_dir(&cur) {
                return None;
            }
        } else if !is_real_file(&cur) {
            return None;
        }
    }
    saw_normal.then_some(cur)
}

fn check_external_assets(rel_out: &str, html: &str) -> Result<(), SiteError> {
    for attr in ["src=\"", "srcset=\""] {
        let mut rest = html;
        while let Some(pos) = rest.find(attr) {
            let after = &rest[pos + attr.len()..];
            let Some(end) = after.find('"') else { break };
            let val = &after[..end];
            if attr == "srcset=\"" {
                for cand in val.split(',') {
                    let url = cand.split_whitespace().next().unwrap_or("");
                    let lower = url.to_ascii_lowercase();
                    if lower.starts_with("http://")
                        || lower.starts_with("https://")
                        || lower.starts_with("//")
                    {
                        return Err(SiteError::SecurityViolation(format!(
                            "{rel_out}: external asset reference '{val}'."
                        )));
                    }
                }
            } else {
                let lower = val.trim().to_ascii_lowercase();
                if lower.starts_with("http://")
                    || lower.starts_with("https://")
                    || lower.starts_with("//")
                {
                    return Err(SiteError::SecurityViolation(format!(
                        "{rel_out}: external asset reference '{val}'."
                    )));
                }
            }
            rest = &after[end + 1..];
        }
    }
    Ok(())
}

const PRE_GA_BLOCKED_ORIGINS: &[&str] = &["https://app.", "https://sharbh.shop"];

const ZONE1_BANNED_TERMS: &[&str] = &[
    "sharabheshwara",
    "mundamala",
    "shulini",
    "pratyangira",
    "ugra-shulini",
    "dakshinacara",
    "maha-pratyangira",
    "vamacara",
    "aghora",
];

fn check_pre_ga_html_links(rel_out: &str, html: &str) -> Result<(), SiteError> {
    let mut rest = html;
    while let Some(pos) = rest.find("href=\"") {
        let after = &rest[pos + 6..];
        let Some(end) = after.find('"') else { break };
        let val = after[..end].to_ascii_lowercase();
        for prefix in PRE_GA_BLOCKED_ORIGINS {
            if val.starts_with(prefix) {
                return Err(SiteError::SecurityViolation(format!(
                    "{rel_out}: clickable pre-GA staged link '{val}' is forbidden at 0.0.1."
                )));
            }
        }
        rest = &after[end + 1..];
    }
    Ok(())
}

fn check_pre_ga_markdown_links(rel_out: &str, md: &str) -> Result<(), SiteError> {
    let mut rest = md;
    while let Some(pos) = rest.find("](") {
        let after = &rest[pos + 2..];
        let Some(end) = after.find(')') else { break };
        let val = after[..end].trim().to_ascii_lowercase();
        for prefix in PRE_GA_BLOCKED_ORIGINS {
            if val.starts_with(prefix) {
                return Err(SiteError::SecurityViolation(format!(
                    "{rel_out}: clickable pre-GA staged link '{val}' is forbidden at 0.0.1."
                )));
            }
        }
        rest = &after[end + 1..];
    }
    Ok(())
}

fn check_zone1_terms(rel_out: &str, lower_visible: &str) -> Result<(), SiteError> {
    for term in ZONE1_BANNED_TERMS {
        if contains_word_token(lower_visible, term) {
            return Err(SiteError::SecurityViolation(format!(
                "{rel_out}: forbidden Zone-1 term '{term}' detected on front door."
            )));
        }
    }
    Ok(())
}

fn check_img_dimensions(
    rel_out: &str,
    out_dir: &Path,
    html: &str,
    base_path: &str,
) -> Result<(), SiteError> {
    let bp = base_path.trim_end_matches('/');
    let mut rest = html;
    while let Some(pos) = rest.find("<img ") {
        let after = &rest[pos + 5..];
        let Some(gt) = find_html_tag_end(after) else {
            break;
        };
        let attrs = &after[..gt];
        let tag = &rest[pos..pos + 5 + gt + 1];
        let Some(w) = parse_integer_attr(tag, "width") else {
            return Err(SiteError::InvalidInput(format!(
                "{rel_out}: <img> missing integer width: <img {attrs}>"
            )));
        };
        let Some(h) = parse_integer_attr(tag, "height") else {
            return Err(SiteError::InvalidInput(format!(
                "{rel_out}: <img> missing integer height: <img {attrs}>"
            )));
        };
        if let Some(src) = extract_tag_attr(tag, "src") {
            let path_part = src.split(['#', '?']).next().unwrap_or(src.as_str());
            let stripped = if !bp.is_empty() {
                path_part.strip_prefix(bp).unwrap_or(path_part)
            } else {
                path_part
            };
            if let Some(target) =
                resolve_contained_real_file(out_dir, stripped.trim_start_matches('/'))
                && let Some((iw, ih)) = probe_image_dimensions(&target)
            {
                let expected_ratio = iw as f64 / ih as f64;
                let actual_ratio = w as f64 / h as f64;
                if (expected_ratio - actual_ratio).abs() > 0.05 {
                    return Err(SiteError::InvalidInput(format!(
                        "{rel_out}: <img> '{src}' ratio {w}x{h} mismatches intrinsic {iw}x{ih}."
                    )));
                }
            }
        }
        rest = &after[gt + 1..];
    }
    Ok(())
}

fn check_internal_links(
    out_dir: &Path,
    rel_out: &str,
    html: &str,
    base_path: &str,
    broken: &mut usize,
) -> Result<(), SiteError> {
    let bp = base_path.trim_end_matches('/');
    let mut checked: BTreeSet<String> = BTreeSet::new();
    for attr in ["href=\"", "src=\""] {
        let mut rest = html;
        while let Some(pos) = rest.find(attr) {
            let after = &rest[pos + attr.len()..];
            let Some(end) = after.find('"') else { break };
            let raw = &after[..end];
            rest = &after[end + 1..];
            if raw.is_empty()
                || raw.starts_with('#')
                || raw.starts_with("http://")
                || raw.starts_with("https://")
                || raw.starts_with("mailto:")
            {
                continue;
            }
            let path_part = raw.split(['#', '?']).next().unwrap_or(raw);
            if !checked.insert(path_part.to_owned()) {
                continue;
            }
            if path_part.starts_with("//") || path_part.contains('\\') || path_part.contains("..") {
                eprintln!("BROKEN LINK in {rel_out}: '{raw}'");
                *broken += 1;
                continue;
            }
            let stripped = if !bp.is_empty() {
                path_part.strip_prefix(bp).unwrap_or(path_part)
            } else {
                path_part
            };
            let rel = stripped.trim_start_matches('/');
            let exists = if rel.is_empty() {
                is_real_file(&out_dir.join("index.html"))
            } else if rel == "build-manifest.json" {
                // Emitted immediately after verify_site completes.
                true
            } else if rel.ends_with('/') {
                resolve_contained_real_file(out_dir, &format!("{rel}index.html")).is_some()
            } else {
                resolve_contained_real_file(out_dir, rel).is_some()
                    || resolve_contained_real_file(out_dir, &format!("{rel}/index.html")).is_some()
            };
            if !exists {
                eprintln!("BROKEN LINK in {rel_out}: '{raw}'");
                *broken += 1;
            }
        }
    }
    Ok(())
}

fn check_m4_selectors_and_hero(rel_out: &str, html: &str) -> Result<(), SiteError> {
    for legacy in [
        "class=\"ade-stage",
        "class=\"ade-topbar",
        "class=\"ade-tab",
        "class=\"ade-pane",
        "class=\"stage-frame",
        "btn--primary",
        "cli-strip-lbl",
        "cli-label",
        "id=\"main\"",
        "href=\"#main\"",
    ] {
        if html.contains(legacy) {
            return Err(SiteError::InvalidInput(format!(
                "{rel_out}: dangling legacy selector token '{legacy}' detected."
            )));
        }
    }
    let is_dense = [
        "docs/",
        "tools/",
        "crates/",
        "waves/",
        "gates/",
        "reference/",
        "matrix/",
    ]
    .iter()
    .any(|p| rel_out.starts_with(p));
    if is_dense && html.contains("class=\"page-backdrop\"") {
        return Err(SiteError::InvalidInput(format!(
            "{rel_out}: dense subpage must omit .page-backdrop."
        )));
    }
    if rel_out == "index.html" {
        for req in [
            "class=\"stage-shell\"",
            "class=\"stage-topbar\"",
            "class=\"stage-tabs\"",
            "class=\"stage-panes\"",
            "class=\"hero-lanes\"",
            "id=\"appearance-popover\"",
            "popovertarget=\"appearance-popover\"",
            "This page only.",
        ] {
            if !html.contains(req) {
                return Err(SiteError::InvalidInput(format!(
                    "index.html: missing required M4 token '{req}'."
                )));
            }
        }
        if let Some(hero_start) = html.find("<div class=\"apple-hero\">") {
            let hero_tail = &html[hero_start..];
            if let Some(btn_start) = hero_tail.find("<div class=\"btn-row\">")
                && let Some(btn_end) = hero_tail[btn_start..].find("</div>")
            {
                let btn_slice = &hero_tail[btn_start..btn_start + btn_end];
                let cta_count = btn_slice.matches("<a ").count();
                if cta_count > 2 {
                    return Err(SiteError::InvalidInput(format!(
                        "index.html: hero .btn-row has {cta_count} CTAs (max 2)."
                    )));
                }
                let primary_label = btn_slice
                    .find("btn-primary")
                    .and_then(|i| btn_slice[i..].find('>').map(|j| &btn_slice[i + j + 1..]))
                    .and_then(|s| s.find("</a>").map(|e| strip_tags(&s[..e])))
                    .map(|s| s.trim().to_owned())
                    .unwrap_or_default();
                let first_tab_label = hero_tail
                    .find("class=\"stage-tab\"")
                    .and_then(|i| hero_tail[i..].find('>').map(|j| &hero_tail[i + j + 1..]))
                    .and_then(|s| s.find("</label>").map(|e| strip_tags(&s[..e])))
                    .map(|s| s.trim().to_owned())
                    .unwrap_or_default();
                if !primary_label.is_empty() && primary_label == first_tab_label {
                    return Err(SiteError::InvalidInput(format!(
                        "index.html: primary CTA '{primary_label}' must differ from first .stage-tab."
                    )));
                }
            }
            if let Some(lead_start) = hero_tail.find("<p class=\"lead\">")
                && let Some(lead_end) = hero_tail[lead_start..].find("</p>")
            {
                let lead_text = strip_tags(&hero_tail[lead_start..lead_start + lead_end]);
                let words = lead_text.split_whitespace().count();
                if words > 22 {
                    return Err(SiteError::InvalidInput(format!(
                        "index.html: hero lead has {words} words (max 22)."
                    )));
                }
            }
            if let Some(lanes_pos) = html.find("class=\"hero-lanes\"")
                && let Some(stage_pos) = html.find("class=\"stage-shell\"")
                && lanes_pos < stage_pos
            {
                return Err(SiteError::InvalidInput(
                    "index.html: .hero-lanes must appear after .stage-shell.".to_owned(),
                ));
            }
        }
        if let Some(pop_start) = html.find("id=\"appearance-popover\"")
            && let Some(pop_end) = html[pop_start..].find("<main ")
        {
            let pop_slice = &html[pop_start..pop_start + pop_end];
            for banned_id in ["SEAM-04", ">F0<", ">F1<", ">F2<", ">F3<", ">F4<", ">F5<"] {
                if pop_slice.contains(banned_id) {
                    return Err(SiteError::InvalidInput(format!(
                        "index.html: #appearance-popover contains internal ID '{banned_id}'."
                    )));
                }
            }
        }
    }
    Ok(())
}

fn check_unguarded_emails(rel_out: &str, html: &str) -> Result<(), SiteError> {
    let Some(body_idx) = html.find("<body") else {
        return Ok(());
    };
    let mut rest = &html[body_idx..];
    while !rest.is_empty() {
        if let Some(off_start) = rest.find("<!--email_off-->") {
            let before = strip_tags(&rest[..off_start]);
            if before.contains('@') || before.to_ascii_lowercase().contains("&#64;") {
                return Err(SiteError::SecurityViolation(format!(
                    "{rel_out}: unguarded '@' or '&#64;' found outside <!--email_off-->."
                )));
            }
            let after_start = &rest[off_start + 16..];
            if let Some(off_end) = after_start.find("<!--/email_off-->") {
                rest = &after_start[off_end + 17..];
            } else {
                return Err(SiteError::SecurityViolation(format!(
                    "{rel_out}: unclosed <!--email_off--> marker."
                )));
            }
        } else {
            let tail = strip_tags(rest);
            if tail.contains('@') || tail.to_ascii_lowercase().contains("&#64;") {
                return Err(SiteError::SecurityViolation(format!(
                    "{rel_out}: unguarded '@' or '&#64;' found outside <!--email_off-->."
                )));
            }
            break;
        }
    }
    Ok(())
}

fn strip_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for ch in s.chars() {
        if ch == '<' {
            in_tag = true;
        } else if ch == '>' {
            in_tag = false;
        } else if !in_tag {
            out.push(ch);
        }
    }
    out
}

fn strip_style_and_svg(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while !rest.is_empty() {
        let next_style = rest.find("<style");
        let next_svg = rest.find("<svg");
        let cut = match (next_style, next_svg) {
            (Some(a), Some(b)) => Some((a.min(b), if a <= b { "</style>" } else { "</svg>" })),
            (Some(a), None) => Some((a, "</style>")),
            (None, Some(b)) => Some((b, "</svg>")),
            (None, None) => None,
        };
        if let Some((start, end_tag)) = cut {
            out.push_str(&rest[..start]);
            if let Some(end_pos) = rest[start..].find(end_tag) {
                rest = &rest[start + end_pos + end_tag.len()..];
            } else {
                break;
            }
        } else {
            out.push_str(rest);
            break;
        }
    }
    out
}

fn check_duplicate_keyframes_into(
    path: &Path,
    css: &str,
    seen: &mut BTreeSet<String>,
) -> Result<(), SiteError> {
    let mut rest = css;
    while let Some(pos) = rest.find("@keyframes ") {
        let after = &rest[pos + 11..];
        let name: String = after
            .trim_start()
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        if !name.is_empty() && !seen.insert(name.clone()) {
            return Err(SiteError::InvalidInput(format!(
                "{}: duplicate @keyframes '{name}'.",
                path.display()
            )));
        }
        rest = after;
    }
    Ok(())
}

fn parse_integer_attr(tag: &str, attr: &str) -> Option<u32> {
    let val = extract_tag_attr(tag, attr)?;
    if !val.is_empty() && val.bytes().all(|b| b.is_ascii_digit()) {
        val.parse::<u32>().ok().filter(|&n| n > 0)
    } else {
        None
    }
}

fn extract_title(html: &str) -> Option<String> {
    let start = html.find("<title>")? + 7;
    let end = html[start..].find("</title>")?;
    Some(html[start..start + end].trim().to_owned())
}

fn contains_word_token(haystack: &str, token: &str) -> bool {
    let bytes = haystack.as_bytes();
    let mut i = 0usize;
    while let Some(pos) = haystack[i..].find(token) {
        let abs = i + pos;
        let prev_ok = abs == 0 || !bytes[abs - 1].is_ascii_alphanumeric();
        let next = abs + token.len();
        let next_ok = next >= bytes.len() || !bytes[next].is_ascii_alphanumeric();
        if prev_ok && next_ok {
            return true;
        }
        i = abs + token.len();
    }
    false
}

pub fn verify_plan_dag(nodes: &[crate::prangri::ingest::PlanMeta]) -> Result<(), SiteError> {
    use std::collections::{BTreeMap, VecDeque};

    let mut epics = BTreeSet::new();
    let mut keys = BTreeSet::new();
    for node in nodes {
        if !keys.insert(node.key.as_str()) {
            return Err(SiteError::InvalidInput(format!(
                "Duplicate plan key '{}' in {}.",
                node.key, node.rel_path
            )));
        }
        if node.kind == "epic" {
            epics.insert(node.key.as_str());
        }
    }

    let mut indegree: BTreeMap<&str, usize> = BTreeMap::new();
    let mut adj: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for node in nodes {
        indegree.entry(node.key.as_str()).or_insert(0);
        if node.kind == "task"
            && let Some(epic) = node.epic.as_deref()
            && !epics.contains(epic)
        {
            return Err(SiteError::InvalidInput(format!(
                "Plan task '{}' references unknown epic '{epic}'.",
                node.key
            )));
        }
        for dep in &node.depends_on {
            if !keys.contains(dep.as_str()) {
                return Err(SiteError::InvalidInput(format!(
                    "Plan node '{}' depends on unknown key '{dep}'.",
                    node.key
                )));
            }
            adj.entry(dep.as_str()).or_default().push(node.key.as_str());
            *indegree.entry(node.key.as_str()).or_insert(0) += 1;
        }
    }

    let mut queue: VecDeque<&str> = indegree
        .iter()
        .filter_map(|(&k, &deg)| if deg == 0 { Some(k) } else { None })
        .collect();
    let mut visited = 0usize;
    while let Some(cur) = queue.pop_front() {
        visited += 1;
        if let Some(nexts) = adj.get(cur) {
            for &nxt in nexts {
                if let Some(deg) = indegree.get_mut(nxt) {
                    *deg -= 1;
                    if *deg == 0 {
                        queue.push_back(nxt);
                    }
                }
            }
        }
    }

    if visited != indegree.len() {
        return Err(SiteError::InvalidInput(
            "Cycle detected in plan/ dependency DAG.".to_owned(),
        ));
    }
    Ok(())
}

pub fn verify_doc_headers(docs: &[crate::prangri::ingest::DocPage]) -> Result<(), SiteError> {
    for doc in docs {
        let stripped = crate::core::markdown::strip_leading_metadata(&doc.body_md);
        let head: String = stripped.lines().take(28).collect::<Vec<_>>().join("\n");
        for required in [
            "* **Author:**",
            "* **Version:**",
            "* **Status:**",
            "* **Standard:** ASD-STE100",
        ] {
            if !head.contains(required) {
                return Err(SiteError::InvalidInput(format!(
                    "{}: missing required ASD-STE100 header '{required}'.",
                    doc.rel_path
                )));
            }
        }
    }
    Ok(())
}

fn parse_hex_argb(hex: &str) -> Option<u32> {
    let (r, g, b) = crate::core::theme_toml::parse_hex_rgb(hex)?;
    Some(0xFF00_0000 | (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b))
}

fn check_theme_color(
    slug: &str,
    section: &str,
    map: &std::collections::BTreeMap<String, String>,
    key: &str,
    expected_argb: u32,
) -> Result<(), SiteError> {
    let Some(raw) = map.get(key) else {
        return Err(SiteError::InvalidInput(format!(
            "brand/themes/prangri.toml missing {slug}.{section}.{key}."
        )));
    };
    let Some(got) = parse_hex_argb(raw) else {
        return Err(SiteError::InvalidInput(format!(
            "brand/themes/prangri.toml invalid hex {slug}.{section}.{key}: '{raw}'."
        )));
    };
    if got != expected_argb {
        return Err(SiteError::InvalidInput(format!(
            "pn_core::theme drift for {slug}.{section}.{key}: toml={raw} (0x{got:08X}), const=0x{expected_argb:08X}."
        )));
    }
    Ok(())
}

fn check_theme_alpha_bps(
    slug: &str,
    map: &std::collections::BTreeMap<String, String>,
    key: &str,
    expected_bps: u16,
) -> Result<(), SiteError> {
    let Some(raw) = map.get(key) else {
        return Err(SiteError::InvalidInput(format!(
            "brand/themes/prangri.toml missing {slug}.chrome.{key}."
        )));
    };
    let val = raw.parse::<f64>().map_err(|_| {
        SiteError::InvalidInput(format!(
            "brand/themes/prangri.toml invalid alpha {slug}.chrome.{key}: '{raw}'."
        ))
    })?;
    if !val.is_finite() || !(0.0..=1.0).contains(&val) {
        return Err(SiteError::InvalidInput(format!(
            "brand/themes/prangri.toml out-of-range alpha {slug}.chrome.{key}: '{raw}'."
        )));
    }
    let got_bps = (val * 10_000.0).round() as u16;
    if got_bps != expected_bps {
        return Err(SiteError::InvalidInput(format!(
            "pn_core::theme drift for {slug}.chrome.{key}: toml={got_bps} bps, const={expected_bps} bps."
        )));
    }
    Ok(())
}

fn verify_theme_tokens_struct(
    slug: &str,
    parsed: &crate::core::theme_toml::ParsedTheme,
    tokens: &pn_core::theme::ThemeTokens,
) -> Result<usize, SiteError> {
    let expected_pol = match tokens.polarity {
        pn_core::theme::ThemePolarity::Dark => "dark",
        pn_core::theme::ThemePolarity::Light => "light",
    };
    if parsed.polarity != expected_pol {
        return Err(SiteError::InvalidInput(format!(
            "pn_core::theme polarity drift for {slug}: toml='{}', const='{expected_pol}'.",
            parsed.polarity
        )));
    }
    let colors = [
        ("bg_canvas", tokens.bg_canvas),
        ("bg_recessed", tokens.bg_recessed),
        ("bg_elevated", tokens.bg_elevated),
        ("bg_overlay", tokens.bg_overlay),
        ("bg_hover", tokens.bg_hover),
        ("bg_active", tokens.bg_active),
        ("bg_selection", tokens.bg_selection),
        ("fg_primary", tokens.fg_primary),
        ("fg_secondary", tokens.fg_secondary),
        ("fg_muted", tokens.fg_muted),
        ("fg_inverse", tokens.fg_inverse),
        ("fg_disabled", tokens.fg_disabled),
        ("border_subtle", tokens.border_subtle),
        ("border_default", tokens.border_default),
        ("border_strong", tokens.border_strong),
        ("focus_ring", tokens.focus_ring),
        ("focus_ring_outer", tokens.focus_ring_outer),
        ("accent_primary", tokens.accent_primary),
        ("accent_hover", tokens.accent_hover),
        ("accent_active", tokens.accent_active),
        ("accent_on_primary", tokens.accent_on_primary),
        ("status_pass", tokens.status_pass),
        ("status_warn", tokens.status_warn),
        ("status_fail", tokens.status_fail),
        ("status_info", tokens.status_info),
    ];
    for (k, exp) in colors {
        check_theme_color(slug, "chrome", &parsed.chrome, k, exp)?;
    }
    let alphas = [
        ("bg_hover_alpha", tokens.bg_hover_alpha_bps),
        ("bg_active_alpha", tokens.bg_active_alpha_bps),
        ("bg_selection_alpha", tokens.bg_selection_alpha_bps),
    ];
    for (k, exp) in alphas {
        check_theme_alpha_bps(slug, &parsed.chrome, k, exp)?;
    }
    let cvd = [
        ("status_pass", tokens.cvd_status_pass),
        ("status_warn", tokens.cvd_status_warn),
        ("status_fail", tokens.cvd_status_fail),
        ("status_info", tokens.cvd_status_info),
    ];
    for (k, exp) in cvd {
        check_theme_color(slug, "cvd_overlay", &parsed.cvd_overlay, k, exp)?;
    }
    Ok(1 + colors.len() + alphas.len() + cvd.len())
}

fn check_metric_u16(
    section: &str,
    map: &std::collections::BTreeMap<String, String>,
    key: &str,
    expected: u16,
) -> Result<(), SiteError> {
    let Some(raw) = map.get(key) else {
        return Err(SiteError::InvalidInput(format!(
            "brand/tokens.toml missing [{section}].{key}."
        )));
    };
    let got = raw.parse::<u16>().map_err(|_| {
        SiteError::InvalidInput(format!(
            "brand/tokens.toml invalid u16 [{section}].{key}: '{raw}'."
        ))
    })?;
    if got != expected {
        return Err(SiteError::InvalidInput(format!(
            "PRANGRI_METRICS drift for [{section}].{key}: toml={got}, const={expected}."
        )));
    }
    Ok(())
}

fn check_metric_i16(
    section: &str,
    map: &std::collections::BTreeMap<String, String>,
    key: &str,
    expected: i16,
) -> Result<(), SiteError> {
    let Some(raw) = map.get(key) else {
        return Err(SiteError::InvalidInput(format!(
            "brand/tokens.toml missing [{section}].{key}."
        )));
    };
    let got = raw.parse::<i16>().map_err(|_| {
        SiteError::InvalidInput(format!(
            "brand/tokens.toml invalid i16 [{section}].{key}: '{raw}'."
        ))
    })?;
    if got != expected {
        return Err(SiteError::InvalidInput(format!(
            "PRANGRI_METRICS drift for [{section}].{key}: toml={got}, const={expected}."
        )));
    }
    Ok(())
}

pub fn verify_brand_token_parity(
    repo_root: &Path,
    themes: &std::collections::BTreeMap<String, crate::core::theme_toml::ParsedTheme>,
) -> Result<(), SiteError> {
    let tokens_path = repo_root.join("brand/tokens.toml");
    let raw = read_verify_utf8_capped(&tokens_path, MAX_VERIFY_TEXT_BYTES).map_err(|_| {
        SiteError::InvalidInput("Missing canonical brand/tokens.toml manifest.".to_owned())
    })?;

    let mut current_section = String::new();
    let mut typo_scale = std::collections::BTreeMap::new();
    let mut radii = std::collections::BTreeMap::new();
    let mut borders = std::collections::BTreeMap::new();
    let mut elevation = std::collections::BTreeMap::new();
    let mut checked = 0usize;
    for line in raw.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if let Some(sec) = t.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            current_section = sec.trim().to_owned();
            continue;
        }
        let Some((k, v)) = t.split_once('=') else {
            continue;
        };
        let key = k.trim();
        let val = v.trim().trim_matches('"');
        match current_section.as_str() {
            "anchors.prangri-dark" | "anchors.prangri-light" => {
                let theme_key = if current_section == "anchors.prangri-dark" {
                    "prangri-dark"
                } else {
                    "prangri-light"
                };
                let expected = themes
                    .get(theme_key)
                    .and_then(|th| th.chrome.get(key))
                    .map(String::as_str);
                match expected {
                    Some(exp) if exp.eq_ignore_ascii_case(val) => {
                        checked += 1;
                    }
                    Some(exp) => {
                        return Err(SiteError::InvalidInput(format!(
                            "brand/tokens.toml drift for {theme_key}.{key}: got '{val}', expected '{exp}' (brand/themes/prangri.toml)."
                        )));
                    }
                    None => {
                        return Err(SiteError::InvalidInput(format!(
                            "brand/tokens.toml references unknown key {theme_key}.{key}."
                        )));
                    }
                }
            }
            "typography.scale" => {
                typo_scale.insert(key.to_owned(), val.to_owned());
            }
            "radii" => {
                radii.insert(key.to_owned(), val.to_owned());
            }
            "borders" => {
                borders.insert(key.to_owned(), val.to_owned());
            }
            "elevation" => {
                elevation.insert(key.to_owned(), val.to_owned());
            }
            _ => {}
        }
    }

    let dark_parsed = themes.get("prangri-dark").ok_or_else(|| {
        SiteError::InvalidInput("brand/themes/prangri.toml missing prangri-dark.".to_owned())
    })?;
    let light_parsed = themes.get("prangri-light").ok_or_else(|| {
        SiteError::InvalidInput("brand/themes/prangri.toml missing prangri-light.".to_owned())
    })?;
    checked +=
        verify_theme_tokens_struct("prangri-dark", dark_parsed, &pn_core::theme::PRANGRI_DARK)?;
    checked += verify_theme_tokens_struct(
        "prangri-light",
        light_parsed,
        &pn_core::theme::PRANGRI_LIGHT,
    )?;

    let m = pn_core::theme::PRANGRI_METRICS;
    for (k, exp) in [
        ("display_px", m.display_px),
        ("line_height_display_px", m.line_height_display_px),
        ("title_px", m.title_px),
        ("line_height_title_px", m.line_height_title_px),
        ("heading_px", m.heading_px),
        ("line_height_heading_px", m.line_height_heading_px),
        ("body_px", m.body_px),
        ("line_height_body_px", m.line_height_body_px),
        ("caption_px", m.caption_px),
        ("line_height_caption_px", m.line_height_caption_px),
        ("code_px", m.code_px),
        ("line_height_code_px", m.line_height_code_px),
    ] {
        check_metric_u16("typography.scale", &typo_scale, k, exp)?;
        checked += 1;
    }
    for (k, exp) in [
        ("none_px", m.radius_none_px),
        ("sm_px", m.radius_sm_px),
        ("md_px", m.radius_md_px),
        ("lg_px", m.radius_lg_px),
        ("pill_px", m.radius_pill_px),
    ] {
        check_metric_u16("radii", &radii, k, exp)?;
        checked += 1;
    }
    for (k, exp) in [
        ("hairline_px", m.border_hairline_px),
        ("default_px", m.border_default_px),
        ("focus_px", m.border_focus_px),
    ] {
        check_metric_u16("borders", &borders, k, exp)?;
        checked += 1;
    }
    for (lvl, spec) in m.elevation.iter().enumerate() {
        check_metric_i16(
            "elevation",
            &elevation,
            &format!("level_{lvl}_offset_y_px"),
            spec.offset_y_px,
        )?;
        check_metric_u16(
            "elevation",
            &elevation,
            &format!("level_{lvl}_spread_px"),
            spec.spread_px,
        )?;
        check_metric_u16(
            "elevation",
            &elevation,
            &format!("level_{lvl}_blur_px"),
            spec.blur_px,
        )?;
        check_metric_u16(
            "elevation",
            &elevation,
            &format!("level_{lvl}_alpha_bps"),
            spec.alpha_bps,
        )?;
        checked += 4;
    }

    if checked < 118 {
        return Err(SiteError::InvalidInput(format!(
            "brand/tokens.toml parity check verified only {checked} tokens; expected at least 118."
        )));
    }
    Ok(())
}

fn check_legacy_sharbhdev_urls(rel: &str, content: &str) -> Result<(), SiteError> {
    let lower = content.to_ascii_lowercase();
    if lower.contains("sharbhdev.github.io") {
        return Err(SiteError::SecurityViolation(format!(
            "{rel}: legacy host 'sharbhdev.github.io' detected; use 'tantrh.github.io'."
        )));
    }
    if rel.starts_with("docs/adr/") || rel.starts_with("docs/design/gui/") {
        return Ok(());
    }
    if rel == "llms-full.txt" {
        for section in content.split("\n<!-- source: ") {
            if section.starts_with("adr/") || section.starts_with("design/gui.md") {
                continue;
            }
            if section
                .to_ascii_lowercase()
                .contains("github.com/sharbhdev")
            {
                return Err(SiteError::SecurityViolation(format!(
                    "{rel}: legacy org URL 'github.com/sharbhdev' detected outside historical ADR sections."
                )));
            }
        }
        return Ok(());
    }
    if lower.contains("github.com/sharbhdev") {
        return Err(SiteError::SecurityViolation(format!(
            "{rel}: legacy org URL 'github.com/sharbhdev' detected; use 'github.com/Tantrh'."
        )));
    }
    Ok(())
}

/// Zero-dependency strict RFC 8259 JSON syntax validator (depth-bounded).
fn validate_json_rfc8259(input: &str) -> bool {
    struct Parser<'a> {
        bytes: &'a [u8],
        pos: usize,
        depth: usize,
    }
    impl<'a> Parser<'a> {
        fn skip_ws(&mut self) {
            while let Some(&b) = self.bytes.get(self.pos) {
                if matches!(b, b' ' | b'\t' | b'\r' | b'\n') {
                    self.pos += 1;
                } else {
                    break;
                }
            }
        }
        fn parse_value(&mut self) -> bool {
            self.skip_ws();
            if self.depth > 32 {
                return false;
            }
            match self.bytes.get(self.pos) {
                Some(b'{') => self.parse_object(),
                Some(b'[') => self.parse_array(),
                Some(b'"') => self.parse_string(),
                Some(b't') => self.expect(b"true"),
                Some(b'f') => self.expect(b"false"),
                Some(b'n') => self.expect(b"null"),
                Some(b'-' | b'0'..=b'9') => self.parse_number(),
                _ => false,
            }
        }
        fn expect(&mut self, lit: &[u8]) -> bool {
            if self.bytes.get(self.pos..self.pos + lit.len()) == Some(lit) {
                self.pos += lit.len();
                true
            } else {
                false
            }
        }
        fn parse_string(&mut self) -> bool {
            if self.bytes.get(self.pos) != Some(&b'"') {
                return false;
            }
            self.pos += 1;
            while let Some(&b) = self.bytes.get(self.pos) {
                self.pos += 1;
                match b {
                    b'"' => return true,
                    b'\\' => {
                        let Some(&esc) = self.bytes.get(self.pos) else {
                            return false;
                        };
                        self.pos += 1;
                        if esc == b'u' {
                            let Some(hex) = self.bytes.get(self.pos..self.pos + 4) else {
                                return false;
                            };
                            if !hex.iter().all(u8::is_ascii_hexdigit) {
                                return false;
                            }
                            self.pos += 4;
                        } else if !matches!(
                            esc,
                            b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't'
                        ) {
                            return false;
                        }
                    }
                    0x00..=0x1f => return false,
                    _ => {}
                }
            }
            false
        }
        fn parse_number(&mut self) -> bool {
            if self.bytes.get(self.pos) == Some(&b'-') {
                self.pos += 1;
            }
            match self.bytes.get(self.pos) {
                Some(b'0') => self.pos += 1,
                Some(b'1'..=b'9') => {
                    self.pos += 1;
                    while matches!(self.bytes.get(self.pos), Some(b'0'..=b'9')) {
                        self.pos += 1;
                    }
                }
                _ => return false,
            }
            if self.bytes.get(self.pos) == Some(&b'.') {
                self.pos += 1;
                if !matches!(self.bytes.get(self.pos), Some(b'0'..=b'9')) {
                    return false;
                }
                while matches!(self.bytes.get(self.pos), Some(b'0'..=b'9')) {
                    self.pos += 1;
                }
            }
            if matches!(self.bytes.get(self.pos), Some(b'e' | b'E')) {
                self.pos += 1;
                if matches!(self.bytes.get(self.pos), Some(b'+' | b'-')) {
                    self.pos += 1;
                }
                if !matches!(self.bytes.get(self.pos), Some(b'0'..=b'9')) {
                    return false;
                }
                while matches!(self.bytes.get(self.pos), Some(b'0'..=b'9')) {
                    self.pos += 1;
                }
            }
            true
        }
        fn parse_array(&mut self) -> bool {
            self.pos += 1;
            self.depth += 1;
            self.skip_ws();
            if self.bytes.get(self.pos) == Some(&b']') {
                self.pos += 1;
                self.depth -= 1;
                return true;
            }
            loop {
                if !self.parse_value() {
                    return false;
                }
                self.skip_ws();
                match self.bytes.get(self.pos) {
                    Some(b',') => self.pos += 1,
                    Some(b']') => {
                        self.pos += 1;
                        self.depth -= 1;
                        return true;
                    }
                    _ => return false,
                }
            }
        }
        fn parse_object(&mut self) -> bool {
            self.pos += 1;
            self.depth += 1;
            self.skip_ws();
            if self.bytes.get(self.pos) == Some(&b'}') {
                self.pos += 1;
                self.depth -= 1;
                return true;
            }
            loop {
                self.skip_ws();
                if !self.parse_string() {
                    return false;
                }
                self.skip_ws();
                if self.bytes.get(self.pos) != Some(&b':') {
                    return false;
                }
                self.pos += 1;
                if !self.parse_value() {
                    return false;
                }
                self.skip_ws();
                match self.bytes.get(self.pos) {
                    Some(b',') => self.pos += 1,
                    Some(b'}') => {
                        self.pos += 1;
                        self.depth -= 1;
                        return true;
                    }
                    _ => return false,
                }
            }
        }
    }
    let mut p = Parser {
        bytes: input.as_bytes(),
        pos: 0,
        depth: 0,
    };
    p.skip_ws();
    if p.bytes.get(p.pos) != Some(&b'{') {
        return false;
    }
    if !p.parse_object() {
        return false;
    }
    p.skip_ws();
    p.pos == p.bytes.len()
}

/// Validates and strips inert `<script type="application/ld+json">` blocks strictly inside `<head>`.
pub fn strip_and_verify_json_ld(path: &Path, html: &str) -> Result<String, SiteError> {
    const OPEN: &str = "<script type=\"application/ld+json\">";
    const CLOSE: &str = "</script>";
    let lower = html.to_ascii_lowercase();
    let head_end = lower.find("</head>");
    let mut out = String::with_capacity(html.len());
    let mut offset = 0usize;
    while let Some(rel) = lower[offset..].find(OPEN) {
        let start = offset + rel;
        if let Some(end_idx) = head_end
            && start >= end_idx
        {
            return Err(SiteError::SecurityViolation(format!(
                "{}: application/ld+json block must reside strictly inside <head>.",
                path.display()
            )));
        }
        let body_start = start + OPEN.len();
        let Some(close_rel) = lower[body_start..].find(CLOSE) else {
            return Err(SiteError::SecurityViolation(format!(
                "{}: unclosed application/ld+json <script> tag.",
                path.display()
            )));
        };
        let body = html[body_start..body_start + close_rel].trim();
        let body_low = body.to_ascii_lowercase();
        if body.is_empty()
            || !validate_json_rfc8259(body)
            || body.contains('<')
            || !body.contains("\"@context\"")
            || !body.contains("https://schema.org")
            || body_low.contains("javascript:")
            || body_low.contains("vbscript:")
            || body_low.contains("data:text/html")
        {
            return Err(SiteError::SecurityViolation(format!(
                "{}: invalid application/ld+json payload.",
                path.display()
            )));
        }
        out.push_str(&html[offset..start]);
        offset = body_start + close_rel + CLOSE.len();
    }
    out.push_str(&html[offset..]);
    Ok(out)
}

/// Permit `<script>` on Tier-1 routes strictly when it is an inert `application/ld+json` block.
pub fn verify_tier1_no_executable_scripts(path: &Path, html: &str) -> Result<(), SiteError> {
    let no_ld = strip_and_verify_json_ld(path, html)?;
    if no_ld.to_ascii_lowercase().contains("<script") {
        return Err(SiteError::SecurityViolation(format!(
            "{}: forbidden executable or non-canonical <script> tag detected.",
            path.display()
        )));
    }
    Ok(())
}

#[cfg(test)]
mod hardening_tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_dir(tag: &str) -> PathBuf {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "pn-site-verify-{tag}-{}-{nanos}-{seq}",
            std::process::id()
        ))
    }

    #[test]
    fn read_regular_file_capped_enforces_limit() {
        let dir = unique_temp_dir("cap");
        let _ = fs::create_dir_all(&dir);
        let f = dir.join("sample.txt");
        let _ = fs::write(&f, b"0123456789");
        assert!(read_regular_file_capped(&f, 10).is_ok());
        assert!(read_regular_file_capped(&f, 9).is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn walk_out_rejects_symlinks() {
        use std::os::unix::fs::symlink;

        let dir = unique_temp_dir("sym");
        let out = dir.join("out");
        let _ = fs::create_dir_all(&out);
        let outside = dir.join("outside.html");
        let _ = fs::write(&outside, b"<html></html>");
        let _ = symlink(&outside, out.join("index.html"));

        let mut acc = WalkAcc::default();
        let mut visited = 0usize;
        assert!(walk_out(&out, &out, 0, &mut visited, &mut acc).is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn pre_ga_links_reject_clickable_and_allow_plain_text() {
        assert!(
            check_pre_ga_html_links("index.html", "<a href=\"https://app.prangri.dev/\">App</a>")
                .is_err()
        );
        assert!(
            check_pre_ga_html_links("index.html", "<a href=\"https://sharbh.shop/\">Shop</a>")
                .is_err()
        );
        assert!(
            check_pre_ga_html_links("roadmap/index.html", "<p>app.prangri.dev (Planned)</p>")
                .is_ok()
        );
        assert!(
            check_pre_ga_markdown_links("llms.txt", "- [App](https://app.prangri.dev/)").is_err()
        );
        assert!(
            check_pre_ga_html_links("index.html", "<a href=\"https://hub.prangri.dev/\">Hub</a>")
                .is_ok()
        );
        assert!(
            check_pre_ga_html_links(
                "index.html",
                "<a href=\"https://market.prangri.dev/\">Market</a>"
            )
            .is_ok()
        );
        assert!(
            check_pre_ga_markdown_links("llms.txt", "- [Hub](https://hub.prangri.dev/)").is_ok()
        );
        assert!(
            check_pre_ga_markdown_links("llms.txt", "- [Market](https://market.prangri.dev/)")
                .is_ok()
        );
        assert!(check_pre_ga_markdown_links("llms.txt", "- Prangri Hub (Planned)").is_ok());
    }

    #[test]
    fn zone1_and_encoded_email_and_headers_checks() {
        assert!(check_zone1_terms("index.html", "fierce pratyangira guardian").is_err());
        assert!(check_zone1_terms("index.html", "prangri ui toolkit").is_ok());
        assert!(check_unguarded_emails("index.html", "<body>a&#64;b.dev</body>").is_err());
        assert!(
            check_unguarded_emails(
                "index.html",
                "<body><!--email_off-->a&#64;b.dev<!--/email_off--></body>"
            )
            .is_ok()
        );
        assert!(
            verify_cloudflare_headers_all(
                crate::core::edge::CLOUDFLARE_HEADERS,
                false,
                false,
                false
            )
            .is_ok()
        );
        let bad = crate::core::edge::CLOUDFLARE_HEADERS
            .replace("media-src 'none'; ", "media-src https://sharbh.dev; ");
        assert!(verify_cloudflare_headers_all(&bad, false, false, false).is_err());
        let ok_html = vec![
            "index.html".to_owned(),
            "docs/design/renderer/index.html".to_owned(),
            "proofs/index.html".to_owned(),
        ];
        assert!(
            verify_redirects_no_static_shadowing(crate::core::edge::CLOUDFLARE_REDIRECTS, &ok_html)
                .is_ok()
        );
        for shadowed in [
            "investors/index.html",
            "investors/deck/index.html",
            "investors.html",
            "design/foo/index.html",
            "gates/index.html",
        ] {
            let files = vec![shadowed.to_owned()];
            assert!(
                verify_redirects_no_static_shadowing(
                    crate::core::edge::CLOUDFLARE_REDIRECTS,
                    &files
                )
                .is_err(),
                "expected shadowing error for {shadowed}"
            );
        }
        assert!(
            verify_redirects_no_static_shadowing("/old /new 302\n", &["old/index.html".to_owned()])
                .is_err()
        );
        assert!(
            verify_redirects_no_static_shadowing(
                "/old/* /new/:splat 302\n",
                &["old/page/index.html".to_owned()]
            )
            .is_err()
        );
    }

    #[test]
    fn tier1_script_guard_allows_only_strict_json_ld() {
        let p = Path::new("index.html");
        let ok = r#"<head><script type="application/ld+json">{"@context":"https://schema.org","@type":"SoftwareApplication","name":"Prangri"}</script></head>"#;
        assert!(verify_tier1_no_executable_scripts(p, ok).is_ok());

        for bad in [
            r#"<script>alert(1)</script>"#,
            r#"<script type="module" src="x.js"></script>"#,
            r#"<script type="application/ld+json" src="x.js">{"@context":"https://schema.org"}</script>"#,
            r#"<script type="application/ld+json" onload="x">{"@context":"https://schema.org"}</script>"#,
            r#"<script type="application/ld+json">alert(1)</script>"#,
            r#"<script type="application/ld+json">{"@context":"https://schema.org","a":"</script><script>"}</script>"#,
            r#"<script type="application/ld+json">{"@context":"https://schema.org","u":"javascript:alert(1)"}</script>"#,
        ] {
            assert!(
                verify_tier1_no_executable_scripts(p, bad).is_err(),
                "must reject: {bad}"
            );
        }
        assert!(
            verify_tier1_no_executable_scripts(
                p,
                r#"<head></head><body><script type="application/ld+json">{"@context":"https://schema.org"}</script></body>"#
            )
            .is_err(),
            "must reject JSON-LD outside <head>"
        );
        assert!(
            verify_tier1_no_executable_scripts(
                p,
                r#"<head><script type="application/ld+json">{"@context":"https://schema.org",}</script></head>"#
            )
            .is_err(),
            "must reject trailing comma in JSON-LD"
        );
    }

    #[test]
    fn legacy_sharbhdev_guard_enforces_active_and_allows_historical_adrs() {
        assert!(
            check_legacy_sharbhdev_urls("index.html", "https://sharbhdev.github.io/prangri")
                .is_err()
        );
        assert!(
            check_legacy_sharbhdev_urls(
                "docs/adr/0001/index.html",
                "https://sharbhdev.github.io/prangri"
            )
            .is_err()
        );
        assert!(
            check_legacy_sharbhdev_urls("index.html", "https://github.com/SharbhDev/prangri")
                .is_err()
        );
        assert!(
            check_legacy_sharbhdev_urls(
                "docs/adr/0001/index.html",
                "https://github.com/SharbhDev/sharbh"
            )
            .is_ok()
        );
        assert!(
            check_legacy_sharbhdev_urls(
                "docs/design/gui/index.html",
                "https://github.com/SharbhDev/sharbh"
            )
            .is_ok()
        );
        assert!(check_legacy_sharbhdev_urls("llms-full.txt", "# Corpus\n<!-- source: adr/0001-toolkit.md -->\nhttps://github.com/SharbhDev/sharbh\n").is_ok());
        assert!(check_legacy_sharbhdev_urls("llms-full.txt", "# Corpus\n<!-- source: design/renderer.md -->\nhttps://github.com/SharbhDev/sharbh\n").is_err());
    }

    #[test]
    fn verify_brand_token_parity_passes_full_tokens() -> Result<(), SiteError> {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let theme_raw = fs::read_to_string(repo.join("brand/themes/prangri.toml"))?;
        let themes = crate::core::theme_toml::parse_theme_toml(&theme_raw)?;
        verify_brand_token_parity(&repo, &themes)
    }

    #[test]
    fn verify_brand_token_parity_rejects_drift() -> Result<(), SiteError> {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let theme_raw = fs::read_to_string(repo.join("brand/themes/prangri.toml"))?;
        let base = crate::core::theme_toml::parse_theme_toml(&theme_raw)?;

        // 1. Hex color drift.
        let mut color_drift = base.clone();
        if let Some(d) = color_drift.get_mut("prangri-dark") {
            d.chrome
                .insert("accent_hover".to_owned(), "#000000".to_owned());
        }
        assert!(verify_brand_token_parity(&repo, &color_drift).is_err());

        // 2. Alpha float drift.
        let mut alpha_drift = base.clone();
        if let Some(d) = alpha_drift.get_mut("prangri-dark") {
            d.chrome
                .insert("bg_hover_alpha".to_owned(), "0.99".to_owned());
        }
        assert!(verify_brand_token_parity(&repo, &alpha_drift).is_err());

        // 3. CVD overlay drift.
        let mut cvd_drift = base.clone();
        if let Some(l) = cvd_drift.get_mut("prangri-light") {
            l.cvd_overlay
                .insert("status_pass".to_owned(), "#FFFFFF".to_owned());
        }
        assert!(verify_brand_token_parity(&repo, &cvd_drift).is_err());

        Ok(())
    }

    #[test]
    fn verify_top_level_css_assets_enforces_hash_and_combined_keyframes() -> Result<(), SiteError> {
        let base = std::env::temp_dir().join(format!("pn-site-verify-css-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let assets = base.join("assets");
        fs::create_dir_all(&assets)?;

        // Reject unhashed top-level CSS (including unhashed nx.css).
        fs::write(assets.join("site.css"), b"body{color:red;}\n")?;
        assert!(verify_top_level_css_assets(&base, false).is_err());
        fs::remove_file(assets.join("site.css"))?;

        let a = b"@keyframes shared-spin { from { opacity: 0; } to { opacity: 1; } }\n";
        let a_hex = sha256_hex(a);
        let b = b"body { color: #fff; }\n";
        let b_hex = sha256_hex(b);
        fs::write(assets.join(format!("themes.{}.css", &b_hex[..12])), b)?;
        fs::write(assets.join(format!("site.{}.css", &a_hex[..12])), a)?;

        // Reject missing assets/nx.<sha12>.css.
        assert!(verify_top_level_css_assets(&base, false).is_err());

        // Reject unhashed assets/nx.css.
        let nx = pn_web::NX_COMPONENTS_CSS.as_bytes();
        let nx_hex = sha256_hex(nx);
        assert_eq!(nx_hex, EXPECTED_NX_CSS_SHA256);
        fs::write(assets.join("nx.css"), nx)?;
        assert!(verify_top_level_css_assets(&base, false).is_err());
        fs::remove_file(assets.join("nx.css"))?;

        // Reject wrong-digest assets/nx.<sha12>.css.
        let bad_nx = b".nx-badge { color: red; }\n";
        let bad_nx_hex = sha256_hex(bad_nx);
        let bad_nx_path = assets.join(format!("nx.{}.css", &bad_nx_hex[..12]));
        fs::write(&bad_nx_path, bad_nx)?;
        assert!(verify_top_level_css_assets(&base, false).is_err());
        fs::remove_file(&bad_nx_path)?;

        // Accept valid hashed CSS including locked nx.<sha12>.css and return sorted metadata.
        fs::write(assets.join(format!("nx.{}.css", &nx_hex[..12])), nx)?;
        let entries = verify_top_level_css_assets(&base, false)?;
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].path, format!("assets/nx.{}.css", &nx_hex[..12]));
        assert_eq!(entries[0].sha256, nx_hex);
        assert_eq!(entries[0].raw_bytes, nx.len() as u64);
        assert_eq!(entries[0].gzip_bytes, deterministic_gzip_len(nx)? as u64);
        assert_eq!(entries[1].path, format!("assets/site.{}.css", &a_hex[..12]));
        assert_eq!(entries[1].sha256, a_hex);
        assert_eq!(entries[1].raw_bytes, a.len() as u64);
        assert_eq!(entries[1].gzip_bytes, deterministic_gzip_len(a)? as u64);
        assert_eq!(
            entries[2].path,
            format!("assets/themes.{}.css", &b_hex[..12])
        );
        assert!(verify_top_level_css_assets(&base, true).is_err());

        // Reject duplicate @keyframes across separate top-level CSS files.
        let c = b"@keyframes shared-spin { to { opacity: 0.5; } }\n";
        let c_hex = sha256_hex(c);
        fs::write(assets.join(format!("extra.{}.css", &c_hex[..12])), c)?;
        assert!(verify_top_level_css_assets(&base, false).is_err());

        let _ = fs::remove_dir_all(&base);
        Ok(())
    }

    #[test]
    fn script_tag_verifiers_reject_event_handlers_external_urls_and_spoofing()
    -> Result<(), SiteError> {
        let base = std::env::temp_dir().join(format!("pn-site-script-tags-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let arcade_dir = base.join("assets/arcade");
        let island_dir = base.join("assets/islands");
        let flag_dir = base.join("assets/flagship");
        fs::create_dir_all(&arcade_dir)?;
        fs::create_dir_all(&island_dir)?;
        fs::create_dir_all(&flag_dir)?;

        let js_bytes = b"export {};";
        let wasm_bytes = b"\0asm\x01\0\0\0";
        let js_sri = crate::core::edge::sha256_sri(js_bytes);
        let wasm_sri = crate::core::edge::sha256_sri(wasm_bytes);
        fs::write(arcade_dir.join("boot.js"), js_bytes)?;
        fs::write(arcade_dir.join("pn_arcade.wasm"), wasm_bytes)?;
        let isl_js = "assets/islands/0123456789ab-pn_island.js";
        let isl_wasm = "assets/islands/0123456789ab-pn_island.wasm";
        fs::write(base.join(isl_js), js_bytes)?;
        fs::write(base.join(isl_wasm), wasm_bytes)?;
        let flg_js = "assets/flagship/0123456789ab-pn_flagship.js";
        let flg_wasm = "assets/flagship/0123456789ab-pn_flagship.wasm";
        fs::write(base.join(flg_js), js_bytes)?;
        fs::write(base.join(flg_wasm), wasm_bytes)?;

        let ok_arcade = format!(
            r#"<script type="module" data-note="a > b" src="/assets/arcade/boot.js?v=0123456789ab" integrity="{js_sri}" crossorigin="anonymous" data-game-id="1" data-wasm-url="/assets/arcade/pn_arcade.wasm" data-wasm-integrity="{wasm_sri}"></script>"#
        );
        assert!(verify_arcade_script_tag(&base, "play/demo/index.html", &ok_arcade, "1").is_ok());

        for bad in [
            // Swapped integrity attributes (catches parse_str_attr("integrity=\"") collision).
            format!(
                r#"<script type="module" src="/assets/arcade/boot.js" data-wasm-integrity="{js_sri}" integrity="{wasm_sri}" crossorigin="anonymous" data-game-id="1" data-wasm-url="/assets/arcade/pn_arcade.wasm"></script>"#
            ),
            // External, protocol-relative, and Cf invisible-format script/WASM URLs.
            format!(
                r#"<script type="module" src="https://evil.example/assets/arcade/boot.js" integrity="{js_sri}" crossorigin="anonymous" data-game-id="1" data-wasm-url="/assets/arcade/pn_arcade.wasm" data-wasm-integrity="{wasm_sri}"></script>"#
            ),
            format!(
                r#"<script type="module" src="/assets/arcade/boot.js" integrity="{js_sri}" crossorigin="anonymous" data-game-id="1" data-wasm-url="//evil.example/assets/arcade/pn_arcade.wasm" data-wasm-integrity="{wasm_sri}"></script>"#
            ),
            format!(
                "<script type=\"module\" src=\"/assets/arcade/boot.js\u{1BCA0}\" integrity=\"{js_sri}\" crossorigin=\"anonymous\" data-game-id=\"1\" data-wasm-url=\"/assets/arcade/pn_arcade.wasm\" data-wasm-integrity=\"{wasm_sri}\"></script>"
            ),
            // Event handlers (standard, HTML5 `/` tag-name delimiter, mid-tag `/`, and after quoted `>`).
            format!(
                r#"<script type="module" onload="x" src="/assets/arcade/boot.js" integrity="{js_sri}" crossorigin="anonymous" data-game-id="1" data-wasm-url="/assets/arcade/pn_arcade.wasm" data-wasm-integrity="{wasm_sri}"></script>"#
            ),
            format!(
                r#"<script/onload="x" type="module" src="/assets/arcade/boot.js" integrity="{js_sri}" crossorigin="anonymous" data-game-id="1" data-wasm-url="/assets/arcade/pn_arcade.wasm" data-wasm-integrity="{wasm_sri}"></script>"#
            ),
            format!(
                r#"<script type="module" src="/assets/arcade/boot.js" /onload="x" integrity="{js_sri}" crossorigin="anonymous" data-game-id="1" data-wasm-url="/assets/arcade/pn_arcade.wasm" data-wasm-integrity="{wasm_sri}"></script>"#
            ),
            format!(
                r#"<script type="module" data-note=">" onload="x" src="/assets/arcade/boot.js" integrity="{js_sri}" crossorigin="anonymous" data-game-id="1" data-wasm-url="/assets/arcade/pn_arcade.wasm" data-wasm-integrity="{wasm_sri}"></script>"#
            ),
            // Duplicate `src` smuggled via `/` tag-name delimiter.
            format!(
                r#"<script/src="https://evil.example/x.js" type="module" src="/assets/arcade/boot.js" integrity="{js_sri}" crossorigin="anonymous" data-game-id="1" data-wasm-url="/assets/arcade/pn_arcade.wasm" data-wasm-integrity="{wasm_sri}"></script>"#
            ),
            // Attribute-value substring spoofing.
            format!(
                r#"<script data-spoof='type="module" crossorigin="anonymous" data-game-id="1"' src="/assets/arcade/boot.js" integrity="{js_sri}" data-wasm-url="/assets/arcade/pn_arcade.wasm" data-wasm-integrity="{wasm_sri}"></script>"#
            ),
        ] {
            assert!(
                verify_arcade_script_tag(&base, "play/demo/index.html", &bad, "1").is_err(),
                "arcade must reject: {bad}"
            );
        }

        for bad_isl in [
            format!(
                r#"<script type="module" data-island="studio" src="https://evil.example/{isl_js}" integrity="{js_sri}" crossorigin="anonymous" data-wasm-url="/{isl_wasm}" data-wasm-integrity="{wasm_sri}"></script>"#
            ),
            format!(
                r#"<script data-spoof='type="module" data-island="studio" crossorigin="anonymous"' src="/{isl_js}" integrity="{js_sri}" data-wasm-url="/{isl_wasm}" data-wasm-integrity="{wasm_sri}"></script>"#
            ),
            format!(
                r#"<script/onload="x" type="module" data-island="studio" src="/{isl_js}" integrity="{js_sri}" crossorigin="anonymous" data-wasm-url="/{isl_wasm}" data-wasm-integrity="{wasm_sri}"></script>"#
            ),
        ] {
            assert!(
                verify_island_script_tag(
                    &base,
                    "learn/studio/index.html",
                    &bad_isl,
                    isl_js,
                    isl_wasm
                )
                .is_err(),
                "island must reject: {bad_isl}"
            );
        }

        for bad_flg in [
            format!(
                r#"<script type="module" ontoggle="x" src="/{flg_js}" integrity="{js_sri}" crossorigin="anonymous" data-game-id="1" data-grid="8" data-wasm="/{flg_wasm}" data-wasm-sri="{wasm_sri}"></script>"#
            ),
            format!(
                r#"<script type="module" src="/{flg_js}" integrity="{js_sri}" crossorigin="anonymous" data-game-id="1" data-grid="8" data-wasm="//evil.example/{flg_wasm}" data-wasm-sri="{wasm_sri}"></script>"#
            ),
            format!(
                r#"<script data-spoof='type="module" crossorigin="anonymous" data-game-id="1" data-grid="8"' src="/{flg_js}" integrity="{js_sri}" data-wasm="/{flg_wasm}" data-wasm-sri="{wasm_sri}"></script>"#
            ),
        ] {
            assert!(
                verify_flagship_script_tag(
                    &base,
                    "play/skyrail/index.html",
                    &bad_flg,
                    flg_js,
                    flg_wasm,
                    "1",
                    "8"
                )
                .is_err(),
                "flagship must reject: {bad_flg}"
            );
        }

        let _ = fs::remove_dir_all(&base);
        Ok(())
    }

    #[test]
    fn external_assets_internal_links_and_img_dims_enforce_protocol_rel_srcset_traversal_and_symlinks()
    -> Result<(), SiteError> {
        // Protocol-relative, leading-whitespace, and multi-candidate srcset external URLs fail.
        for bad in [
            r#"<script src="//evil.example/x.js"></script>"#,
            r#"<img src=" https://evil.example/x.png">"#,
            r#"<img srcset="/local.png 1x, https://evil.example/x.png 2x">"#,
            r#"<img srcset="/local.png 1x, //evil.example/x.png 2x">"#,
        ] {
            assert!(
                check_external_assets("index.html", bad).is_err(),
                "must reject external asset: {bad}"
            );
        }
        assert!(
            check_external_assets("index.html", r#"<img srcset="/a.png 1x, /b.png 2x">"#).is_ok()
        );

        let base =
            std::env::temp_dir().join(format!("pn-site-links-hardening-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base)?;
        fs::write(base.join("index.html"), b"ok")?;

        // Quote-embedded '>' inside alt attribute must not break img dimension check, while
        // spoofed data-width/data-height must not satisfy width/height.
        assert!(
            check_img_dimensions(
                "index.html",
                &base,
                r#"<img alt="a > b" width="640" height="360" src="/assets/missing.png">"#,
                ""
            )
            .is_ok()
        );
        assert!(
            check_img_dimensions(
                "index.html",
                &base,
                r#"<img data-width="640" data-height="360" src="/assets/missing.png">"#,
                ""
            )
            .is_err()
        );

        // Traversal and protocol-relative internal links must be counted as broken.
        let mut broken = 0usize;
        check_internal_links(
            &base,
            "index.html",
            r#"<a href="/../../etc/passwd">t</a><a href="//evil.example/x">p</a>"#,
            "",
            &mut broken,
        )?;
        assert_eq!(broken, 2);

        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let outside = base.join("outside.html");
            fs::write(&outside, b"secret")?;
            symlink(&outside, base.join("sym.html"))?;
            let mut sym_broken = 0usize;
            check_internal_links(
                &base,
                "index.html",
                r#"<a href="/sym.html">sym</a>"#,
                "",
                &mut sym_broken,
            )?;
            assert_eq!(sym_broken, 1);
        }

        let _ = fs::remove_dir_all(&base);
        Ok(())
    }
}
