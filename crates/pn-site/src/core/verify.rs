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

mod assets;
mod brand;
mod content;
mod corpus;
mod json;
mod site;
mod walk;

use assets::{
    verify_arcade_script_tag, verify_content_addressed_asset, verify_flagship_script_tag,
    verify_island_script_tag, verify_top_level_css_assets,
};
pub use brand::verify_brand_token_parity;
use content::{
    check_duplicate_keyframes_into, check_img_dimensions, check_internal_links,
    check_m4_selectors_and_hero, check_pre_ga_html_links, check_pre_ga_markdown_links,
    check_unguarded_emails, check_zone1_terms, contains_word_token, extract_title,
    strip_style_and_svg,
};
pub use content::{verify_doc_headers, verify_plan_dag};
use corpus::{
    verify_cloudflare_headers_all, verify_corpus_propagation, verify_redirects_no_static_shadowing,
};
use json::check_legacy_sharbhdev_urls;
pub use json::{strip_and_verify_json_ld, verify_tier1_no_executable_scripts};
pub use site::{
    verify_site, verify_site_all, verify_site_for_target, verify_site_full, verify_site_with_arcade,
};
use walk::{
    WalkAcc, check_external_assets, count_repo_js_files, find_inline_event_handler,
    resolve_contained_real_file, walk_out,
};

const MAX_VERIFY_SCAN_DEPTH: usize = 32;
const MAX_VERIFY_SCAN_ENTRIES: usize = 32_768;
const MAX_VERIFY_ASSET_BYTES: u64 = 16 * 1024 * 1024;
const MAX_VERIFY_TEXT_BYTES: u64 = 8 * 1024 * 1024;

fn is_real_dir(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .is_ok_and(|m| !crate::is_symlink_or_reparse(&m) && m.file_type().is_dir())
}

fn is_real_file(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .is_ok_and(|m| !crate::is_symlink_or_reparse(&m) && m.file_type().is_file())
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
pub const SITE_CSS_GZIP_HARD_CAP: usize = 20_480;
pub const NX_CSS_GZIP_HARD_CAP: usize = 10_240;
pub const EXPECTED_NX_CSS_SHA256: &str =
    "c20f5d79a1bacc744b70174c94b8787dd2842c37dd1f6a40ec7a62d75f858381";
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
    ("play/prismdash/index.html", "/play/prismdash/*", "33", "8"),
    (
        "play/prismslide/index.html",
        "/play/prismslide/*",
        "34",
        "8",
    ),
    ("play/prismvial/index.html", "/play/prismvial/*", "35", "8"),
    ("play/prismraid/index.html", "/play/prismraid/*", "36", "8"),
    ("play/prismlode/index.html", "/play/prismlode/*", "37", "8"),
    (
        "play/prismrover/index.html",
        "/play/prismrover/*",
        "38",
        "8",
    ),
    ("play/prismheli/index.html", "/play/prismheli/*", "39", "8"),
    ("play/prismlift/index.html", "/play/prismlift/*", "40", "8"),
    ("play/prismdive/index.html", "/play/prismdive/*", "41", "8"),
    ("play/prismdome/index.html", "/play/prismdome/*", "42", "8"),
    ("play/prismfort/index.html", "/play/prismfort/*", "43", "8"),
    ("play/prismdisc/index.html", "/play/prismdisc/*", "44", "8"),
    ("play/prismchef/index.html", "/play/prismchef/*", "45", "8"),
    (
        "play/prismserve/index.html",
        "/play/prismserve/*",
        "46",
        "8",
    ),
    (
        "play/prismrally/index.html",
        "/play/prismrally/*",
        "47",
        "8",
    ),
    ("play/prismpipe/index.html", "/play/prismpipe/*", "48", "8"),
    (
        "play/prismsweep/index.html",
        "/play/prismsweep/*",
        "49",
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

pub(crate) fn flagship_slugs() -> Vec<&'static str> {
    FLAGSHIP_ROUTES
        .iter()
        .filter_map(|(rel, _, _, _)| rel.strip_prefix("play/")?.strip_suffix("/index.html"))
        .collect()
}

pub(crate) fn arcade_slugs() -> Vec<&'static str> {
    ARCADE_ROUTES
        .iter()
        .filter_map(|(rel, _, _)| rel.strip_prefix("play/")?.strip_suffix("/index.html"))
        .collect()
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

#[cfg(test)]
mod hardening_tests;
