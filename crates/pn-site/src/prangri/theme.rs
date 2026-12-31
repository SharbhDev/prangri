use crate::core::edge::SiteTarget;
use crate::core::error::SiteError;
use crate::core::theme_toml::ParsedTheme;
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

mod fsio;

use fsio::{
    copy_regular_asset, ensure_real_dir, is_real_dir, read_dir_bounded, read_regular_capped,
    reject_symlink_dir, write_regular_atomic,
};

const MAX_THEME_DIR_ENTRIES: usize = 8_192;
const MAX_THEME_SCAN_DEPTH: usize = 32;
const MAX_BRAND_ASSET_BYTES: u64 = 16 * 1024 * 1024;
const MAX_SCAN_TEXT_BYTES: u64 = 8 * 1024 * 1024;

pub const SITE_CSS: &str = concat!(
    include_str!("../../assets/tokens/base.css"),
    include_str!("../../assets/tokens/content.css"),
    include_str!("../../assets/tokens/appearance.css")
);
pub const STUDIO_CSS: &str = include_str!("../../assets/studio.css");
pub const NX_CSS: &str = pn_web::NX_COMPONENTS_CSS;
pub const INTERACTIVE_CSS: &str = pn_web::NX_INTERACTIVE_CSS;
pub const ARCADE_CSS: &str = include_str!("../../assets/arcade.css");

/// Strip CSS `/* ... */` block comments and blank lines while preserving quoted strings.
pub fn strip_css_comments_and_blank_lines(css: &str) -> String {
    let bytes = css.as_bytes();
    let mut cleaned = String::with_capacity(css.len());
    let mut i = 0usize;
    let mut quote: Option<u8> = None;
    let mut escaped = false;

    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == q {
                quote = None;
            }
            if let Some(ch) = css[i..].chars().next() {
                cleaned.push(ch);
                i += ch.len_utf8();
            } else {
                break;
            }
            continue;
        }
        if b == b'"' || b == b'\'' {
            quote = Some(b);
            cleaned.push(b as char);
            i += 1;
            continue;
        }
        if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            i += 2;
            let mut saw_newline = false;
            while i < bytes.len() {
                if bytes[i] == b'\n' {
                    saw_newline = true;
                }
                if bytes[i] == b'*' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
                    i += 2;
                    break;
                }
                i += 1;
            }
            if saw_newline {
                if !cleaned.ends_with('\n') {
                    cleaned.push('\n');
                }
            } else {
                let prev_ws = cleaned.chars().last().is_none_or(char::is_whitespace);
                let next_ws = css[i..].chars().next().is_none_or(char::is_whitespace);
                if !prev_ws && !next_ws {
                    cleaned.push(' ');
                }
            }
            continue;
        }
        if let Some(ch) = css[i..].chars().next() {
            cleaned.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }

    let mut out = String::with_capacity(cleaned.len());
    for line in cleaned.lines() {
        if !line.trim().is_empty() {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

/// Emit a top-level immutable CSS asset directly as `<stem>.<sha12>.css` (no unhashed copy).
pub(crate) fn write_hashed_css_asset(
    assets_dir: &Path,
    stem: &str,
    css_bytes: &[u8],
) -> Result<String, SiteError> {
    let hash12 = crate::core::edge::sha256_hex12(css_bytes);
    let filename = format!("{stem}.{hash12}.css");
    write_regular_atomic(&assets_dir.join(&filename), css_bytes)?;
    Ok(filename)
}

pub fn write_theme_and_assets(
    repo_root: &Path,
    out_dir: &Path,
    themes: &BTreeMap<String, ParsedTheme>,
    target: SiteTarget,
    fonts_dir: Option<&Path>,
) -> Result<(), SiteError> {
    reject_symlink_dir(out_dir)?;
    let assets_dir = out_dir.join("assets");
    ensure_real_dir(&assets_dir)?;

    let mut css = String::new();
    css.push_str(SITE_CSS);
    css.push('\n');
    css.push_str(ARCADE_CSS);
    let minified_site_css = strip_css_comments_and_blank_lines(&css);
    write_hashed_css_asset(&assets_dir, "site", minified_site_css.as_bytes())?;

    // Isolate optional WOFF 1.0 @font-face declarations and showcase/brand styles in studio.<sha12>.css.
    let mut studio_css = String::new();
    if let Some(fdir) = fonts_dir {
        let (_emitted, font_css) = crate::core::webfont::stage_webfonts(fdir, &assets_dir)?;
        studio_css.push_str(&font_css);
        studio_css.push('\n');
    }
    studio_css.push_str(STUDIO_CSS);
    let minified_studio_css = strip_css_comments_and_blank_lines(&studio_css);
    write_hashed_css_asset(&assets_dir, "studio", minified_studio_css.as_bytes())?;
    write_hashed_css_asset(&assets_dir, "interactive", INTERACTIVE_CSS.as_bytes())?;
    write_hashed_css_asset(&assets_dir, "nx", NX_CSS.as_bytes())?;
    let _ = themes;

    // Strict allowlist: copy ONLY brand/assets/ (NEVER brand/drafts/ or brand/social/).
    let brand_src = repo_root.join("brand/assets");
    let brand_dst = assets_dir.join("brand");
    ensure_real_dir(&brand_dst)?;
    if is_real_dir(&brand_src)? {
        for entry in read_dir_bounded(&brand_src)? {
            let path = entry.path();
            let meta = fs::symlink_metadata(&path)?;
            if crate::is_symlink_or_reparse(&meta) || !meta.file_type().is_file() {
                continue;
            }
            let ext_ok = path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
                matches!(
                    e.to_ascii_lowercase().as_str(),
                    "svg" | "png" | "jpg" | "jpeg" | "webp" | "gif"
                )
            });
            if ext_ok {
                copy_regular_asset(&path, &brand_dst.join(entry.file_name()))?;
            }
        }
    }

    let print_src = repo_root.join("brand/print");
    if is_real_dir(&print_src)? {
        let print_dst = assets_dir.join("print");
        ensure_real_dir(&print_dst)?;
        for entry in read_dir_bounded(&print_src)? {
            let path = entry.path();
            let Ok(meta) = fs::symlink_metadata(&path) else {
                continue;
            };
            if crate::is_symlink_or_reparse(&meta) || !meta.file_type().is_file() {
                continue;
            }
            let is_svg = path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("svg"));
            if is_svg {
                copy_regular_asset(&path, &print_dst.join(entry.file_name()))?;
            }
        }
    }

    if target == SiteTarget::Website {
        let wall_src = repo_root.join("brand/wallpapers");
        if is_real_dir(&wall_src)? {
            let wall_dst = assets_dir.join("wallpapers");
            ensure_real_dir(&wall_dst)?;
            for entry in read_dir_bounded(&wall_src)? {
                let path = entry.path();
                let Ok(meta) = fs::symlink_metadata(&path) else {
                    continue;
                };
                if crate::is_symlink_or_reparse(&meta) || !meta.file_type().is_file() {
                    continue;
                }
                let ext_ok = path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
                    matches!(
                        e.to_ascii_lowercase().as_str(),
                        "jpg" | "jpeg" | "png" | "webp"
                    )
                });
                if ext_ok {
                    copy_regular_asset(&path, &wall_dst.join(entry.file_name()))?;
                }
            }
        }
    }
    Ok(())
}

pub fn prune_unreferenced_brand_assets(out_dir: &Path) -> Result<(), SiteError> {
    if !is_real_dir(out_dir)? {
        return Ok(());
    }
    let brand_dir = out_dir.join("assets/brand");
    if !is_real_dir(&brand_dir)? {
        return Ok(());
    }
    let mut candidates = Vec::new();
    for entry in read_dir_bounded(&brand_dir)? {
        let path = entry.path();
        let meta = fs::symlink_metadata(&path)?;
        if !crate::is_symlink_or_reparse(&meta)
            && meta.file_type().is_file()
            && let Some(name) = entry.file_name().to_str()
        {
            candidates.push((name.to_owned(), path));
        }
    }
    if candidates.is_empty() {
        return Ok(());
    }

    let mut scan_files = Vec::new();
    let mut visited = 0usize;
    collect_html_files(out_dir, 0, &mut visited, &mut scan_files)?;
    let mut css_haystack = String::new();
    let assets_dir = out_dir.join("assets");
    if is_real_dir(&assets_dir)? {
        for entry in read_dir_bounded(&assets_dir)? {
            let path = entry.path();
            let meta = fs::symlink_metadata(&path)?;
            if !crate::is_symlink_or_reparse(&meta)
                && meta.file_type().is_file()
                && path.extension().and_then(|e| e.to_str()) == Some("css")
                && let Ok(bytes) = read_regular_capped(&path, MAX_SCAN_TEXT_BYTES)
                && let Ok(content) = String::from_utf8(bytes)
            {
                css_haystack.push_str(&content);
                css_haystack.push('\n');
            }
        }
    }

    let mut haystack = String::new();
    for path in scan_files {
        if let Ok(bytes) = read_regular_capped(&path, MAX_SCAN_TEXT_BYTES)
            && let Ok(content) = String::from_utf8(bytes)
        {
            haystack.push_str(&content);
            haystack.push('\n');
        }
    }

    for (name, path) in candidates {
        let html_needle = format!("assets/brand/{name}");
        let css_needle = format!("brand/{name}");
        if !haystack.contains(&html_needle)
            && !css_haystack.contains(&html_needle)
            && !css_haystack.contains(&css_needle)
        {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

fn collect_html_files(
    dir: &Path,
    depth: usize,
    visited: &mut usize,
    out: &mut Vec<std::path::PathBuf>,
) -> Result<(), SiteError> {
    if depth > MAX_THEME_SCAN_DEPTH {
        return Err(SiteError::BudgetExceeded(format!(
            "HTML scan depth exceeded {MAX_THEME_SCAN_DEPTH} at '{}'",
            dir.display()
        )));
    }
    for entry in fs::read_dir(dir)? {
        if *visited >= MAX_THEME_DIR_ENTRIES {
            return Err(SiteError::BudgetExceeded(format!(
                "HTML scan exceeded {MAX_THEME_DIR_ENTRIES} entries at '{}'",
                dir.display()
            )));
        }
        *visited += 1;
        let entry = entry?;
        let path = entry.path();
        let meta = fs::symlink_metadata(&path)?;
        if crate::is_symlink_or_reparse(&meta) {
            continue;
        }
        if meta.file_type().is_dir() {
            collect_html_files(&path, depth + 1, visited, out)?;
        } else if meta.file_type().is_file()
            && path.extension().and_then(|e| e.to_str()) == Some("html")
        {
            out.push(path);
        }
    }
    Ok(())
}

pub const ICON_NAMES: &[&str] = &[
    "check",
    "shield",
    "shield-alert",
    "layers",
    "book-open",
    "github",
    "sun",
    "moon",
    "sun-moon",
    "cpu",
    "arrow-right",
    "zap",
    "sparkles",
    "sliders",
    "palette",
    "eye",
];

/// Prangri clean-room `Apache-2.0` inline SVG icons rendered from the mirrored `srx-icons` packed `0.25 px` vector IR.
pub fn icon(name: &str) -> &'static str {
    use crate::ir::{IconStyle, OpticalSize, render_svg_inner};
    use crate::ui_icons::lookup_ui_icon;
    use std::collections::HashMap;
    use std::sync::OnceLock;

    const FALLBACK: &str = r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" aria-hidden="true"><circle cx="12" cy="12" r="9"/></svg>"#;
    match name {
        "sparkles" => {
            return r#"<svg class="icon" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 3L14.2 9.8L21 12L14.2 14.2L12 21L9.8 14.2L3 12L9.8 9.8Z"/></svg>"#;
        }
        "sliders" => {
            return r#"<svg class="icon" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 6H20M4 12H20M4 18H20"/><circle cx="9" cy="6" r="2" fill="currentColor" stroke="none"/><circle cx="15" cy="12" r="2" fill="currentColor" stroke="none"/><circle cx="11" cy="18" r="2" fill="currentColor" stroke="none"/></svg>"#;
        }
        "palette" => {
            return r#"<svg class="icon" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="13.5" cy="6.5" r="0.75" fill="currentColor"/><circle cx="17.5" cy="10.5" r="0.75" fill="currentColor"/><circle cx="8.5" cy="7.5" r="0.75" fill="currentColor"/><circle cx="6.5" cy="12.5" r="0.75" fill="currentColor"/><path d="M12 2C6.5 2 2 6.5 2 12s4.5 10 10 10c.93 0 1.65-.75 1.65-1.69 0-.44-.18-.84-.44-1.12-.29-.29-.44-.65-.44-1.13a1.64 1.64 0 0 1 1.67-1.67h2c3.05 0 5.56-2.5 5.56-5.55C21.97 6.01 17.46 2 12 2Z"/></svg>"#;
        }
        "sun" => {
            return r#"<svg class="icon" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="4"/><path d="M12 3V5M12 19V21M3 12H5M19 12H21M5.6 5.6L7 7M17 17L18.4 18.4M5.6 18.4L7 17M17 7L18.4 5.6"/></svg>"#;
        }
        "sun-moon" => {
            return r#"<svg class="icon" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3" y="4" width="18" height="12" rx="2"/><path d="M8 20H16M12 16V20"/></svg>"#;
        }
        "moon" => {
            return r#"<svg class="icon" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 14.5A8 8 0 1 1 9.5 4A6.5 6.5 0 0 0 20 14.5Z"/></svg>"#;
        }
        "eye" => {
            return r#"<svg class="icon" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M2 12C4.5 7.5 8 5.5 12 5.5C16 5.5 19.5 7.5 22 12C19.5 16.5 16 18.5 12 18.5C8 18.5 4.5 16.5 2 12Z"/><circle cx="12" cy="12" r="2.75"/></svg>"#;
        }
        "github" => {
            return r#"<svg class="icon" width="16" height="16" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M12 .5a12 12 0 0 0-3.79 23.4c.6.11.82-.26.82-.58v-2.03c-3.34.73-4.04-1.61-4.04-1.61-.55-1.39-1.33-1.76-1.33-1.76-1.09-.74.08-.73.08-.73 1.2.09 1.84 1.24 1.84 1.24 1.07 1.84 2.81 1.31 3.5 1 .11-.78.42-1.31.76-1.61-2.66-.3-5.47-1.33-5.47-5.93 0-1.31.47-2.38 1.24-3.22-.12-.3-.54-1.52.12-3.18 0 0 1.01-.32 3.3 1.23a11.5 11.5 0 0 1 6 0c2.29-1.55 3.3-1.23 3.3-1.23.66 1.66.24 2.88.12 3.18.77.84 1.24 1.91 1.24 3.22 0 4.61-2.81 5.63-5.48 5.92.43.37.81 1.1.81 2.22v3.29c0 .32.22.7.83.58A12 12 0 0 0 12 .5Z"/></svg>"#;
        }
        _ => {}
    }
    static CACHE: OnceLock<HashMap<&'static str, String>> = OnceLock::new();

    let cache = CACHE.get_or_init(|| {
        let mut map = HashMap::with_capacity(ICON_NAMES.len());
        for &site_name in ICON_NAMES {
            let ir_id = match site_name {
                "github" => "git-forge",
                "sparkles" => "sparkle",
                other => other,
            };
            let Some(spec) = lookup_ui_icon(ir_id) else {
                continue;
            };
            let cls = if site_name == "arrow-right" {
                "icon arrow-glide"
            } else {
                "icon"
            };
            let inner = render_svg_inner(spec.vector, OpticalSize::Size24, IconStyle::Outline);
            map.insert(
                site_name,
                format!(
                    r#"<svg class="{cls}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">{inner}</svg>"#
                ),
            );
        }
        map
    });

    cache.get(name).map_or(FALLBACK, String::as_str)
}

#[cfg(test)]
mod tests;
