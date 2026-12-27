use crate::core::edge::SiteTarget;
use crate::core::error::SiteError;
use crate::core::theme_toml::ParsedTheme;
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

const MAX_THEME_DIR_ENTRIES: usize = 8_192;
const MAX_THEME_SCAN_DEPTH: usize = 32;
const MAX_BRAND_ASSET_BYTES: u64 = 16 * 1024 * 1024;
const MAX_SCAN_TEXT_BYTES: u64 = 8 * 1024 * 1024;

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

fn reject_symlink_dir(dir: &Path) -> Result<(), SiteError> {
    match fs::symlink_metadata(dir) {
        Ok(meta) => {
            if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
                return Err(SiteError::SecurityViolation(format!(
                    "directory '{}' must be a regular non-symlink directory",
                    dir.display()
                )));
            }
            Ok(())
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(SiteError::Io(e)),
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

fn ensure_real_dir(dir: &Path) -> Result<(), SiteError> {
    for ancestor in dir.ancestors() {
        if ancestor.as_os_str().is_empty() || is_system_root_symlink(ancestor) {
            continue;
        }
        if let Ok(meta) = fs::symlink_metadata(ancestor)
            && (meta.file_type().is_symlink() || !meta.file_type().is_dir())
        {
            return Err(SiteError::SecurityViolation(format!(
                "directory ancestor '{}' must be a regular non-symlink directory",
                ancestor.display()
            )));
        }
    }
    reject_symlink_dir(dir)?;
    fs::create_dir_all(dir)?;
    reject_symlink_dir(dir)
}

fn is_real_dir(dir: &Path) -> Result<bool, SiteError> {
    match fs::symlink_metadata(dir) {
        Ok(meta) => {
            if meta.file_type().is_symlink() {
                return Err(SiteError::SecurityViolation(format!(
                    "directory '{}' must not be a symlink",
                    dir.display()
                )));
            }
            Ok(meta.file_type().is_dir())
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(SiteError::Io(e)),
    }
}

fn reject_symlink_or_nonfile(path: &Path) -> Result<(), SiteError> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if meta.file_type().is_symlink() || !meta.file_type().is_file() {
                return Err(SiteError::SecurityViolation(format!(
                    "path '{}' must be a regular non-symlink file",
                    path.display()
                )));
            }
            Ok(())
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(SiteError::Io(e)),
    }
}

fn read_regular_capped(path: &Path, max_bytes: u64) -> Result<Vec<u8>, SiteError> {
    let meta = fs::symlink_metadata(path)?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(SiteError::SecurityViolation(format!(
            "asset '{}' must be a regular non-symlink file",
            path.display()
        )));
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(unix_o_nofollow() | unix_o_nonblock());
    }
    let file = opts.open(path)?;
    let fmeta = file.metadata()?;
    if !fmeta.file_type().is_file() {
        return Err(SiteError::SecurityViolation(format!(
            "asset '{}' is not a regular file",
            path.display()
        )));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        if meta.dev() != fmeta.dev() || meta.ino() != fmeta.ino() {
            return Err(SiteError::SecurityViolation(format!(
                "asset '{}' changed identity while opening",
                path.display()
            )));
        }
    }
    if fmeta.len() > max_bytes {
        return Err(SiteError::BudgetExceeded(format!(
            "asset '{}' exceeds {max_bytes} byte limit",
            path.display()
        )));
    }
    let mut buf = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut buf)?;
    if buf.len() as u64 > max_bytes {
        return Err(SiteError::BudgetExceeded(format!(
            "asset '{}' exceeds {max_bytes} byte limit",
            path.display()
        )));
    }
    Ok(buf)
}

fn write_regular_atomic(path: &Path, bytes: &[u8]) -> Result<(), SiteError> {
    static TMP_SEQ: AtomicU64 = AtomicU64::new(0);
    reject_symlink_or_nonfile(path)?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    reject_symlink_dir(parent)?;
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("asset");
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = parent.join(format!(".{name}.{}.{seq}.tmp", std::process::id()));
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(unix_o_nofollow() | unix_o_nonblock());
    }
    let mut file = opts.open(&tmp)?;
    let fmeta = match file.metadata() {
        Ok(m) => m,
        Err(e) => {
            let _ = fs::remove_file(&tmp);
            return Err(SiteError::Io(e));
        }
    };
    if !fmeta.file_type().is_file() {
        drop(file);
        let _ = fs::remove_file(&tmp);
        return Err(SiteError::SecurityViolation(format!(
            "temp file '{}' is not a regular file",
            tmp.display()
        )));
    }
    if let Err(e) = file.write_all(bytes).and_then(|()| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(&tmp);
        return Err(SiteError::Io(e));
    }
    drop(file);
    if let Err(e) = reject_symlink_or_nonfile(path) {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        SiteError::Io(e)
    })
}

fn copy_regular_asset(src: &Path, dst: &Path) -> Result<(), SiteError> {
    let bytes = read_regular_capped(src, MAX_BRAND_ASSET_BYTES)?;
    write_regular_atomic(dst, &bytes)
}

fn read_dir_bounded(dir: &Path) -> Result<Vec<fs::DirEntry>, SiteError> {
    let mut entries = Vec::new();
    for entry in fs::read_dir(dir)? {
        if entries.len() >= MAX_THEME_DIR_ENTRIES {
            return Err(SiteError::BudgetExceeded(format!(
                "directory '{}' exceeded {MAX_THEME_DIR_ENTRIES} entries",
                dir.display()
            )));
        }
        entries.push(entry?);
    }
    entries.sort_by_key(|e| e.file_name());
    Ok(entries)
}

pub const SITE_CSS: &str = include_str!("../../assets/tokens.css");
pub const NX_CSS: &str = include_str!("../../assets/nx.css");
pub const ARCADE_CSS: &str = include_str!("../../assets/arcade.css");
pub const PREFS_JS_REL: &str = "assets/prefs.js";
pub const PREFS_JS: &str = "(()=>{try{const s=localStorage,g=[[\"pn-morph\",\"pn_morph\"],[\"pn-theme\",\"pn_theme_v3\"],[\"pn-density\",\"pn_density\"]];g.forEach(([n,k])=>{const v=s.getItem(k),e=v&&document.getElementById(v);if(e&&e.name===n)e.checked=true;});const c=document.getElementById(\"cvd-safe\");if(c&&s.getItem(\"pn_vision\")===\"1\")c.checked=true;document.addEventListener(\"change\",ev=>{const t=ev.target;if(!t||!t.id)return;for(const[n,k]of g){if(t.name===n&&t.checked){s.setItem(k,t.id);return;}}if(t.id===\"cvd-safe\")s.setItem(\"pn_vision\",t.checked?\"1\":\"0\");});}catch(_){}})();";

/// Returns the deterministic SHA-256 SRI hash for `assets/prefs.js`.
pub fn prefs_js_sri() -> String {
    crate::core::edge::sha256_sri(PREFS_JS.as_bytes())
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
    write_regular_atomic(&assets_dir.join("site.css"), css.as_bytes())?;
    write_regular_atomic(&assets_dir.join("prefs.js"), PREFS_JS.as_bytes())?;

    // Strict allowlist: copy ONLY brand/assets/ (NEVER brand/drafts/ or brand/social/).
    let brand_src = repo_root.join("brand/assets");
    let brand_dst = assets_dir.join("brand");
    ensure_real_dir(&brand_dst)?;
    if is_real_dir(&brand_src)? {
        for entry in read_dir_bounded(&brand_src)? {
            let path = entry.path();
            let meta = fs::symlink_metadata(&path)?;
            if meta.file_type().is_symlink() || !meta.file_type().is_file() {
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
                    copy_regular_asset(&path, &wall_dst.join(entry.file_name()))?;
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
    let pairs: &[(&str, &str, Option<&str>)] = &[
        ("status_pass", "--pn-ok", Some("--pn-ok-soft")),
        ("status_warn", "--pn-warn", Some("--pn-warn-soft")),
        ("status_fail", "--pn-danger", Some("--pn-danger-soft")),
        ("status_info", "--pn-info", Some("--pn-info-soft")),
        ("diff_add_fg", "--pn-diff-add", None),
        ("diff_del_fg", "--pn-diff-del", None),
    ];
    let mut body = String::new();
    for (key, var, soft_var) in pairs {
        if let Some(hex) = theme.cvd_overlay.get(*key) {
            body.push_str(&format!("  {var}: {hex};\n"));
            if let Some(soft) = soft_var {
                body.push_str(&format!(
                    "  {soft}: color-mix(in srgb, {hex} 13%, transparent);\n"
                ));
            }
        }
    }
    if !body.is_empty() {
        out.push_str(&format!("{selector} {{\n{body}}}\n"));
    }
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
        if !meta.file_type().is_symlink()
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
            if !meta.file_type().is_symlink()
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
        if meta.file_type().is_symlink() {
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
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_dir(tag: &str) -> PathBuf {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "pn-site-theme-{tag}-{}-{nanos}-{seq}",
            std::process::id()
        ))
    }

    #[test]
    fn all_site_icons_render_from_shared_ir() {
        let fallback = icon("__unknown_icon_name__");
        assert!(fallback.contains(r#"<circle cx="12" cy="12" r="9"/>"#));

        for &name in ICON_NAMES {
            let svg = icon(name);
            assert!(
                svg.starts_with(r#"<svg class="icon"#),
                "icon {name} missing icon class: {svg}"
            );
            assert!(
                svg.contains(r#"aria-hidden="true""#),
                "icon {name} missing aria-hidden: {svg}"
            );
            assert!(
                svg.ends_with("</svg>"),
                "icon {name} missing closing svg: {svg}"
            );
            assert_ne!(
                svg, fallback,
                "icon {name} fell back instead of resolving from srx-icons IR"
            );
            if name == "arrow-right" {
                assert!(
                    svg.contains("arrow-glide"),
                    "arrow-right missing arrow-glide class: {svg}"
                );
            }
        }
    }

    #[test]
    fn write_theme_and_assets_writes_css_and_rejects_oversize_read() {
        let root = unique_temp_dir("ok");
        let repo = root.join("repo");
        let out = root.join("out");
        let _ = fs::create_dir_all(&repo);
        let _ = fs::create_dir_all(&out);
        let themes = BTreeMap::new();
        assert!(write_theme_and_assets(&repo, &out, &themes, SiteTarget::Website, None).is_ok());
        let css_path = out.join("assets/site.css");
        assert!(css_path.is_file());
        assert!(read_regular_capped(&css_path, 4).is_err());
        let _ = fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn write_theme_and_assets_rejects_symlink_css_target() {
        use std::os::unix::fs::symlink;

        let root = unique_temp_dir("sym");
        let repo = root.join("repo");
        let out = root.join("out");
        let assets = out.join("assets");
        let _ = fs::create_dir_all(&repo);
        let _ = fs::create_dir_all(&assets);
        let outside = root.join("outside.txt");
        let _ = fs::write(&outside, b"keep");
        let _ = symlink(&outside, assets.join("site.css"));

        let themes = BTreeMap::new();
        assert!(write_theme_and_assets(&repo, &out, &themes, SiteTarget::Website, None).is_err());
        assert_eq!(fs::read(&outside).ok().as_deref(), Some(&b"keep"[..]));

        let real_out = root.join("real-out");
        let _ = fs::create_dir_all(&real_out);
        let sym_out = root.join("sym-out");
        let _ = symlink(&real_out, &sym_out);
        assert!(ensure_real_dir(&sym_out.join("nested")).is_err());
        assert!(!real_out.join("nested").exists());

        let _ = fs::remove_dir_all(&root);
    }
}
