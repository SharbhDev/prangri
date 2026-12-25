use crate::core::edge::SiteTarget;
use crate::core::error::SiteError;
use crate::core::theme_toml::ParsedTheme;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

pub const SITE_CSS: &str = include_str!("../../assets/tokens.css");
pub const NX_CSS: &str = include_str!("../../assets/nx.css");
pub const ARCADE_CSS: &str = include_str!("../../assets/arcade.css");

pub fn write_theme_and_assets(
    repo_root: &Path,
    out_dir: &Path,
    themes: &BTreeMap<String, ParsedTheme>,
    target: SiteTarget,
    fonts_dir: Option<&Path>,
) -> Result<(), SiteError> {
    let assets_dir = out_dir.join("assets");
    fs::create_dir_all(&assets_dir)?;

    let mut css = String::new();
    if let Some(fdir) = fonts_dir {
        let (_emitted, font_css) = crate::core::webfont::stage_webfonts(fdir, &assets_dir)?;
        css.push_str(&font_css);
        css.push('\n');
    }
    css.push_str(SITE_CSS);
    css.push('\n');
    css.push_str(NX_CSS);
    css.push('\n');
    css.push_str(ARCADE_CSS);
    css.push('\n');
    css.push_str(&emit_prangri_token_css(themes));
    fs::write(assets_dir.join("site.css"), css)?;

    // Strict allowlist: copy ONLY brand/assets/ (NEVER brand/drafts/ or brand/social/).
    let brand_src = repo_root.join("brand/assets");
    let brand_dst = assets_dir.join("brand");
    fs::create_dir_all(&brand_dst)?;
    if brand_src.is_dir() {
        let mut entries: Vec<_> = fs::read_dir(&brand_src)?.filter_map(Result::ok).collect();
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let path = entry.path();
            if path.is_file() {
                let ext_ok = path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
                    matches!(
                        e.to_ascii_lowercase().as_str(),
                        "svg" | "png" | "jpg" | "jpeg" | "webp" | "gif"
                    )
                });
                if ext_ok {
                    fs::copy(&path, brand_dst.join(entry.file_name()))?;
                }
            }
        }
    }

    let print_src = repo_root.join("brand/print");
    if print_src.is_dir() {
        let print_dst = assets_dir.join("print");
        fs::create_dir_all(&print_dst)?;
        let mut entries: Vec<_> = fs::read_dir(&print_src)?.filter_map(Result::ok).collect();
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let Ok(ft) = entry.file_type() else {
                continue;
            };
            if ft.is_symlink() || !ft.is_file() {
                continue;
            }
            let path = entry.path();
            let is_svg = path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("svg"));
            if is_svg {
                fs::copy(&path, print_dst.join(entry.file_name()))?;
            }
        }
    }

    if target == SiteTarget::Website {
        let wall_src = repo_root.join("brand/wallpapers");
        if wall_src.is_dir() {
            let wall_dst = assets_dir.join("wallpapers");
            fs::create_dir_all(&wall_dst)?;
            let mut entries: Vec<_> = fs::read_dir(&wall_src)?.filter_map(Result::ok).collect();
            entries.sort_by_key(|e| e.file_name());
            for entry in entries {
                let Ok(ft) = entry.file_type() else {
                    continue;
                };
                if ft.is_symlink() || !ft.is_file() {
                    continue;
                }
                let path = entry.path();
                let ext_ok = path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
                    matches!(
                        e.to_ascii_lowercase().as_str(),
                        "jpg" | "jpeg" | "png" | "webp"
                    )
                });
                if ext_ok {
                    fs::copy(&path, wall_dst.join(entry.file_name()))?;
                }
            }
        }
    }
    Ok(())
}

fn emit_prangri_token_css(themes: &BTreeMap<String, ParsedTheme>) -> String {
    let mut out = String::from("/* --- Generated from brand/themes/prangri.toml --- */\n");
    if let Some(dark) = themes.get("prangri-dark") {
        emit_cvd_block(&mut out, ":root:has(#cvd-safe:checked)", dark);
    }
    if let Some(light) = themes.get("prangri-light") {
        emit_cvd_block(
            &mut out,
            ":root:has(#theme-light:checked):has(#cvd-safe:checked)",
            light,
        );
        out.push_str("@media (prefers-color-scheme: light) {\n");
        emit_cvd_block(
            &mut out,
            "  :root:has(#theme-auto:checked):has(#cvd-safe:checked)",
            light,
        );
        out.push_str("}\n");
    }
    out
}

fn emit_cvd_block(out: &mut String, selector: &str, theme: &ParsedTheme) {
    let pairs: &[(&str, &str)] = &[
        ("status_pass", "--pn-ok"),
        ("status_warn", "--pn-warn"),
        ("status_fail", "--pn-danger"),
        ("status_info", "--pn-info"),
        ("diff_add_fg", "--pn-diff-add"),
        ("diff_del_fg", "--pn-diff-del"),
    ];
    let mut body = String::new();
    for (key, var) in pairs {
        if let Some(hex) = theme.cvd_overlay.get(*key) {
            body.push_str(&format!("  {var}: {hex};\n"));
        }
    }
    if !body.is_empty() {
        out.push_str(&format!("{selector} {{\n{body}}}\n"));
    }
}

pub fn prune_unreferenced_brand_assets(out_dir: &Path) -> Result<(), SiteError> {
    let brand_dir = out_dir.join("assets/brand");
    if !brand_dir.is_dir() {
        return Ok(());
    }
    let mut candidates = Vec::new();
    for entry in fs::read_dir(&brand_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_file()
            && let Some(name) = entry.file_name().to_str()
        {
            candidates.push((name.to_owned(), path));
        }
    }
    if candidates.is_empty() {
        return Ok(());
    }

    let mut scan_files = Vec::new();
    collect_html_files(out_dir, &mut scan_files)?;
    let css_path = out_dir.join("assets/site.css");
    if css_path.is_file() {
        scan_files.push(css_path);
    }

    let mut haystack = String::new();
    for path in scan_files {
        if let Ok(content) = fs::read_to_string(&path) {
            haystack.push_str(&content);
            haystack.push('\n');
        }
    }

    for (name, path) in candidates {
        let needle = format!("assets/brand/{name}");
        if !haystack.contains(&needle) {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

fn collect_html_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) -> Result<(), SiteError> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_html_files(&path, out)?;
        } else if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("html") {
            out.push(path);
        }
    }
    Ok(())
}

/// Vendored Lucide Icons (ISC License) minimal inline SVG paths.
pub fn icon(name: &str) -> &'static str {
    match name {
        "check" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 6 9 17l-5-5"/></svg>"#
        }
        "shield" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/></svg>"#
        }
        "shield-alert" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="M12 8v4"/><path d="M12 16h.01"/></svg>"#
        }
        "layers" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m12.83 2.18a2 2 0 0 0-1.66 0L2.6 6.08a1 1 0 0 0 0 1.83l8.58 3.91a2 2 0 0 0 1.66 0l8.58-3.9a1 1 0 0 0 0-1.83Z"/><path d="m22 17.65-9.17 4.16a2 2 0 0 1-1.66 0L2 17.65"/><path d="m22 12.65-9.17 4.16a2 2 0 0 1-1.66 0L2 12.65"/></svg>"#
        }
        "book-open" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 7v14"/><path d="M3 18a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1h5a4 4 0 0 1 4 4 4 4 0 0 1 4-4h5a1 1 0 0 1 1 1v13a1 1 0 0 1-1 1h-6a3 3 0 0 0-3 3 3 3 0 0 0-3-3z"/></svg>"#
        }
        "github" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M15 22v-4a4.8 4.8 0 0 0-1-3.5c3 0 6-2 6-5.5.08-1.25-.27-2.48-1-3.5.28-1.15.28-2.35 0-3.5 0 0-1 0-3 1.5-2.64-.5-5.36-.5-8 0C6 2 5 2 5 2c-.3 1.15-.3 2.35 0 3.5A5.403 5.403 0 0 0 4 9c0 3.5 3 5.5 6 5.5-.39.49-.68 1.05-.85 1.65-.17.6-.22 1.23-.15 1.85v4"/><path d="M9 18c-4.51 2-5-2-7-2"/></svg>"#
        }
        "sun" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="4"/><path d="M12 2v2"/><path d="M12 20v2"/><path d="m4.93 4.93 1.41 1.41"/><path d="m17.66 17.66 1.41 1.41"/><path d="M2 12h2"/><path d="M20 12h2"/><path d="m6.34 17.66-1.41 1.41"/><path d="m19.07 4.93-1.41 1.41"/></svg>"#
        }
        "moon" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/></svg>"#
        }
        "sun-moon" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 8a2.83 2.83 0 0 0 4 4 4 4 0 1 1-4-4"/><path d="M12 2v2"/><path d="M12 20v2"/><path d="m4.9 4.9 1.4 1.4"/><path d="m17.7 17.7 1.4 1.4"/><path d="M2 12h2"/><path d="M20 12h2"/><path d="m6.3 17.7-1.4 1.4"/><path d="m19.1 4.9-1.4 1.4"/></svg>"#
        }
        "cpu" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect width="16" height="16" x="4" y="4" rx="2"/><rect width="6" height="6" x="9" y="9" rx="1"/><path d="M15 2v2"/><path d="M15 20v2"/><path d="M2 15h2"/><path d="M2 9h2"/><path d="M20 15h2"/><path d="M20 9h2"/><path d="M9 2v2"/><path d="M9 20v2"/></svg>"#
        }
        "arrow-right" => {
            r#"<svg class="icon arrow-glide" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 12h14"/><path d="m12 5 7 7-7 7"/></svg>"#
        }
        "zap" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 14a1 1 0 0 1-.78-1.63l9.9-10.2a.5.5 0 0 1 .86.46l-1.92 6.02A1 1 0 0 0 13 10h7a1 1 0 0 1 .78 1.63l-9.9 10.2a.5.5 0 0 1-.86-.46l1.92-6.02A1 1 0 0 0 11 14z"/></svg>"#
        }
        "sparkles" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9.937 15.5A2 2 0 0 0 8.5 14.063l-6.135-1.582a.5.5 0 0 1 0-.962L8.5 9.936A2 2 0 0 0 9.937 8.5l1.582-6.135a.5.5 0 0 1 .963 0L14.063 8.5A2 2 0 0 0 15.5 9.937l6.135 1.581a.5.5 0 0 1 0 .964L15.5 14.063a2 2 0 0 0-1.437 1.437l-1.582 6.135a.5.5 0 0 1-.963 0z"/><path d="M20 3v4"/><path d="M22 5h-4"/><path d="M4 17v2"/><path d="M5 18H3"/></svg>"#
        }
        "eye" => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0"/><circle cx="12" cy="12" r="3"/></svg>"#
        }
        _ => {
            r#"<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><circle cx="12" cy="12" r="9"/></svg>"#
        }
    }
}
