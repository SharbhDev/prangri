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
    assert!(!out.join("assets/nx.css").exists());
    assert!(!out.join("assets/studio.css").exists());
    assert!(!out.join("assets/interactive.css").exists());
    let mut site_files = Vec::new();
    let mut studio_files = Vec::new();
    let mut interactive_files = Vec::new();
    let mut themes_files = Vec::new();
    let mut nx_files = Vec::new();
    if let Ok(entries) = fs::read_dir(out.join("assets")) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with("site.") && name.ends_with(".css") {
                site_files.push(entry.path());
            } else if name.starts_with("studio.") && name.ends_with(".css") {
                studio_files.push(entry.path());
            } else if name.starts_with("interactive.") && name.ends_with(".css") {
                interactive_files.push(entry.path());
            } else if name.starts_with("themes.") && name.ends_with(".css") {
                themes_files.push(entry.path());
            } else if name.starts_with("nx.") && name.ends_with(".css") {
                nx_files.push(entry.path());
            }
        }
    }
    assert_eq!(site_files.len(), 1);
    assert_eq!(studio_files.len(), 1);
    assert_eq!(interactive_files.len(), 1);
    assert_eq!(themes_files.len(), 0);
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
