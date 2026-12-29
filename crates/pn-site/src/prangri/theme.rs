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
pub const NX_CSS: &str = pn_web::NX_COMPONENTS_CSS;
pub const ARCADE_CSS: &str = include_str!("../../assets/arcade.css");
pub const PREFS_JS_REL: &str = "assets/prefs.js";
pub const PREFS_JS: &str = "(()=>{try{const s=localStorage,g=[[\"pn-morph\",\"pn_morph\"],[\"pn-theme\",\"pn_theme_v3\"],[\"pn-density\",\"pn_density\"],[\"pn-pal\",\"pn_pal\"]];g.forEach(([n,k])=>{const v=s.getItem(k),e=v&&document.getElementById(v);if(e&&e.name===n)e.checked=true;});const c=document.getElementById(\"cvd-safe\");if(c&&s.getItem(\"pn_vision\")===\"1\")c.checked=true;document.addEventListener(\"change\",ev=>{const t=ev.target;if(!t||!t.id)return;for(const[n,k]of g){if(t.name===n&&t.checked){s.setItem(k,t.id);return;}}if(t.id===\"cvd-safe\")s.setItem(\"pn_vision\",t.checked?\"1\":\"0\");});}catch(_){}})();";

/// Verified MIT-licensed community theme palette entry (dark + light paired).
pub struct CommunityTheme {
    pub slug: &'static str,
    pub label: &'static str,
    pub dark: [&'static str; 11],
    pub light: [&'static str; 11],
}

/// Ordered as `[bg, band, panel, elevated, ink, prose, muted, border, border_strong, accent, accent_ink]`.
pub const COMMUNITY_THEMES: &[CommunityTheme] = &[
    CommunityTheme {
        slug: "catppuccin",
        label: "Catppuccin",
        dark: [
            "#1E1E2E", "#181825", "#252639", "#313244", "#CDD6F4", "#BAC2DE", "#A6ADC8", "#585B70",
            "#6C7086", "#CBA6F7", "#1E1E2E",
        ],
        light: [
            "#EFF1F5", "#E6E9EF", "#FFFFFF", "#DCE0E8", "#4C4F69", "#5C5F77", "#6C6F85", "#9CA0B0",
            "#8C8FA1", "#8839EF", "#FFFFFF",
        ],
    },
    CommunityTheme {
        slug: "nord",
        label: "Nord",
        dark: [
            "#2E3440", "#242933", "#353C4A", "#3B4252", "#ECEFF4", "#E5E9F0", "#D8DEE9", "#4C566A",
            "#616E88", "#88C0D0", "#2E3440",
        ],
        light: [
            "#ECEFF4", "#E5E9F0", "#F8FAFC", "#D8DEE9", "#2E3440", "#3B4252", "#4C566A", "#C5CEDB",
            "#8C9AB0", "#5E81AC", "#FFFFFF",
        ],
    },
    CommunityTheme {
        slug: "ayu",
        label: "Ayu",
        dark: [
            "#0F1419", "#0B0E14", "#151A1F", "#1C2128", "#BFBDB6", "#ACB6BF", "#73808E", "#3D424D",
            "#565B66", "#E6B450", "#0F1419",
        ],
        light: [
            "#FCFCFC", "#F3F4F5", "#FFFFFF", "#EBEDEF", "#5C6166", "#6E7378", "#828C99", "#BCC1C7",
            "#9AA1AA", "#C96A00", "#FFFFFF",
        ],
    },
    CommunityTheme {
        slug: "rosepine",
        label: "Rosé Pine",
        dark: [
            "#191724", "#14121E", "#1F1D2E", "#26233A", "#E0DEF4", "#C4C2D8", "#908CAA", "#403D52",
            "#524F67", "#EBBCBA", "#191724",
        ],
        light: [
            "#FAF4ED", "#F2E9E1", "#FFFAF3", "#EBE1D7", "#575279", "#6E6A86", "#797593", "#CECACD",
            "#9893A5", "#B4637A", "#FFFFFF",
        ],
    },
    CommunityTheme {
        slug: "tokyonight",
        label: "Tokyo Night",
        dark: [
            "#1A1B26", "#16161E", "#1F2335", "#24283B", "#C0CAF5", "#A9B1D6", "#737AA2", "#3B4261",
            "#565F89", "#7AA2F7", "#1A1B26",
        ],
        light: [
            "#E1E2E7", "#D5D6DB", "#F0F1F5", "#EAEBED", "#3760BF", "#4C505E", "#6172B0", "#A8AECB",
            "#848CB5", "#2E7DE9", "#FFFFFF",
        ],
    },
    CommunityTheme {
        slug: "gruvbox",
        label: "Gruvbox",
        dark: [
            "#282828", "#1D2021", "#32302F", "#3C3836", "#EBDBB2", "#D5C4A1", "#A89984", "#504945",
            "#665C54", "#FE8019", "#1D2021",
        ],
        light: [
            "#FBF1C7", "#F2E5BC", "#FFF9DE", "#EBDBB2", "#3C3836", "#504945", "#665C54", "#BDAE93",
            "#928374", "#AF3A03", "#FBF1C7",
        ],
    },
    CommunityTheme {
        slug: "everforest",
        label: "Everforest",
        dark: [
            "#2D353B", "#232A2E", "#343F44", "#3D484D", "#D3C6AA", "#B8B09A", "#9DA9A0", "#4F585E",
            "#56635F", "#A7C080", "#232A2E",
        ],
        light: [
            "#FDF6E3", "#EFEBD4", "#FFFBEF", "#F4F0D9", "#5C6A72", "#6F7C82", "#829181", "#BDC3AF",
            "#939F91", "#5C7A00", "#FDF6E3",
        ],
    },
    CommunityTheme {
        slug: "kanagawa",
        label: "Kanagawa",
        dark: [
            "#1F1F28", "#16161D", "#252531", "#2A2A37", "#DCD7BA", "#C8C093", "#9CABCA", "#363646",
            "#54546D", "#7E9CD8", "#16161D",
        ],
        light: [
            "#F2ECBC", "#E5DDB0", "#F9F5D7", "#E7DBA0", "#545464", "#43436C", "#716E61", "#C9CBD1",
            "#8A8980", "#4D699B", "#F2ECBC",
        ],
    },
    CommunityTheme {
        slug: "dracula",
        label: "Dracula",
        dark: [
            "#282A36", "#21222C", "#2F3241", "#343746", "#F8F8F2", "#E2E2DC", "#ABB2C9", "#44475A",
            "#6272A4", "#BD93F9", "#282A36",
        ],
        light: [
            "#F8F8F2", "#EEEEF2", "#FFFFFF", "#E4E4EE", "#282A36", "#44475A", "#6272A4", "#CBCBE0",
            "#9898B8", "#6D28D9", "#FFFFFF",
        ],
    },
    CommunityTheme {
        slug: "solarized",
        label: "Solarized",
        dark: [
            "#002B36", "#001E26", "#04313C", "#073642", "#93A1A1", "#839496", "#657B83", "#0F4655",
            "#586E75", "#268BD2", "#002B36",
        ],
        light: [
            "#FDF6E3", "#EEE8D5", "#FFFDF5", "#E4DEC8", "#586E75", "#657B83", "#839496", "#C9C3AE",
            "#93A1A1", "#1D6FA5", "#FDF6E3",
        ],
    },
    CommunityTheme {
        slug: "github",
        label: "GitHub",
        dark: [
            "#0D1117", "#010409", "#151B23", "#1F2630", "#F0F6FC", "#C9D1D9", "#9198A1", "#30363D",
            "#484F58", "#4493F8", "#0D1117",
        ],
        light: [
            "#FFFFFF", "#F6F8FA", "#FFFFFF", "#EAECEF", "#1F2328", "#424A53", "#59636E", "#D0D7DE",
            "#8C959F", "#0969DA", "#FFFFFF",
        ],
    },
    CommunityTheme {
        slug: "onedark",
        label: "One Dark",
        dark: [
            "#282C34", "#21252B", "#2C313A", "#353B45", "#ABB2BF", "#9DA5B4", "#7F848E", "#3E4451",
            "#5C6370", "#61AFEF", "#21252B",
        ],
        light: [
            "#FAFAFA", "#F0F0F2", "#FFFFFF", "#EAEAEB", "#383A42", "#4F525E", "#696C77", "#C8C8CC",
            "#A0A1A7", "#4078F2", "#FFFFFF",
        ],
    },
];

pub fn community_theme_radios() -> String {
    let mut out = String::from(
        "<input class=\"state-input pal-radio\" type=\"radio\" name=\"pn-pal\" id=\"pal-default\" checked>",
    );
    for t in COMMUNITY_THEMES {
        out.push_str(&format!(
            "<input class=\"state-input pal-radio\" type=\"radio\" name=\"pn-pal\" id=\"pal-{}\">",
            t.slug
        ));
    }
    out.push('\n');
    out
}

fn community_theme_options_html() -> String {
    let mut out = String::new();
    for t in COMMUNITY_THEMES {
        out.push_str(&format!(
            "<label class=\"pal-opt\" for=\"pal-{0}\"><span class=\"pal-dot pal-dot--{0}\" aria-hidden=\"true\"></span><span>{1}</span></label>",
            t.slug, t.label
        ));
    }
    out
}

pub fn community_theme_popover() -> String {
    let opts = community_theme_options_html();
    format!(
        "<div id=\"pal-popover\" class=\"pal-popover\" popover=\"auto\" aria-label=\"Color theme\">\n\
<div class=\"pop-head\"><strong>Themes</strong><button type=\"button\" class=\"pop-close\" popovertarget=\"pal-popover\" popovertargetaction=\"hide\">Esc</button></div>\n\
<div class=\"pal-default-row\"><label class=\"pal-default-pill\" for=\"pal-default\">Default</label><span class=\"pal-meta\">Active: <strong class=\"pal-val\"></strong></span></div>\n\
<div class=\"pal-grid\" role=\"group\" aria-label=\"Community themes\">{opts}</div>\n\
</div>\n"
    )
}

pub fn community_theme_mobile_block() -> String {
    let opts = community_theme_options_html();
    format!(
        "<div class=\"mobile-ctrl-section\">\n\
<div class=\"mobile-ctrl-head\"><strong>Themes</strong></div>\n\
<div class=\"pal-default-row\"><label class=\"pal-default-pill\" for=\"pal-default\">Default</label><span class=\"pal-meta\">Active: <strong class=\"pal-val\"></strong></span></div>\n\
<div class=\"pal-grid\" role=\"group\" aria-label=\"Community themes\">{opts}</div>\n\
</div>\n"
    )
}

pub fn emit_community_themes_css() -> String {
    let mut out = String::from(
        ".pal-radio{position:absolute;width:1px;height:1px;opacity:0;pointer-events:none;}\n\
.mobile-nav{max-height:calc(100dvh - 88px);overflow-y:auto;}\n\
.mobile-nav :is(.pal-opt,.pal-default-pill){min-height:44px;}\n\
.pal-trigger{position:relative;display:inline-flex;align-items:center;justify-content:center;width:34px;height:34px;padding:0;border-radius:var(--pn-r-ctrl);border:1px solid var(--pn-border);background:var(--pn-panel);color:var(--pn-ink);cursor:pointer;flex-shrink:0;transition:background-color 140ms ease,color 140ms ease,border-color 140ms ease;}\n\
.pal-trigger:hover{color:var(--pn-ink);border-color:var(--pn-border-strong);background:var(--pn-elevated);transform:none;}\n\
.pal-trigger svg{width:16px;height:16px;display:block;}\n\
.pal-trigger-dot{position:absolute;top:5px;right:5px;width:5px;height:5px;border-radius:50%;background:var(--pn-accent);pointer-events:none;}\n\
@media (max-width:640px){.nav-actions .pal-trigger{display:none;}}\n\
@media (pointer:coarse) and (max-width:760px){.nav-actions .pal-trigger{display:none;}}\n\
@media (pointer:coarse){.pal-trigger{min-width:44px;min-height:44px;width:44px;height:44px;}.pal-opt,.pal-default-pill{min-height:44px;}}\n\
:root:has(#morph-f2:checked) .pal-trigger{border-radius:var(--pn-r-sm);transform:none;}\n\
:root:has(:is(#morph-f4,#morph-f5):checked) .pal-trigger{border-color:var(--pn-border-strong);color:var(--pn-ink);}\n\
:root:has(#morph-f0:checked) .pal-trigger-dot{border-radius:0;background:var(--pn-muted);}\n\
:root:has(#morph-f5:checked) .pal-trigger-dot{box-shadow:0 0 8px var(--pn-accent);}\n\
.pal-popover{position:fixed;inset:0;margin:auto;width:min(360px,calc(100vw - 24px));height:fit-content;max-height:calc(100dvh - 32px);overflow-y:auto;border-radius:var(--pn-r-md);border:1px solid var(--pn-border-strong);background:var(--pn-panel);color:var(--pn-ink);box-shadow:var(--pn-shadow-lg);}\n\
.pal-popover::backdrop{background:rgba(7,10,15,0.45);}\n\
:root:has(:is(#morph-f4,#morph-f5):checked) .pal-popover{background:var(--pn-elevated);}\n\
.pal-default-row{display:flex;align-items:center;justify-content:space-between;gap:0.5rem;margin-bottom:0.55rem;}\n\
.pal-default-pill{display:inline-flex;align-items:center;justify-content:center;min-height:30px;padding:0 0.75rem;border-radius:var(--pn-r-pill);border:1px solid var(--pn-border);background:var(--pn-band);font-family:var(--pn-font-mono);font-size:0.72rem;font-weight:700;color:var(--pn-muted);cursor:pointer;}\n\
.pal-default-pill:hover{color:var(--pn-ink);border-color:var(--pn-border-strong);}\n\
.pal-meta{font-family:var(--pn-font-mono);font-size:0.72rem;color:var(--pn-muted);}\n\
.pal-val{color:var(--pn-ink);}\n\
:root:has(#pal-default:checked) .pal-default-pill{background:var(--pn-accent);color:var(--pn-accent-ink);border-color:transparent;}\n\
:root:has(#pal-default:checked) .pal-val::after{content:\"Default\";}\n\
.pal-grid{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:0.38rem;}\n\
.pal-opt{display:flex;align-items:center;gap:0.45rem;min-height:34px;padding:0.25rem 0.65rem;border-radius:var(--pn-r-pill);border:1px solid var(--pn-border);background:var(--pn-band);color:var(--pn-prose);font-size:0.78rem;font-weight:600;cursor:pointer;}\n\
.pal-opt:hover{color:var(--pn-ink);border-color:var(--pn-border-strong);}\n\
.pal-dot{width:10px;height:10px;flex-shrink:0;border-radius:50%;border:1px solid var(--pn-border-strong);}\n",
    );
    let mut sys_light = String::new();
    for t in COMMUNITY_THEMES {
        let [
            bg,
            band,
            panel,
            elev,
            ink,
            prose,
            muted,
            border,
            border_s,
            accent,
            accent_ink,
        ] = t.dark;
        out.push_str(&format!(
            ":root:has(#pal-{0}:checked) .pal-val::after{{content:\"{1}\";}}\n\
:root:has(#pal-{0}:checked) .pal-opt[for=\"pal-{0}\"]{{background:var(--pn-accent);color:var(--pn-accent-ink);border-color:transparent;}}\n\
.pal-dot--{0}{{background:linear-gradient(135deg,{bg} 50%,{accent} 50%);}}\n\
:root:has(#pal-{0}:checked){{color-scheme:dark;--pn-bg:{bg};--pn-band:{band};--pn-panel:{panel};--pn-elevated:{elev};--pn-overlay:{elev};--pn-ink:{ink};--pn-prose:{prose};--pn-muted:{muted};--pn-border:{border};--pn-border-strong:{border_s};--pn-accent:{accent};--pn-accent-hi:{accent};--pn-accent-ink:{accent_ink};--pn-focus:{accent};}}\n",
            t.slug, t.label
        ));
        let [
            lbg,
            lband,
            lpanel,
            lelev,
            link,
            lprose,
            lmuted,
            lborder,
            lborder_s,
            laccent,
            laccent_ink,
        ] = t.light;
        out.push_str(&format!(
            ":root:has(#pal-{0}:checked):has(#theme-light:checked){{color-scheme:light;--pn-bg:{lbg};--pn-band:{lband};--pn-panel:{lpanel};--pn-elevated:{lelev};--pn-overlay:{lelev};--pn-ink:{link};--pn-prose:{lprose};--pn-muted:{lmuted};--pn-border:{lborder};--pn-border-strong:{lborder_s};--pn-accent:{laccent};--pn-accent-hi:{laccent};--pn-accent-ink:{laccent_ink};--pn-focus:{laccent};}}\n",
            t.slug
        ));
        sys_light.push_str(&format!(
            ":root:has(#pal-{0}:checked):has(#theme-auto:checked),:root:has(#pal-{0}:checked):not(:has(#theme-dark:checked)):not(:has(#theme-light:checked)){{color-scheme:light;--pn-bg:{lbg};--pn-band:{lband};--pn-panel:{lpanel};--pn-elevated:{lelev};--pn-overlay:{lelev};--pn-ink:{link};--pn-prose:{lprose};--pn-muted:{lmuted};--pn-border:{lborder};--pn-border-strong:{lborder_s};--pn-accent:{laccent};--pn-accent-hi:{laccent};--pn-accent-ink:{laccent_ink};--pn-focus:{laccent};}}\n",
            t.slug
        ));
    }
    out.push_str("@media (prefers-color-scheme:light){\n");
    out.push_str(&sys_light);
    out.push_str("}\n");
    out.push_str(
        ":root:has([name=\"pn-pal\"]:checked:not(#pal-default)){--pn-accent-soft:color-mix(in srgb,var(--pn-accent) 15%,transparent);--pn-accent-glow:color-mix(in srgb,var(--pn-accent) 36%,transparent);--pn-header-bg:color-mix(in srgb,var(--pn-bg) 82%,transparent);--pn-cta-bg:var(--pn-accent);--pn-cta-ink:var(--pn-accent-ink);--pn-cta-hover:var(--pn-accent-hi);--pn-link:var(--pn-accent-hi);--pn-link-hover:var(--pn-ink);}\n\
:root:has([name=\"pn-pal\"]:checked:not(#pal-default)):has(#cvd-safe:checked){--pn-ok:#009E73;--pn-ok-soft:color-mix(in srgb,#009E73 14%,transparent);--pn-warn:#E69F00;--pn-warn-soft:color-mix(in srgb,#E69F00 14%,transparent);--pn-danger:#D55E00;--pn-danger-soft:color-mix(in srgb,#D55E00 14%,transparent);--pn-info:#56B4E9;--pn-info-soft:color-mix(in srgb,#56B4E9 14%,transparent);--pn-accent:#E69F00;--pn-accent-hi:#F0C44A;--pn-accent-ink:#0B0D12;}\n\
:root:has([name=\"pn-pal\"]:checked:not(#pal-default)):has(#theme-light:checked):has(#cvd-safe:checked){--pn-ok:#007253;--pn-ok-soft:color-mix(in srgb,#007253 14%,transparent);--pn-warn:#946200;--pn-warn-soft:color-mix(in srgb,#946200 14%,transparent);--pn-danger:#B34400;--pn-danger-soft:color-mix(in srgb,#B34400 14%,transparent);--pn-info:#00669E;--pn-info-soft:color-mix(in srgb,#00669E 14%,transparent);--pn-accent:#946200;--pn-accent-hi:#734C00;--pn-accent-ink:#FFFFFF;}\n\
@media (prefers-color-scheme:light){:root:has([name=\"pn-pal\"]:checked:not(#pal-default)):has(#theme-auto:checked):has(#cvd-safe:checked),:root:has([name=\"pn-pal\"]:checked:not(#pal-default)):not(:has(#theme-dark:checked)):not(:has(#theme-light:checked)):has(#cvd-safe:checked){--pn-ok:#007253;--pn-ok-soft:color-mix(in srgb,#007253 14%,transparent);--pn-warn:#946200;--pn-warn-soft:color-mix(in srgb,#946200 14%,transparent);--pn-danger:#B34400;--pn-danger-soft:color-mix(in srgb,#B34400 14%,transparent);--pn-info:#00669E;--pn-info-soft:color-mix(in srgb,#00669E 14%,transparent);--pn-accent:#946200;--pn-accent-hi:#734C00;--pn-accent-ink:#FFFFFF;}}\n",
    );
    out
}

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
    css.push_str(ARCADE_CSS);
    css.push('\n');
    css.push_str(&emit_prangri_token_css(themes));
    let minified_site_css = strip_css_comments_and_blank_lines(&css);
    write_hashed_css_asset(&assets_dir, "site", minified_site_css.as_bytes())?;
    let themes_css = emit_community_themes_css();
    write_hashed_css_asset(&assets_dir, "themes", themes_css.as_bytes())?;
    write_hashed_css_asset(&assets_dir, "nx", NX_CSS.as_bytes())?;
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
    fn strip_css_comments_preserves_quoted_strings_and_drops_blank_lines() {
        let input = "\
/* top comment */\n\
\n\
.a { /* inline */ content: \"/* keep */\"; }\n\
.b { content: 'escaped \\' /* keep */'; }\n\
.c { content: \"escaped \\\" /* keep */\"; }\n\
/* multi\nline\ncomment */\n\
   \n\
.d { color: red; }\n\
";
        let out = strip_css_comments_and_blank_lines(input);
        assert!(!out.contains("top comment"));
        assert!(!out.contains("inline"));
        assert!(!out.contains("multi"));
        assert!(out.contains("content: \"/* keep */\";"));
        assert!(out.contains("content: 'escaped \\' /* keep */';"));
        assert!(out.contains("content: \"escaped \\\" /* keep */\";"));
        assert!(out.contains(".d { color: red; }"));
        assert!(out.lines().all(|l| !l.trim().is_empty()));

        let adjacent = "a/*x*/b";
        assert_eq!(strip_css_comments_and_blank_lines(adjacent), "a b\n");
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
        assert!(!out.join("assets/site.css").exists());
        assert!(!out.join("assets/themes.css").exists());
        assert!(!out.join("assets/nx.css").exists());
        let mut site_files = Vec::new();
        let mut themes_files = Vec::new();
        let mut nx_files = Vec::new();
        if let Ok(entries) = fs::read_dir(out.join("assets")) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if name.starts_with("site.") && name.ends_with(".css") {
                    site_files.push(entry.path());
                } else if name.starts_with("themes.") && name.ends_with(".css") {
                    themes_files.push(entry.path());
                } else if name.starts_with("nx.") && name.ends_with(".css") {
                    nx_files.push(entry.path());
                }
            }
        }
        assert_eq!(site_files.len(), 1);
        assert_eq!(themes_files.len(), 1);
        assert_eq!(nx_files.len(), 1);
        assert_eq!(
            fs::read(&nx_files[0]).ok().as_deref(),
            Some(NX_CSS.as_bytes())
        );
        let css_path = &site_files[0];
        assert!(css_path.is_file());
        assert!(read_regular_capped(css_path, 4).is_err());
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
        let mut css = String::new();
        css.push_str(SITE_CSS);
        css.push('\n');
        css.push_str(ARCADE_CSS);
        css.push('\n');
        css.push_str(&emit_prangri_token_css(&BTreeMap::new()));
        let expected_hash =
            crate::core::edge::sha256_hex12(strip_css_comments_and_blank_lines(&css).as_bytes());
        let _ = symlink(&outside, assets.join(format!("site.{expected_hash}.css")));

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
