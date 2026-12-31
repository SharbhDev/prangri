use pn_site::build_site;
use pn_site::core::mermaid::{compile_mermaid_layout, rects_overlap};
use pn_site::core::png::PNG_SIGNATURE;
use pn_site::prangri::cli::{BuildOptions, SiteTarget};
use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_out(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    std::env::temp_dir().join(format!("pn-site-it-{label}-{}-{nanos}", std::process::id()))
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .to_path_buf()
}

fn find_hashed_css(out: &Path, stem: &str) -> Result<PathBuf, Box<dyn Error>> {
    let prefix = format!("{stem}.");
    let mut matches = Vec::new();
    for entry in fs::read_dir(out.join("assets"))? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with(&prefix) && name.ends_with(".css") {
            matches.push(entry.path());
        }
    }
    if matches.len() != 1 {
        return Err(format!(
            "expected exactly 1 hashed assets/{stem}.<sha12>.css, found {}",
            matches.len()
        )
        .into());
    }
    Ok(matches.remove(0))
}

fn collect_all_files(
    root: &Path,
    dir: &Path,
    out: &mut BTreeMap<String, Vec<u8>>,
) -> Result<(), Box<dyn Error>> {
    let mut entries: Vec<_> = fs::read_dir(dir)?.filter_map(Result::ok).collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            collect_all_files(root, &path, out)?;
        } else if path.is_file() {
            let rel = path
                .strip_prefix(root)?
                .to_string_lossy()
                .replace('\\', "/");
            out.insert(rel, fs::read(&path)?);
        }
    }
    Ok(())
}

#[test]
fn build_emits_routes_proof_pngs_and_passes_gates() -> Result<(), Box<dyn Error>> {
    let out = temp_out("full");
    let opts = BuildOptions {
        repo: repo_root(),
        out: out.clone(),
        origin: "https://prangri.dev".to_owned(),
        base_path: "/".to_owned(),
        arcade_dir: None,
        island_dir: None,
        flagship_dir: None,
        fonts_dir: None,
        target: SiteTarget::Website,
    };
    let manifest = build_site(&opts)?;
    assert_eq!(manifest.js_file_count, 0);
    assert_eq!(manifest.wasm_file_count, 0);
    assert!(!out.join("assets/prefs.js").exists());
    assert_eq!(manifest.broken_link_count, 0);
    assert!(manifest.route_count >= 16);
    assert!(!out.join("assets/site.css").exists());
    assert!(!out.join("assets/studio.css").exists());
    assert!(!out.join("assets/interactive.css").exists());
    assert!(!out.join("assets/nx.css").exists());
    let site_css_path = find_hashed_css(&out, "site")?;
    let studio_css_path = find_hashed_css(&out, "studio")?;
    let interactive_css_path = find_hashed_css(&out, "interactive")?;
    let nx_css_path = find_hashed_css(&out, "nx")?;
    let site_css_name = site_css_path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("missing site css filename")?;
    let studio_css_name = studio_css_path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("missing studio css filename")?;
    let interactive_css_name = interactive_css_path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("missing interactive css filename")?;
    let nx_css_name = nx_css_path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("missing nx css filename")?;
    assert_eq!(
        fs::read(&nx_css_path)?,
        pn_site::prangri::theme::NX_CSS.as_bytes(),
        "assets/nx.<sha12>.css must be emitted verbatim without comment stripping"
    );
    let site_css = fs::read_to_string(&site_css_path)?;
    assert!(
        !site_css.contains("nx-step-enter"),
        "assets/site.<sha12>.css must not inline nx.css rules"
    );
    assert!(
        !site_css.contains("Sharbh Mono Nerd Font"),
        "assets/site.<sha12>.css must be zero-serif system typography"
    );
    assert!(
        site_css.contains("grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr)"),
        "assets/site.<sha12>.css missing 3-track desktop header grid tracks"
    );

    for rel in [
        "index.html",
        "proofs/index.html",
        "crates/index.html",
        "components/index.html",
        "docs/index.html",
        "docs/design/renderer/index.html",
        "docs/design/prangri/index.html",
        "docs/design/architecture/index.html",
        "docs/design/roadmap/index.html",
        "docs/design/gtm/index.html",
        "docs/design/gui/index.html",
        "docs/design/portal/index.html",
        "docs/design/landscape/index.html",
        "docs/specs/sbc/index.html",
        "docs/specs/abi/index.html",
        "docs/specs/seam/index.html",
        "docs/specs/web/index.html",
        "docs/guides/deferred/index.html",
        "docs/adr/0001-toolkit/index.html",
        "docs/adr/0003-shulni-exclusive/index.html",
        "docs/adr/0004-shulni-evolution/index.html",
        "docs/adr/0005-namespace-and-governance/index.html",
        "docs/principles/index.html",
        "docs/features/index.html",
        "docs/brand/index.html",
        "docs/dossiers/index.html",
        "docs/dossiers/gpui/index.html",
        "docs/dossiers/slint/index.html",
        "docs/research/index.html",
        "docs/research/protocol/index.html",
        "docs/research/synthesis/index.html",
        "docs/research/rendering/index.html",
        "docs/learn/index.html",
        "docs/learn/developer/index.html",
        "docs/plan/index.html",
        "brand/index.html",
        "glossary/index.html",
        "404.html",
        "_headers",
        "_redirects",
        "sitemap.xml",
        "robots.txt",
        "llms.txt",
        "llms-full.txt",
        "rss.xml",
        "build-manifest.json",
    ] {
        assert!(out.join(rel).is_file(), "missing expected output {rel}");
    }

    // Root homepage emits dark and light theme-color meta tags.
    let headers = fs::read_to_string(out.join("_headers"))?;
    assert!(!headers.contains("https://sharbh.dev"));
    assert!(headers.contains("img-src 'self'"));
    assert!(headers.contains("media-src 'none'"));
    assert!(headers.contains("bluetooth=()"));
    assert!(!out.join("investors/index.html").exists());
    let redirects = fs::read_to_string(out.join("_redirects"))?;
    assert!(redirects.contains("/investors https://tantrh.com/investors/ 301"));
    assert!(redirects.contains("/investors/* https://tantrh.com/investors/ 301"));
    let home_html = fs::read_to_string(out.join("index.html"))?;
    assert!(
        home_html.contains(&format!("href=\"/assets/{site_css_name}\"")),
        "index.html missing immutable {site_css_name} link"
    );
    assert!(
        !home_html.contains("themes."),
        "index.html must not link themes.<sha12>.css"
    );
    assert!(
        !home_html.contains(studio_css_name),
        "index.html must not load studio.<sha12>.css"
    );
    assert!(
        !home_html.contains(interactive_css_name),
        "index.html must not load interactive.<sha12>.css"
    );
    assert!(
        home_html.contains(&format!("href=\"/assets/{nx_css_name}\"")),
        "index.html missing immutable {nx_css_name} link"
    );
    let site_link_pos = home_html
        .find(&format!(
            "<link rel=\"stylesheet\" href=\"/assets/{site_css_name}\">"
        ))
        .ok_or("missing site stylesheet link")?;
    let nx_link_pos = home_html
        .find(&format!(
            "<link rel=\"stylesheet\" href=\"/assets/{nx_css_name}\">"
        ))
        .ok_or("missing nx stylesheet link")?;
    assert!(
        site_link_pos < nx_link_pos,
        "nx.<sha12>.css must be linked immediately after site.<sha12>.css"
    );
    assert!(!home_html.contains(".css?v="));
    let manifest_text = fs::read_to_string(out.join("build-manifest.json"))?;
    assert!(manifest_text.contains("\"schema_version\": 2"));
    assert!(manifest_text.contains("\"design_system_version\": \"editorial-v3\""));
    assert!(manifest_text.contains("\"webfont_mode\": \"editorial-system\""));
    let expected_nx_sha =
        pn_site::core::edge::sha256_hex(pn_site::prangri::theme::NX_CSS.as_bytes());
    assert_eq!(
        expected_nx_sha,
        pn_site::core::verify::EXPECTED_NX_CSS_SHA256
    );
    assert_eq!(nx_css_name, format!("nx.{}.css", &expected_nx_sha[..12]));
    assert!(manifest_text.contains(&format!("\"nx_css_sha256\": \"{expected_nx_sha}\"")));
    assert!(manifest_text.contains("\"tier1_js_bytes\": 0"));
    assert!(manifest_text.contains(&format!("\"path\": \"assets/{interactive_css_name}\"")));
    assert!(manifest_text.contains(&format!("\"path\": \"assets/{nx_css_name}\"")));
    assert!(manifest_text.contains(&format!("\"path\": \"assets/{site_css_name}\"")));
    assert!(manifest_text.contains(&format!("\"path\": \"assets/{studio_css_name}\"")));
    let int_pos = manifest_text
        .find(&format!("\"path\": \"assets/{interactive_css_name}\""))
        .ok_or("missing interactive css in manifest")?;
    let nx_pos = manifest_text
        .find(&format!("\"path\": \"assets/{nx_css_name}\""))
        .ok_or("missing nx css in manifest")?;
    let site_pos = manifest_text
        .find(&format!("\"path\": \"assets/{site_css_name}\""))
        .ok_or("missing site css in manifest")?;
    let studio_pos = manifest_text
        .find(&format!("\"path\": \"assets/{studio_css_name}\""))
        .ok_or("missing studio css in manifest")?;
    assert!(
        int_pos < nx_pos && nx_pos < site_pos && site_pos < studio_pos,
        "css_assets must be sorted lexicographically by path"
    );
    assert!(
        home_html.contains(
            "<meta name=\"theme-color\" media=\"(prefers-color-scheme: dark)\" content=\"#0A0B0D\">"
        ),
        "index.html missing dark theme-color meta tag"
    );
    assert!(
        home_html.contains(
            "<meta name=\"theme-color\" media=\"(prefers-color-scheme: light)\" content=\"#FFFFFF\">"
        ),
        "index.html missing light theme-color meta tag"
    );

    // Superseded design/gui.md carries noindex and banner.
    let gui_html = fs::read_to_string(out.join("docs/design/gui/index.html"))?;
    assert!(gui_html.contains("content=\"noindex, follow\""));
    assert!(gui_html.contains("Superseded Document"));

    // All 8 dogfooded proof PNGs exist and have valid PNG signatures.
    for png in [
        "sbc-w2-c8-dark.png",
        "sbc-w2-c8-cvd.png",
        "sbc-w2-c8-light.png",
        "sbc-w2-rgb565-dark.png",
        "workbench-rgba-dark.png",
        "workbench-rgba-overlay.png",
        "pn-diff-swatch-dark-cvd.png",
        "pn-diff-heatmap-cvd.png",
        "proof-fidelity-f2.png",
        "proof-fidelity-f3.png",
        "proof-fidelity-f4.png",
    ] {
        let bytes = fs::read(out.join("assets/proofs").join(png))?;
        assert!(
            bytes.starts_with(PNG_SIGNATURE),
            "invalid PNG signature for {png}"
        );
        assert!(bytes.len() > 200, "unexpectedly tiny PNG {png}");
        assert!(
            bytes.len() <= 102_400,
            "PNG {png} exceeds 102,400 B budget: {}",
            bytes.len()
        );
    }

    // Proofs page reflects dynamic gate ledger count with no stale 12-Gate heading.
    let expected_gates = pn_shell::run_all_gates().gates.len();
    assert!(
        expected_gates >= 22,
        "expected >= 22 gates, got {expected_gates}"
    );
    let proofs_html = fs::read_to_string(out.join("proofs/index.html"))?;
    let expected_heading = format!("Live {expected_gates}-Gate Ledger");
    assert!(
        proofs_html.contains(&expected_heading),
        "proofs heading missing '{expected_heading}'"
    );
    assert!(!proofs_html.contains("Live 12-Gate Ledger"));

    // Brand archive directories must never leak.
    assert!(!out.join("assets/brand/drafts").exists());
    assert!(!out.join("assets/brand/social").exists());

    // Email protection markers wrap author emails in rendered design docs.
    let renderer_html = fs::read_to_string(out.join("docs/design/renderer/index.html"))?;
    assert!(renderer_html.contains("<!--email_off-->"));
    assert!(renderer_html.contains("mmd-svg"));

    // Sitemap excludes noindex superseded archive and redirected /investors/.
    let sitemap = fs::read_to_string(out.join("sitemap.xml"))?;
    assert!(!sitemap.contains("/docs/design/gui/"));
    assert!(!sitemap.contains("/investors/"));

    // Bidirectional Trinity cross-links on homepage and llms.txt.
    let index_html = fs::read_to_string(out.join("index.html"))?;
    assert!(
        !index_html.contains("</tr>\\") && !index_html.contains("</a>\\"),
        "index.html contains stray template backslash"
    );
    assert!(
        index_html.contains("/play/"),
        "index.html missing /play/ link"
    );
    assert!(
        index_html.contains("/brand/"),
        "index.html missing /brand/ link"
    );
    assert!(
        index_html.contains("print/mark-dark.svg") && index_html.contains("print/mark-light.svg"),
        "index.html missing paired transparent print marks"
    );
    let play_hub_html = fs::read_to_string(out.join("play/index.html"))?;
    for kw in ["3D runway", "focus ring", "clutch parry", "shader dither"] {
        assert!(play_hub_html.contains(kw), "play/index.html missing '{kw}'");
    }
    assert!(
        pn_site::core::verify::verify_tier1_no_executable_scripts(
            std::path::Path::new("play/index.html"),
            &play_hub_html
        )
        .is_ok()
    );
    for slug in ["capsule", "tile", "contrast", "seam", "text", "input"] {
        assert!(
            play_hub_html.contains(&format!("/play/{slug}/")),
            "play/index.html missing /play/{slug}/"
        );
    }
    let cap_slim_html = fs::read_to_string(out.join("play/capsule/index.html"))?;
    for url in [
        "https://sharbh.dev/learn/play/",
        "https://shulni.dev/learn/",
        "https://mandrh.dev/play/",
    ] {
        assert!(
            cap_slim_html.contains(url),
            "play/capsule/index.html missing sibling arcade link {url}"
        );
    }
    let llms_txt = fs::read_to_string(out.join("llms.txt"))?;
    assert!(index_html.contains("Tantrh"));
    assert!(!index_html.contains("Sharbh Trinity"));
    assert!(
        !index_html.to_ascii_lowercase().contains("trika"),
        "index.html still contains Trika"
    );
    for needle in [
        "ed-hero",
        "ed-frame",
        "workbench-rgba-overlay.png",
        "ed-topo-svg",
        "appearance-popover",
        "id=\"morph-auto\" checked",
        "class=\"ed-stage\"",
    ] {
        assert!(index_html.contains(needle), "index.html missing {needle}");
    }
    for banned in [
        "home-brand-showcase",
        "foundry-hero.jpg",
        "lockup-dark.svg",
        "lockup-light.svg",
    ] {
        assert!(
            !index_html.contains(banned),
            "index.html must not contain {banned}"
        );
    }
    let brand_html = fs::read_to_string(out.join("brand/index.html"))?;
    assert!(brand_html.contains("Tantrh"));
    assert!(!brand_html.contains("Sharbh Trinity"));
    assert!(
        !brand_html.to_ascii_lowercase().contains("trika"),
        "brand/index.html still contains Trika"
    );
    for needle in [
        "Typography &amp; Sharbh Nerd Font Suite",
        "Sharbh Nerd Font",
        "Sharbh Mono Nerd Font",
        "Sharbh Symbols Nerd Font",
        "--pn-font-sans",
        "--pn-font-mono",
        "https://sharbh.dev/fonts/",
    ] {
        assert!(
            brand_html.contains(needle),
            "brand/index.html missing typography reference '{needle}'"
        );
    }
    let glossary_html = fs::read_to_string(out.join("glossary/index.html"))?;
    assert!(glossary_html.contains("Tantrh"));
    assert!(!glossary_html.contains("Sharbh Trinity"));
    assert!(
        !glossary_html.to_ascii_lowercase().contains("trika"),
        "glossary/index.html still contains Trika"
    );
    assert!(llms_txt.contains("## Tantrh"));
    assert!(!llms_txt.contains("Sharbh Trika"));
    assert!(!llms_txt.contains("Sharbh Trinity"));
    let llms_trika_lines: Vec<&str> = llms_txt
        .lines()
        .filter(|line| line.to_ascii_lowercase().contains("trika"))
        .collect();
    assert!(
        llms_trika_lines
            .iter()
            .all(|line| line.contains("/docs/adr/")),
        "llms.txt contains non-ADR Trika lines: {llms_trika_lines:?}"
    );
    for url in ["https://sharbh.dev/", "https://shulni.dev/"] {
        assert!(index_html.contains(url), "index.html missing {url}");
        assert!(llms_txt.contains(url), "llms.txt missing {url}");
    }
    assert!(index_html.contains("https://tantrh.com/investors/"));
    assert!(!index_html.contains("https://sharbh.dev/investors/"));
    assert!(llms_txt.contains("https://tantrh.com/investors/"));
    assert!(!llms_txt.contains("prangri.dev/investors"));
    assert!(!index_html.contains("<video"));
    assert!(!index_html.contains("srx scan --path ."));
    assert!(!index_html.contains("srx wrap --dry-run -- claude"));
    assert!(!index_html.contains("srx demo"));
    let brand_html = fs::read_to_string(out.join("brand/index.html"))?;
    assert!(brand_html.contains("gallery-card--full"));
    assert!(brand_html.contains("Emblems &amp; Marks"));
    let site_css = fs::read_to_string(find_hashed_css(&out, "site")?)?;
    assert!(site_css.contains(".proof-card"));
    assert!(site_css.contains("td:first-child code"));

    let components_html = fs::read_to_string(out.join("components/index.html"))?;
    assert!(components_html.contains("Prangri Component Gallery"));
    assert!(components_html.contains("interactive."));
    assert!(components_html.contains("primitives.context"));
    assert!(!components_html.contains("<script"));
    assert!(!components_html.contains("style="));
    assert!(!home_html.contains("interactive."));
    let llms_txt = fs::read_to_string(out.join("llms.txt"))?;
    assert!(llms_txt.contains("https://prangri.dev/components/"));
    let sitemap_xml = fs::read_to_string(out.join("sitemap.xml"))?;
    assert!(sitemap_xml.contains("https://prangri.dev/components/"));
    let showcase_html = fs::read_to_string(out.join("showcase/index.html"))?;
    assert!(showcase_html.contains("Component Gallery"));

    let _ = fs::remove_dir_all(&out);
    Ok(())
}

#[test]
fn build_is_bit_for_bit_deterministic() -> Result<(), Box<dyn Error>> {
    let out_a = temp_out("det-a");
    let out_b = temp_out("det-b");
    let repo = repo_root();

    build_site(&BuildOptions {
        repo: repo.clone(),
        out: out_a.clone(),
        origin: "https://prangri.dev".to_owned(),
        base_path: "/".to_owned(),
        arcade_dir: None,
        island_dir: None,
        flagship_dir: None,
        fonts_dir: None,
        target: SiteTarget::Website,
    })?;
    build_site(&BuildOptions {
        repo,
        out: out_b.clone(),
        origin: "https://prangri.dev".to_owned(),
        base_path: "/".to_owned(),
        arcade_dir: None,
        island_dir: None,
        flagship_dir: None,
        fonts_dir: None,
        target: SiteTarget::Website,
    })?;

    let mut files_a = BTreeMap::new();
    let mut files_b = BTreeMap::new();
    collect_all_files(&out_a, &out_a, &mut files_a)?;
    collect_all_files(&out_b, &out_b, &mut files_b)?;

    assert_eq!(files_a.len(), files_b.len());
    for (rel, bytes_a) in &files_a {
        let bytes_b = files_b
            .get(rel)
            .ok_or_else(|| format!("missing {rel} in build B"))?;
        assert_eq!(bytes_a, bytes_b, "non-deterministic output in {rel}");
    }

    let _ = fs::remove_dir_all(&out_a);
    let _ = fs::remove_dir_all(&out_b);
    Ok(())
}

#[test]
fn origin_override_removes_default_hostname() -> Result<(), Box<dyn Error>> {
    let out = temp_out("origin");
    build_site(&BuildOptions {
        repo: repo_root(),
        out: out.clone(),
        origin: "https://prangri.example".to_owned(),
        base_path: "/".to_owned(),
        arcade_dir: None,
        island_dir: None,
        flagship_dir: None,
        fonts_dir: None,
        target: SiteTarget::Website,
    })?;

    let index = fs::read_to_string(out.join("index.html"))?;
    let sitemap = fs::read_to_string(out.join("sitemap.xml"))?;
    let robots = fs::read_to_string(out.join("robots.txt"))?;
    assert!(index.contains("https://prangri.example/"));
    assert!(sitemap.contains("https://prangri.example/"));
    assert!(robots.contains("https://prangri.example/sitemap.xml"));
    // Canonical, OG, sitemap, and robots must follow --origin.
    assert!(!sitemap.contains("prangri.dev"));
    assert!(!robots.contains("prangri.dev"));

    let _ = fs::remove_dir_all(&out);
    Ok(())
}

#[test]
fn mermaid_compiler_handles_flowcharts_without_overlap() -> Result<(), Box<dyn Error>> {
    let sample = "flowchart TD\nA[\"srx-kit\"] --> B[\"pn-seam\"]\nB --> C[\"pn-sbc\"]\nB --> D[\"pn-render\"]\n";
    let (rects, svg) = compile_mermaid_layout(sample).ok_or("mermaid compile returned None")?;
    assert_eq!(rects.len(), 4);
    assert!(svg.contains("<svg class=\"mmd-svg\""));
    for i in 0..rects.len() {
        for j in (i + 1)..rects.len() {
            assert!(
                !rects_overlap(rects[i], rects[j]),
                "nodes {i} and {j} overlap"
            );
        }
    }
    Ok(())
}

include!("integration/airlock.rs");

include!("integration/studio.rs");
