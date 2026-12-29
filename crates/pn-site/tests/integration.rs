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
    assert!(!out.join("assets/themes.css").exists());
    assert!(!out.join("assets/nx.css").exists());
    let site_css_path = find_hashed_css(&out, "site")?;
    let themes_css_path = find_hashed_css(&out, "themes")?;
    let nx_css_path = find_hashed_css(&out, "nx")?;
    let site_css_name = site_css_path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("missing site css filename")?;
    let themes_css_name = themes_css_path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("missing themes css filename")?;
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
        site_css.contains(".brand-link .nav-pill-hide"),
        "assets/site.<sha12>.css missing high-specificity .brand-link .nav-pill-hide rule"
    );
    assert!(
        site_css.contains("grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr)"),
        "assets/site.<sha12>.css missing 3-track desktop header grid tracks"
    );

    for rel in [
        "index.html",
        "proofs/index.html",
        "crates/index.html",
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
        home_html.contains(&format!("href=\"/assets/{themes_css_name}\"")),
        "index.html missing immutable {themes_css_name} link"
    );
    assert!(
        home_html.contains(&format!("href=\"/assets/{nx_css_name}\"")),
        "index.html missing immutable {nx_css_name} link"
    );
    let themes_link_pos = home_html
        .find(&format!(
            "<link rel=\"stylesheet\" href=\"/assets/{themes_css_name}\">"
        ))
        .ok_or("missing themes stylesheet link")?;
    let nx_link_pos = home_html
        .find(&format!(
            "<link rel=\"stylesheet\" href=\"/assets/{nx_css_name}\">"
        ))
        .ok_or("missing nx stylesheet link")?;
    assert!(
        themes_link_pos < nx_link_pos,
        "nx.<sha12>.css must be linked immediately after themes.<sha12>.css"
    );
    assert!(!home_html.contains(".css?v="));
    let manifest_text = fs::read_to_string(out.join("build-manifest.json"))?;
    assert!(manifest_text.contains("\"schema_version\": 2"));
    let expected_nx_sha =
        pn_site::core::edge::sha256_hex(pn_site::prangri::theme::NX_CSS.as_bytes());
    assert_eq!(
        expected_nx_sha,
        pn_site::core::verify::EXPECTED_NX_CSS_SHA256
    );
    assert_eq!(nx_css_name, format!("nx.{}.css", &expected_nx_sha[..12]));
    assert!(manifest_text.contains(&format!("\"nx_css_sha256\": \"{expected_nx_sha}\"")));
    assert!(manifest_text.contains("\"tier1_js_bytes\": 0"));
    assert!(manifest_text.contains(&format!("\"path\": \"assets/{nx_css_name}\"")));
    assert!(manifest_text.contains(&format!("\"path\": \"assets/{site_css_name}\"")));
    assert!(manifest_text.contains(&format!("\"path\": \"assets/{themes_css_name}\"")));
    let nx_pos = manifest_text
        .find(&format!("\"path\": \"assets/{nx_css_name}\""))
        .ok_or("missing nx css in manifest")?;
    let site_pos = manifest_text
        .find(&format!("\"path\": \"assets/{site_css_name}\""))
        .ok_or("missing site css in manifest")?;
    let themes_pos = manifest_text
        .find(&format!("\"path\": \"assets/{themes_css_name}\""))
        .ok_or("missing themes css in manifest")?;
    assert!(
        nx_pos < site_pos && site_pos < themes_pos,
        "css_assets must be sorted lexicographically by path"
    );
    assert!(
        home_html.contains(
            "<meta name=\"theme-color\" media=\"(prefers-color-scheme: dark)\" content=\"#051925\">"
        ),
        "index.html missing dark theme-color meta tag"
    );
    assert!(
        home_html.contains(
            "<meta name=\"theme-color\" media=\"(prefers-color-scheme: light)\" content=\"#F7F9FC\">"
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
        index_html.contains("/brand/#lockups"),
        "index.html missing /brand/#lockups link"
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
        "home-brand-showcase",
        "foundry-hero.jpg",
        "lockup-dark.svg",
        "lockup-light.svg",
    ] {
        assert!(index_html.contains(needle), "index.html missing {needle}");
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

#[test]
fn arcade_airlock_pins_sri_and_blocks_tampering() -> Result<(), Box<dyn Error>> {
    use pn_site::core::verify::verify_site_with_arcade;

    let repo = repo_root();
    let stage = temp_out("arcade-stage");
    fs::create_dir_all(&stage)?;
    fs::write(stage.join("pn_arcade.wasm"), b"\x00asm\x01\x00\x00\x00")?;
    fs::write(stage.join("boot.js"), b"console.log('ok');\n")?;

    let web_out = temp_out("arcade-web");
    let manifest = build_site(&BuildOptions {
        repo: repo.clone(),
        out: web_out.clone(),
        origin: "https://prangri.dev".to_owned(),
        base_path: "/".to_owned(),
        arcade_dir: Some(stage.clone()),
        island_dir: None,
        flagship_dir: None,
        fonts_dir: None,
        target: SiteTarget::Website,
    })?;
    assert_eq!(manifest.js_file_count, 1);
    assert_eq!(manifest.wasm_file_count, 1);
    assert!(manifest.extras.contains_key("arcade_wasm_gzip_bytes"));
    assert!(manifest.extras.contains_key("arcade_boot_js_gzip_bytes"));

    for (rel, gid) in [
        ("play/capsule/index.html", "1"),
        ("play/tile/index.html", "2"),
        ("play/contrast/index.html", "3"),
        ("play/seam/index.html", "4"),
        ("play/text/index.html", "5"),
        ("play/input/index.html", "6"),
    ] {
        let html = fs::read_to_string(web_out.join(rel))?;
        assert!(html.contains("data-wasm-integrity=\"sha256-"), "{rel}");
        assert!(html.contains("integrity=\"sha256-"), "{rel}");
        assert!(html.contains(&format!("data-game-id=\"{gid}\"")), "{rel}");
        assert!(!html.contains("<noscript"), "{rel}");
    }
    let play_hub = fs::read_to_string(web_out.join("play/index.html"))?;
    assert!(
        pn_site::core::verify::verify_tier1_no_executable_scripts(
            std::path::Path::new("play/index.html"),
            &play_hub
        )
        .is_ok()
    );
    let proofs_html = fs::read_to_string(web_out.join("proofs/index.html"))?;
    assert!(
        pn_site::core::verify::verify_tier1_no_executable_scripts(
            std::path::Path::new("proofs/index.html"),
            &proofs_html
        )
        .is_ok()
    );

    // Negative 1: tampered WASM breaks SRI.
    let wasm_path = web_out.join("assets/arcade/pn_arcade.wasm");
    let orig_wasm = fs::read(&wasm_path)?;
    fs::write(&wasm_path, b"\x00asm\x01\x00\x00\x01")?;
    assert!(verify_site_with_arcade(&repo, &web_out, "/", true).is_err());
    fs::write(&wasm_path, &orig_wasm)?;

    // Negative 2: tampered boot.js breaks SRI.
    let boot_path = web_out.join("assets/arcade/boot.js");
    let orig_boot = fs::read(&boot_path)?;
    fs::write(&boot_path, b"console.log('tampered');\n")?;
    assert!(verify_site_with_arcade(&repo, &web_out, "/", true).is_err());
    fs::write(&boot_path, &orig_boot)?;

    // Negative 3: extra <script> on /proofs/ rejected.
    let proofs_path = web_out.join("proofs/index.html");
    let orig_proofs = fs::read_to_string(&proofs_path)?;
    fs::write(
        &proofs_path,
        orig_proofs.replace("</body>", "<script></script></body>"),
    )?;
    assert!(verify_site_with_arcade(&repo, &web_out, "/", true).is_err());
    fs::write(&proofs_path, &orig_proofs)?;

    // Negative 4: missing ! Content-Security-Policy detach rejected.
    let headers_path = web_out.join("_headers");
    let orig_headers = fs::read_to_string(&headers_path)?;
    fs::write(
        &headers_path,
        orig_headers.replace("  ! Content-Security-Policy\n", ""),
    )?;
    assert!(verify_site_with_arcade(&repo, &web_out, "/", true).is_err());

    // Negative 5: blob: in CSP rejected.
    fs::write(
        &headers_path,
        orig_headers.replace("connect-src 'self'", "connect-src 'self' blob:"),
    )?;
    assert!(verify_site_with_arcade(&repo, &web_out, "/", true).is_err());
    fs::write(&headers_path, &orig_headers)?;

    // Negative 6: unexpected .js file rejected.
    let rogue = web_out.join("assets/rogue.js");
    fs::write(&rogue, b"x")?;
    assert!(verify_site_with_arcade(&repo, &web_out, "/", true).is_err());
    let _ = fs::remove_file(&rogue);

    let _ = fs::remove_dir_all(&stage);
    let _ = fs::remove_dir_all(&web_out);
    Ok(())
}

#[test]
fn gh_pages_target_rewrites_base_path_and_sets_meta_csp() -> Result<(), Box<dyn Error>> {
    let out = temp_out("gh-pages");
    let manifest = build_site(&BuildOptions {
        repo: repo_root(),
        out: out.clone(),
        origin: "https://tantrh.github.io".to_owned(),
        base_path: "/prangri".to_owned(),
        arcade_dir: None,
        island_dir: None,
        flagship_dir: None,
        fonts_dir: None,
        target: SiteTarget::GhPages,
    })?;
    assert_eq!(manifest.js_file_count, 0);
    assert_eq!(manifest.wasm_file_count, 0);
    assert_eq!(manifest.broken_link_count, 0);

    assert!(out.join(".nojekyll").is_file());
    assert!(!out.join("_headers").exists());
    assert!(!out.join("_redirects").exists());
    assert!(!out.join("investors/index.html").exists());

    let robots = fs::read_to_string(out.join("robots.txt"))?;
    assert_eq!(robots, "User-agent: *\nAllow: /\n");

    let index = fs::read_to_string(out.join("index.html"))?;
    assert!(index.contains("href=\"/prangri/proofs/\""));
    assert!(index.contains("<link rel=\"canonical\" href=\"https://prangri.dev/\">"));
    assert!(index.contains("<meta http-equiv=\"Content-Security-Policy\""));
    assert!(index.contains("<meta name=\"robots\" content=\"noindex,follow\">"));
    if let Some(meta_start) = index.find("<meta http-equiv=\"Content-Security-Policy\"")
        && let Some(meta_end) = index[meta_start..].find('>')
    {
        assert!(!index[meta_start..meta_start + meta_end].contains("frame-ancestors"));
    }

    let manifest_json = fs::read_to_string(out.join("build-manifest.json"))?;
    assert!(manifest_json.contains("\"target\": \"gh-pages\""));
    assert!(manifest_json.contains("\"security_header_mode\": \"meta_csp_only\""));

    let _ = fs::remove_dir_all(&out);
    Ok(())
}

#[test]
fn pages_deploy_dry_run_builds_valid_manifest_without_edge_configs() -> Result<(), Box<dyn Error>> {
    use pn_site::core::pages_deploy::collect_deploy_bundle;
    use pn_site::{DeployOptions, deploy_pages};

    let out = temp_out("deploy-dry");
    build_site(&BuildOptions {
        repo: repo_root(),
        out: out.clone(),
        origin: "https://prangri.dev".to_owned(),
        base_path: "/".to_owned(),
        arcade_dir: None,
        island_dir: None,
        flagship_dir: None,
        fonts_dir: None,
        target: SiteTarget::Website,
    })?;

    let bundle = collect_deploy_bundle(&out)?;
    assert!(bundle.headers_path.is_some());
    assert!(bundle.redirects_path.is_some());
    assert!(!bundle.manifest.contains_key("/_headers"));
    assert!(!bundle.manifest.contains_key("/_redirects"));
    assert!(bundle.manifest.contains_key("/index.html"));
    for (path, hash) in &bundle.manifest {
        assert!(
            path.starts_with('/'),
            "manifest key missing leading slash: {path}"
        );
        assert_eq!(hash.len(), 32, "hash length must be 32 hex chars: {hash}");
        assert!(
            hash.chars().all(|c| c.is_ascii_hexdigit()),
            "hash must be hex: {hash}"
        );
    }

    let report = deploy_pages(&DeployOptions {
        dir: out.clone(),
        project: "prangri-web".to_owned(),
        branch: "main".to_owned(),
        account_id: None,
        commit_hash: Some("0123456789abcdef".to_owned()),
        dry_run: true,
    })?;
    assert!(report.dry_run);
    assert!(report.total_files > 20);
    assert!(report.batch_count >= 1);
    assert!(report.has_headers);
    assert!(report.has_redirects);
    assert_eq!(report.uploaded_assets, 0);

    let _ = fs::remove_dir_all(&out);
    Ok(())
}

#[test]
fn dual_targets_surface_wallpapers_appropriately() -> Result<(), Box<dyn Error>> {
    let repo = repo_root();

    let web_out = temp_out("wallpapers-website");
    build_site(&BuildOptions {
        repo: repo.clone(),
        out: web_out.clone(),
        origin: "https://prangri.dev".to_owned(),
        base_path: "/".to_owned(),
        arcade_dir: None,
        island_dir: None,
        flagship_dir: None,
        fonts_dir: None,
        target: SiteTarget::Website,
    })?;
    assert!(
        web_out
            .join("assets/wallpapers/desktop-prangri-2560x1440.jpg")
            .is_file()
    );
    assert!(
        web_out
            .join("assets/wallpapers/desktop-prangri-storm-surge-2560x1440.jpg")
            .is_file()
    );
    assert!(
        web_out
            .join("assets/wallpapers/mobile-prangri-crest-1290x2796.jpg")
            .is_file()
    );
    assert!(web_out.join("assets/brand/social-preview.png").is_file());
    assert!(web_out.join("assets/brand/foundry-hero.jpg").is_file());
    assert!(web_out.join("assets/brand/lockup-dark.svg").is_file());
    let web_brand = fs::read_to_string(web_out.join("brand/index.html"))?;
    assert!(web_brand.contains("gallery-img--portrait"));
    assert!(web_brand.contains("social-preview.png"));
    assert!(web_brand.contains("foundry-hero.jpg"));
    assert!(web_brand.contains("lockup-dark.svg"));
    assert!(web_brand.contains("guardrail-card--do"));
    assert!(web_brand.contains("<h3>Wallpapers</h3>"));
    assert!(web_brand.contains("brand-carousel"));
    assert!(web_brand.contains("carousel-track"));
    assert!(web_brand.contains("carousel-viewport"));
    assert!(web_brand.contains("carousel-media"));
    assert!(web_brand.contains("carousel-group--clone"));
    assert!(web_brand.contains("wp-stage"));
    assert!(web_brand.contains("id=\"origin\""));
    let web_css = fs::read_to_string(find_hashed_css(&web_out, "site")?)?;
    assert!(web_css.contains("@keyframes brand-marquee"));
    assert!(web_brand.contains("/assets/wallpapers/desktop-prangri-2560x1440.jpg"));
    assert!(web_brand.contains("/assets/wallpapers/desktop-prangri-storm-surge-2560x1440.jpg"));
    assert!(web_brand.contains("/assets/wallpapers/mobile-prangri-crest-1290x2796.jpg"));
    assert!(web_brand.contains("download=\"desktop-prangri-2560x1440.jpg\""));
    let _ = fs::remove_dir_all(&web_out);

    let gh_out = temp_out("wallpapers-gh-pages");
    build_site(&BuildOptions {
        repo,
        out: gh_out.clone(),
        origin: "https://tantrh.github.io".to_owned(),
        base_path: "/prangri".to_owned(),
        arcade_dir: None,
        island_dir: None,
        flagship_dir: None,
        fonts_dir: None,
        target: SiteTarget::GhPages,
    })?;
    assert!(!gh_out.join("assets/wallpapers").exists());
    let gh_brand = fs::read_to_string(gh_out.join("brand/index.html"))?;
    assert!(gh_brand.contains("<h3>Wallpapers</h3>"));
    assert!(gh_brand.contains("brand-carousel"));
    assert!(
        gh_brand.contains("https://prangri.dev/assets/wallpapers/desktop-prangri-2560x1440.jpg")
    );
    assert!(
        gh_brand
            .contains("https://prangri.dev/assets/wallpapers/mobile-prangri-crest-1290x2796.jpg")
    );
    let _ = fs::remove_dir_all(&gh_out);
    Ok(())
}

#[test]
fn search_directory_covers_all_corpora_with_zero_js() -> Result<(), Box<dyn Error>> {
    let repo = repo_root();
    let out = temp_out("search-dir");
    build_site(&BuildOptions {
        repo,
        out: out.clone(),
        origin: "https://prangri.dev".to_owned(),
        base_path: "/".to_owned(),
        arcade_dir: None,
        island_dir: None,
        flagship_dir: None,
        fonts_dir: None,
        target: SiteTarget::Website,
    })?;

    let docs = fs::read_to_string(out.join("docs/index.html"))?;
    let search = fs::read_to_string(out.join("docs/search/index.html"))?;
    assert!(docs.contains("/docs/search/"));
    for radio in [
        "id=\"sk-all\"",
        "id=\"sk-prin\"",
        "id=\"sk-des\"",
        "id=\"sk-spc\"",
        "id=\"sk-adr\"",
        "id=\"sk-dos\"",
        "id=\"sk-res\"",
        "id=\"sk-oth\"",
    ] {
        assert!(search.contains(radio), "missing radio {radio}");
    }
    for kind in [
        "data-k=\"prin\"",
        "data-k=\"des\"",
        "data-k=\"spc\"",
        "data-k=\"adr\"",
        "data-k=\"dos\"",
        "data-k=\"res\"",
    ] {
        assert!(search.contains(kind), "missing corpus rows {kind}");
    }
    assert!(search.contains("search-match-val"));
    assert!(search.contains("az-strip"));
    for sym_id in [
        "id=\"cmd-srx-gui-gates\"",
        "id=\"crate-pn-shell\"",
        "id=\"diag-G14-sbc-workloads\"",
        "id=\"env-SRX_CORE_BACKEND\"",
    ] {
        assert!(search.contains(sym_id), "missing reference anchor {sym_id}");
    }
    let reference = fs::read_to_string(out.join("reference/index.html"))?;
    assert!(reference.contains("id=\"cmd-srx-gui-gates\""));
    assert!(reference.contains("id=\"env-SRX_CORE_BACKEND\""));
    assert!(reference.contains("https://mandrh.dev/reference/"));
    assert!(reference.contains("https://mandrh.dev/docs/search/"));
    assert!(reference.contains("<!--email_off-->"));
    let learn_hub = fs::read_to_string(out.join("learn/index.html"))?;
    assert!(learn_hub.contains("https://mandrh.dev/learn/"));
    let ref_abi = fs::read_to_string(out.join("reference/abi/index.html"))?;
    assert!(ref_abi.contains("wave2/layout/abi/layout.h"));
    assert!(ref_abi.contains("<!--email_off-->"));
    let crates_html = fs::read_to_string(out.join("crates/index.html"))?;
    assert!(
        crates_html.contains("<link rel=\"canonical\" href=\"https://prangri.dev/reference/\">")
    );
    assert!(crates_html.contains("crates/pn-kit"));
    assert!(crates_html.contains("crates/pn-desktop"));
    let glossary_html = fs::read_to_string(out.join("glossary/index.html"))?;
    assert!(
        glossary_html.contains("<link rel=\"canonical\" href=\"https://prangri.dev/reference/\">")
    );
    let tb_html = fs::read_to_string(out.join("learn/troubleshooting/index.html"))?;
    assert!(tb_html.contains("ABI_DRIFT"));
    assert!(!tb_html.contains("diataxis: troubleshooting"));
    let cb_html = fs::read_to_string(out.join("learn/cookbook-gates/index.html"))?;
    assert!(cb_html.contains("srx-gui gates --json"));
    assert!(!cb_html.contains("diataxis: howto"));
    let cb_kit_html = fs::read_to_string(out.join("learn/cookbook-pn-kit/index.html"))?;
    assert!(cb_kit_html.contains("PnKitHost"));
    assert!(!cb_kit_html.contains("diataxis: howto"));
    assert!(
        pn_site::core::verify::verify_tier1_no_executable_scripts(
            std::path::Path::new("search/index.html"),
            &search
        )
        .is_ok()
    );

    let _ = fs::remove_dir_all(&out);
    Ok(())
}

#[test]
fn layer_a_morph_popover_renders_zero_js_on_prangri_site() -> Result<(), Box<dyn Error>> {
    let repo = repo_root();
    let out = temp_out("morph-popover");
    build_site(&BuildOptions {
        repo,
        out: out.clone(),
        origin: "https://prangri.dev".to_owned(),
        base_path: "/".to_owned(),
        arcade_dir: None,
        island_dir: None,
        flagship_dir: None,
        fonts_dir: None,
        target: SiteTarget::Website,
    })?;

    let index = fs::read_to_string(out.join("index.html"))?;
    for band in 1..=5 {
        assert!(
            index.contains(&format!("data-band=\"{band}\"")),
            "index.html missing home-band data-band=\"{band}\""
        );
    }
    let main_start = index.find("<main").ok_or("missing <main")?;
    let main_end = index[main_start..]
        .find("</main>")
        .ok_or("missing </main>")?;
    let main_slice = &index[main_start..main_start + main_end];
    assert_eq!(
        main_slice.matches("class=\"home-band\"").count()
            + main_slice.matches("class=\"home-band ").count(),
        5,
        "index.html must contain exactly 5 top-level home-band <section> elements inside <main>"
    );
    assert!(index.contains("name=\"pn-morph\""));
    assert!(index.contains("id=\"morph-auto\" checked"));
    assert!(index.contains("id=\"appearance-popover\""));
    assert!(index.contains("popovertarget=\"appearance-popover\""));
    assert!(index.contains("class=\"appearance-trigger\""));
    assert!(index.contains("class=\"density-slider\""));
    assert!(index.contains("class=\"stage-shell\""));
    assert!(index.contains("class=\"stage-topbar\""));
    assert!(index.contains("class=\"stage-tabs\""));
    assert!(index.contains("class=\"stage-panes\""));
    assert!(index.contains("class=\"hero-lanes\""));
    let nav_start = index
        .find("class=\"nav-actions\"")
        .ok_or("missing .nav-actions")?;
    let nav_end = index[nav_start..]
        .find("</div></div>")
        .ok_or("missing end of .nav-actions")?;
    let nav_slice = &index[nav_start..nav_start + nav_end];
    assert!(nav_slice.contains("class=\"mode-switch\""));
    assert!(nav_slice.contains("popovertarget=\"appearance-popover\""));
    assert!(nav_slice.contains("class=\"nav-icon-btn\""));
    assert!(!nav_slice.contains("morph-trigger"));
    assert!(!nav_slice.contains("density-trigger"));
    assert!(!nav_slice.contains("pal-trigger"));
    let pop_start = index
        .find("id=\"appearance-popover\"")
        .ok_or("missing #appearance-popover")?;
    let pop_end = index[pop_start..]
        .find("</div>\n<main")
        .ok_or("missing end of #appearance-popover")?;
    let pop_slice = &index[pop_start..pop_start + pop_end];
    assert!(pop_slice.contains("for=\"density-compact\""));
    assert!(pop_slice.contains("for=\"density-normal\""));
    assert!(pop_slice.contains("for=\"density-comfortable\""));
    assert!(pop_slice.contains("for=\"cvd-safe\""));
    assert!(pop_slice.contains("for=\"pal-default\""));
    assert!(!pop_slice.contains("SEAM-04"));
    assert!(!pop_slice.contains(">F4<"));
    assert!(index.contains("aria-label=\"Color vision palette\""));
    assert!(index.contains("class=\"hero-bg\""));
    let docs_html = fs::read_to_string(out.join("docs/index.html"))?;
    assert!(docs_html.contains("class=\"page-dense\""));
    assert!(!docs_html.contains("class=\"page-backdrop\""));
    assert!(index.contains("https://tantrh.com/#org"));
    assert!(index.contains("property=\"og:locale\" content=\"en_US\""));
    assert!(index.contains("name=\"twitter:title\""));
    assert!(index.contains("name=\"twitter:description\""));
    assert!(index.contains(
        "name=\"robots\" content=\"index,follow,max-image-preview:large,max-snippet:-1\""
    ));
    assert!(index.contains("morph-pop-link"));
    assert!(!index.contains("assets/prefs.js"));
    assert!(index.contains("This page only."));
    assert!(
        pn_site::core::verify::verify_tier1_no_executable_scripts(
            std::path::Path::new("index.html"),
            &index
        )
        .is_ok()
    );
    assert!(index.contains("type=\"application/ld+json\""));
    let manifest_json = fs::read_to_string(out.join("build-manifest.json"))?;
    assert!(manifest_json.contains("\"pillar\": \"prangri\""));
    assert!(manifest_json.contains("\"json_ld_enabled\": true"));
    let css = fs::read_to_string(find_hashed_css(&out, "site")?)?;
    assert!(css.contains("border: 1px dashed var(--pn-border-strong)"));
    assert!(css.contains("--pn-r-sm: 2px"));
    assert!(css.contains("color-mix(in srgb, var(--pn-panel) 84%, transparent)"));
    assert!(css.contains("animation: orbit-beam 280ms ease-out 1"));
    assert!(!css.contains("orbit-beam 5.5s linear infinite"));
    let showcase = fs::read_to_string(out.join("showcase/index.html"))?;
    assert!(showcase.contains("name=\"pn-morph\""));
    assert!(showcase.contains("morph-thumb"));
    assert!(showcase.contains("id=\"morph-auto\" checked"));
    for radio in [
        "id=\"morph-f0\"",
        "id=\"morph-f1\"",
        "id=\"morph-f2\"",
        "id=\"morph-f3\"",
        "id=\"morph-f4\"",
        "id=\"morph-f5\"",
    ] {
        assert!(showcase.contains(radio), "missing morph radio {radio}");
    }
    for needle in [
        "this page only",
        "Three-Zone Optical Graph",
        "540 Hz",
        "zone-0-demo",
        "morph-pop-link",
        "role=\"group\"",
    ] {
        assert!(showcase.contains(needle), "missing {needle}");
    }
    assert!(!showcase.contains("srx-kit::morph"));
    assert!(
        pn_site::core::verify::verify_tier1_no_executable_scripts(
            std::path::Path::new("showcase/index.html"),
            &showcase
        )
        .is_ok()
    );

    let _ = fs::remove_dir_all(&out);
    Ok(())
}

#[test]
fn standardized_nx_components_render_zero_js_on_prangri_site() -> Result<(), Box<dyn Error>> {
    let repo = repo_root();
    let out = temp_out("nx-kit");
    build_site(&BuildOptions {
        repo,
        out: out.clone(),
        origin: "https://prangri.dev".to_owned(),
        base_path: "/".to_owned(),
        arcade_dir: None,
        island_dir: None,
        flagship_dir: None,
        fonts_dir: None,
        target: SiteTarget::Website,
    })?;
    let index = fs::read_to_string(out.join("index.html"))?;
    let site_css = fs::read_to_string(find_hashed_css(&out, "site")?)?;
    let themes_name = find_hashed_css(&out, "themes")?
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("missing themes filename")?
        .to_owned();
    let nx_path = find_hashed_css(&out, "nx")?;
    let nx_name = nx_path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("missing nx filename")?
        .to_owned();
    let nx_css = fs::read_to_string(&nx_path)?;
    assert_eq!(
        pn_site::core::edge::sha256_hex(nx_css.as_bytes()),
        pn_site::core::verify::EXPECTED_NX_CSS_SHA256
    );
    let themes_tag = format!("<link rel=\"stylesheet\" href=\"/assets/{themes_name}\">");
    let nx_tag = format!("<link rel=\"stylesheet\" href=\"/assets/{nx_name}\">");
    assert!(
        index.contains(&format!("{themes_tag}\n{nx_tag}")),
        "index.html must link nx.<sha12>.css immediately after themes.<sha12>.css"
    );
    for cls in [
        "nx-stepper",
        "nx-compare",
        "nx-gauges",
        "nx-accordion",
        "nx-island-cta",
    ] {
        assert!(index.contains(cls), "prangri index missing {cls}");
    }
    assert!(site_css.contains("--nx-accent"));
    assert!(!site_css.contains("nx-step-enter"));
    assert!(nx_css.contains("--nx-accent"));
    assert!(nx_css.contains("nx-step-enter"));
    assert!(
        pn_site::core::verify::verify_tier1_no_executable_scripts(
            std::path::Path::new("index.html"),
            &index
        )
        .is_ok()
    );
    assert!(!index.contains("style=\""));
    let _ = fs::remove_dir_all(&out);
    Ok(())
}

#[test]
fn island_studio_airlock_pins_content_addressed_sri_and_blocks_tampering()
-> Result<(), Box<dyn Error>> {
    use pn_site::core::edge::sha256_hex12;
    use pn_site::core::verify::{ISLAND_WASM_GZIP_HARD_CAP, verify_site_full};

    let repo = repo_root();

    // 1. Default zero-JS build emits /play/studio/ with normal-DOM fallback and zero scripts.
    let def_out = temp_out("island-default");
    let def_m = build_site(&BuildOptions {
        repo: repo.clone(),
        out: def_out.clone(),
        origin: "https://prangri.dev".to_owned(),
        base_path: "/".to_owned(),
        arcade_dir: None,
        island_dir: None,
        flagship_dir: None,
        fonts_dir: None,
        target: SiteTarget::Website,
    })?;
    assert_eq!(def_m.js_file_count, 0);
    assert_eq!(def_m.wasm_file_count, 0);
    let def_studio = fs::read_to_string(def_out.join("play/studio/index.html"))?;
    assert!(def_studio.contains("nx-island-stage"));
    assert!(def_studio.contains("studio-fallback"));
    assert!(
        pn_site::core::verify::verify_tier1_no_executable_scripts(
            std::path::Path::new("play/studio/index.html"),
            &def_studio
        )
        .is_ok()
    );
    assert!(!def_studio.to_ascii_lowercase().contains("<noscript"));
    let def_headers = fs::read_to_string(def_out.join("_headers"))?;
    assert!(!def_headers.contains("/play/studio/*"));
    let _ = fs::remove_dir_all(&def_out);

    // 2. Opt-in island build emits content-addressed /assets/islands/<sha12>-*.{wasm,js}.
    let stage = temp_out("island-stage");
    fs::create_dir_all(&stage)?;
    let wasm_bytes = b"\0asm\x01\0\0\0";
    let boot_bytes = b"export const ok=1;\n";
    fs::write(stage.join("pn_island.wasm"), wasm_bytes)?;
    fs::write(stage.join("boot.js"), boot_bytes)?;
    let wasm_name = format!("{}-pn_island.wasm", sha256_hex12(wasm_bytes));
    let boot_name = format!("{}-pn_island.js", sha256_hex12(boot_bytes));

    let out = temp_out("island-live");
    let m = build_site(&BuildOptions {
        repo: repo.clone(),
        out: out.clone(),
        origin: "https://prangri.dev".to_owned(),
        base_path: "/".to_owned(),
        arcade_dir: None,
        island_dir: Some(stage.clone()),
        flagship_dir: None,
        fonts_dir: None,
        target: SiteTarget::Website,
    })?;
    assert_eq!(m.js_file_count, 1);
    assert_eq!(m.wasm_file_count, 1);
    assert!(out.join("assets/islands").join(&wasm_name).is_file());
    assert!(out.join("assets/islands").join(&boot_name).is_file());
    let home = fs::read_to_string(out.join("index.html"))?;
    assert!(
        pn_site::core::verify::verify_tier1_no_executable_scripts(
            std::path::Path::new("index.html"),
            &home
        )
        .is_ok()
    );
    let hub = fs::read_to_string(out.join("play/index.html"))?;
    assert!(
        pn_site::core::verify::verify_tier1_no_executable_scripts(
            std::path::Path::new("play/index.html"),
            &hub
        )
        .is_ok()
    );
    let studio = fs::read_to_string(out.join("play/studio/index.html"))?;
    assert!(studio.contains("data-island=\"studio\""));
    assert!(studio.contains(&wasm_name));
    assert!(studio.contains(&boot_name));
    assert!(studio.contains("integrity=\"sha256-"));
    assert!(studio.contains("data-wasm-integrity=\"sha256-"));
    let headers = fs::read_to_string(out.join("_headers"))?;
    assert!(headers.contains("/play/studio/*"));
    assert!(headers.contains("wasm-unsafe-eval"));

    // 3. Tampering WASM bytes breaks both content-address prefix and SRI check.
    let wasm_path = out.join("assets/islands").join(&wasm_name);
    fs::write(&wasm_path, b"\0asm\x01\0\0\x01")?;
    assert!(
        verify_site_full(&repo, &out, "/", false, true, SiteTarget::Website).is_err(),
        "tampered island wasm must fail verification"
    );
    fs::write(&wasm_path, wasm_bytes)?;
    assert!(verify_site_full(&repo, &out, "/", false, true, SiteTarget::Website).is_ok());

    // 4. Oversized island WASM exceeding 120 KiB gzip must fail verification.
    let mut big = Vec::with_capacity(ISLAND_WASM_GZIP_HARD_CAP + 8192);
    let mut seed: u32 = 0x1234_5678;
    for _ in 0..(ISLAND_WASM_GZIP_HARD_CAP + 8192) {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        big.push((seed >> 24) as u8);
    }
    let big_stage = temp_out("island-big");
    fs::create_dir_all(&big_stage)?;
    fs::write(big_stage.join("pn_island.wasm"), &big)?;
    fs::write(big_stage.join("boot.js"), boot_bytes)?;
    let big_out = temp_out("island-big-out");
    let big_res = build_site(&BuildOptions {
        repo,
        out: big_out.clone(),
        origin: "https://prangri.dev".to_owned(),
        base_path: "/".to_owned(),
        arcade_dir: None,
        island_dir: Some(big_stage.clone()),
        flagship_dir: None,
        fonts_dir: None,
        target: SiteTarget::Website,
    });
    assert!(big_res.is_err(), "oversized island wasm must fail build");

    let _ = fs::remove_dir_all(&stage);
    let _ = fs::remove_dir_all(&out);
    let _ = fs::remove_dir_all(&big_stage);
    let _ = fs::remove_dir_all(&big_out);
    Ok(())
}

#[test]
fn home_and_readme_surface_verified_capabilities_and_gate_studio_cta() -> Result<(), Box<dyn Error>>
{
    let repo = repo_root();
    let data = pn_site::prangri::ingest::ingest_repo(&repo)?;
    let wave2_count = data.wave2_modules.len();
    let wave3_count = data.wave3_packages.len();
    let total_sn = wave2_count + wave3_count;
    let total_cell = format!(">{total_sn}<");
    let wave2_label = format!("{wave2_count} Wave 2");
    let wave3_label = format!("{wave3_count} Wave 3");

    // 1. gh-pages target stays strictly 0 B JS / 0 B WASM and cushions studio CTAs.
    let gh_out = temp_out("parity-gh-pages");
    let gh_m = build_site(&BuildOptions {
        repo: repo.clone(),
        out: gh_out.clone(),
        origin: "https://tantrh.github.io/prangri".to_owned(),
        base_path: "/prangri/".to_owned(),
        arcade_dir: None,
        island_dir: None,
        flagship_dir: None,
        fonts_dir: None,
        target: SiteTarget::GhPages,
    })?;
    assert_eq!(gh_m.js_file_count, 0);
    assert_eq!(gh_m.wasm_file_count, 0);
    let gh_home = fs::read_to_string(gh_out.join("index.html"))?;
    let gh_crates = fs::read_to_string(gh_out.join("crates/index.html"))?;
    let gh_llms = fs::read_to_string(gh_out.join("llms.txt"))?;
    for expected in [
        total_cell.as_str(),
        wave2_label.as_str(),
        wave3_label.as_str(),
        "AirgapViewModel",
        "ProximityPairingSheet",
        "SyncFrontier",
        "LaneBQuarantineView",
        "abi check",
        "sbom --check",
        "Inspect 0 B JS Visual Proofs",
        "nx-island-cta",
    ] {
        assert!(
            gh_home.contains(expected),
            "gh-pages home missing expected token '{expected}'"
        );
    }
    for pkg in &data.wave3_packages {
        assert!(
            gh_home.contains(pkg),
            "gh-pages home missing Wave 3 package '{pkg}'"
        );
    }
    for banned in [
        "3 Wave 3",
        "next-gen",
        "Launch Live WASM Studio",
        "style=\"",
    ] {
        assert!(
            !gh_home
                .to_ascii_lowercase()
                .contains(&banned.to_ascii_lowercase()),
            "gh-pages home contains banned token '{banned}'"
        );
    }
    assert!(
        pn_site::core::verify::verify_tier1_no_executable_scripts(
            std::path::Path::new("index.html"),
            &gh_home
        )
        .is_ok()
    );
    assert!(gh_home.contains("type=\"application/ld+json\""));
    assert!(gh_crates.contains(&wave3_label));
    assert!(!gh_crates.contains("3 Wave 3"));
    assert!(gh_llms.contains(&wave3_label));
    assert!(!gh_llms.contains("3 Wave 3"));
    let _ = fs::remove_dir_all(&gh_out);

    // 2. Website target with staged island activates the live studio CTA while keeping / script-free.
    let stage = temp_out("parity-island-stage");
    fs::create_dir_all(&stage)?;
    fs::write(stage.join("pn_island.wasm"), b"\0asm\x01\0\0\0")?;
    fs::write(stage.join("boot.js"), b"export const ok=1;\n")?;
    let web_out = temp_out("parity-website");
    build_site(&BuildOptions {
        repo: repo.clone(),
        out: web_out.clone(),
        origin: "https://prangri.dev".to_owned(),
        base_path: "/".to_owned(),
        arcade_dir: None,
        island_dir: Some(stage.clone()),
        flagship_dir: None,
        fonts_dir: None,
        target: SiteTarget::Website,
    })?;
    let web_home = fs::read_to_string(web_out.join("index.html"))?;
    assert!(web_home.contains("Launch Live WASM Studio"));
    assert!(web_home.contains("href=\"/play/studio/\""));
    assert!(
        pn_site::core::verify::verify_tier1_no_executable_scripts(
            std::path::Path::new("index.html"),
            &web_home
        )
        .is_ok()
    );
    let _ = fs::remove_dir_all(&stage);
    let _ = fs::remove_dir_all(&web_out);

    // 3. README parity check.
    let readme = fs::read_to_string(repo.join("README.md"))?;
    for expected in [
        "<!-- srx:sync:start:readme_inventory -->",
        "<!-- srx:sync:end:readme_inventory -->",
        "https://prangri.dev/play/studio/",
        "https://prangri.dev/showcase/",
        "pn-island",
        "AirgapViewModel",
        "ProximityPairingSheet",
        "SyncFrontier",
        "LaneBQuarantineView",
        "cargo xtask abi check",
        "cargo xtask sbom --check",
        "0007-airgap-proximity.md",
        "lockup-dark.svg",
        "lockup-light.svg",
        "foundry-hero.jpg",
    ] {
        assert!(
            readme.contains(expected),
            "README.md missing expected token '{expected}'"
        );
    }
    for banned in ["/tmp/prangri-preview.ppm", "/learn/play/", "next-gen"] {
        assert!(
            !readme.contains(banned),
            "README.md contains banned token '{banned}'"
        );
    }
    Ok(())
}

#[test]
fn webfonts_woff1_csp_and_mono_promotion_verify_cleanly() -> Result<(), String> {
    let repo = repo_root();
    let fonts_dir = temp_out("webfont-stage");
    fs::create_dir_all(&fonts_dir).map_err(|e| e.to_string())?;
    let mut head = vec![0u8; 54];
    head[0..4].copy_from_slice(&0x0001_0000u32.to_be_bytes());
    let head_off = 12u32 + 16;
    let mut ttf = Vec::new();
    ttf.extend_from_slice(&0x0001_0000u32.to_be_bytes());
    ttf.extend_from_slice(&1u16.to_be_bytes());
    ttf.extend_from_slice(&16u16.to_be_bytes());
    ttf.extend_from_slice(&0u16.to_be_bytes());
    ttf.extend_from_slice(&0u16.to_be_bytes());
    ttf.extend_from_slice(b"head");
    ttf.extend_from_slice(&0x1111_2222u32.to_be_bytes());
    ttf.extend_from_slice(&head_off.to_be_bytes());
    ttf.extend_from_slice(&(head.len() as u32).to_be_bytes());
    ttf.extend_from_slice(&head);
    ttf.extend_from_slice(&[0u8; 2]);
    let sha: String = pn_site::core::edge::sha256_bytes(&ttf)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    fs::write(fonts_dir.join("SharbhMonoNerdFont-Regular-latin.ttf"), &ttf)
        .map_err(|e| e.to_string())?;
    fs::write(
        fonts_dir.join("web-manifest.toml"),
        format!(
            "subset_count = 1\nspdx = \"Apache-2.0\"\n\n[[subset]]\nfilename = \"SharbhMonoNerdFont-Regular-latin.ttf\"\nfamily = \"Sharbh Mono Nerd Font\"\nweight = 400\nstyle = \"normal\"\nunicode_range = \"U+0020-007E\"\nsha256 = \"{sha}\"\n"
        ),
    )
    .map_err(|e| e.to_string())?;

    for (target, origin, base_path) in [
        (SiteTarget::Website, "https://prangri.dev", "/"),
        (SiteTarget::GhPages, "https://tantrh.github.io", "/prangri"),
    ] {
        let out = temp_out(&format!("webfonts-{}", target.as_str()));
        build_site(&BuildOptions {
            repo: repo.clone(),
            out: out.clone(),
            origin: origin.to_owned(),
            base_path: base_path.to_owned(),
            arcade_dir: None,
            island_dir: None,
            flagship_dir: None,
            fonts_dir: Some(fonts_dir.clone()),
            target,
        })
        .map_err(|e| e.to_string())?;

        let css = fs::read_to_string(find_hashed_css(&out, "site").map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        assert!(css.contains("@font-face"));
        assert!(css.contains("--pn-font-mono: \"Sharbh Mono Nerd Font\""));
        let woffs: Vec<_> = fs::read_dir(out.join("assets/fonts"))
            .map_err(|e| e.to_string())?
            .filter_map(Result::ok)
            .collect();
        assert_eq!(woffs.len(), 1);
        let bytes = fs::read(woffs[0].path()).map_err(|e| e.to_string())?;
        assert!(bytes.starts_with(b"wOFF"));
        if target == SiteTarget::Website {
            let hdrs = fs::read_to_string(out.join("_headers")).map_err(|e| e.to_string())?;
            assert!(hdrs.contains("font-src 'self'"));
            assert!(hdrs.contains("/assets/fonts/*"));
        } else {
            let html = fs::read_to_string(out.join("index.html")).map_err(|e| e.to_string())?;
            assert!(html.contains("font-src 'self'"));
        }
        let _ = fs::remove_dir_all(&out);
    }
    let _ = fs::remove_dir_all(&fonts_dir);
    Ok(())
}

#[test]
fn flagship_airlock_pins_sri_and_blocks_tampering() -> Result<(), String> {
    let repo = repo_root();
    let stage = temp_out("flagship-stage");
    fs::create_dir_all(&stage).map_err(|e| e.to_string())?;
    let wasm = b"\x00asm\x01\x00\x00\x00pn-flagship-test";
    let boot = b"export const boot = 1;\n";
    fs::write(stage.join("pn_flagship.wasm"), wasm).map_err(|e| e.to_string())?;
    fs::write(stage.join("boot.js"), boot).map_err(|e| e.to_string())?;

    let gh_err = build_site(&BuildOptions {
        repo: repo.clone(),
        out: temp_out("flagship-gh-reject"),
        origin: "https://tantrh.github.io".to_owned(),
        base_path: "/prangri".to_owned(),
        arcade_dir: None,
        island_dir: None,
        flagship_dir: Some(stage.clone()),
        fonts_dir: None,
        target: SiteTarget::GhPages,
    });
    assert!(gh_err.is_err(), "gh-pages must reject --flagship-dir");

    let out = temp_out("flagship-web");
    let m = build_site(&BuildOptions {
        repo: repo.clone(),
        out: out.clone(),
        origin: "https://prangri.dev".to_owned(),
        base_path: "/".to_owned(),
        arcade_dir: None,
        island_dir: None,
        flagship_dir: Some(stage.clone()),
        fonts_dir: None,
        target: SiteTarget::Website,
    })
    .map_err(|e| e.to_string())?;
    assert_eq!(m.js_file_count, 1);
    assert_eq!(m.wasm_file_count, 1);
    assert!(!out.join("assets/flagship.css").exists());
    let flagship_css_path = find_hashed_css(&out, "flagship").map_err(|e| e.to_string())?;
    assert!(flagship_css_path.is_file());
    let flagship_css_name = flagship_css_path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("missing flagship css filename")?;

    let hub = fs::read_to_string(out.join("play/index.html")).map_err(|e| e.to_string())?;
    assert!(
        pn_site::core::verify::verify_tier1_no_executable_scripts(
            std::path::Path::new("play/index.html"),
            &hub
        )
        .is_ok()
    );
    assert!(hub.contains("/play/skyrail/"));
    assert!(hub.contains("/play/prism/"));

    let skyrail =
        fs::read_to_string(out.join("play/skyrail/index.html")).map_err(|e| e.to_string())?;
    assert!(skyrail.contains(&format!("href=\"/assets/{flagship_css_name}\"")));
    assert!(!skyrail.contains(".css?v="));
    let prism = fs::read_to_string(out.join("play/prism/index.html")).map_err(|e| e.to_string())?;
    let wasm_sri = pn_site::core::edge::sha256_sri(wasm);
    let boot_sri = pn_site::core::edge::sha256_sri(boot);
    assert!(skyrail.contains("data-game-id=\"1\""));
    assert!(skyrail.contains("data-grid=\"8\""));
    assert!(skyrail.contains(&wasm_sri));
    assert!(skyrail.contains(&boot_sri));
    assert!(prism.contains("data-game-id=\"2\""));
    assert!(prism.contains("data-grid=\"9\""));
    assert!(prism.contains(&wasm_sri));
    assert!(prism.contains(&boot_sri));

    let wasm_name = format!(
        "{}-pn_flagship.wasm",
        pn_site::core::edge::sha256_hex12(wasm)
    );
    let mut bad = wasm.to_vec();
    bad[0] ^= 0xff;
    fs::write(out.join("assets/flagship").join(wasm_name), bad).map_err(|e| e.to_string())?;
    assert!(
        pn_site::core::verify::verify_site_all(
            &repo,
            &out,
            "/",
            false,
            false,
            true,
            SiteTarget::Website
        )
        .is_err()
    );

    let _ = fs::remove_dir_all(&stage);
    let _ = fs::remove_dir_all(&out);
    Ok(())
}

#[test]
fn minimal_opencode_default_f2_and_density_modes_on_prangri_site() -> Result<(), Box<dyn Error>> {
    let repo = repo_root();
    for (target, origin, base_path, label) in [
        (SiteTarget::Website, "https://prangri.dev", "/", "min-web"),
        (
            SiteTarget::GhPages,
            "https://tantrh.github.io",
            "/prangri",
            "min-gh",
        ),
    ] {
        let out = temp_out(label);
        build_site(&BuildOptions {
            repo: repo.clone(),
            out: out.clone(),
            origin: origin.to_owned(),
            base_path: base_path.to_owned(),
            arcade_dir: None,
            island_dir: None,
            flagship_dir: None,
            fonts_dir: None,
            target,
        })?;
        let report = pn_site::core::verify::verify_site_all(
            &repo, &out, base_path, false, false, false, target,
        )?;
        assert_eq!(report.js_file_count, 0);
        let index = fs::read_to_string(out.join("index.html"))?;
        assert!(index.contains("name=\"pn-morph\""));
        assert!(index.contains("id=\"morph-auto\" checked"));
        assert!(index.contains("id=\"appearance-popover\""));
        assert!(index.contains("popovertarget=\"appearance-popover\""));
        assert!(index.contains("class=\"appearance-trigger\""));
        assert!(index.contains("class=\"density-slider\""));
        assert!(index.contains("name=\"pn-density\""));
        assert!(index.contains("id=\"density-compact\""));
        assert!(index.contains("id=\"density-normal\" checked"));
        assert!(index.contains("id=\"density-comfortable\""));
        assert!(index.contains(
            "class=\"state-input theme-radio\" type=\"radio\" name=\"pn-theme\" id=\"theme-light\""
        ));
        assert!(index.contains("class=\"state-input theme-radio\" type=\"radio\" name=\"pn-theme\" id=\"theme-auto\" checked"));
        assert!(index.contains(
            "class=\"state-input theme-radio\" type=\"radio\" name=\"pn-theme\" id=\"theme-dark\""
        ));
        assert!(
            pn_site::core::verify::verify_tier1_no_executable_scripts(
                std::path::Path::new("index.html"),
                &index
            )
            .is_ok()
        );
        assert!(index.contains("type=\"application/ld+json\""));
        let css = fs::read_to_string(find_hashed_css(&out, "site")?)?;
        assert!(!css.contains(":root:not(:has(.theme-radio))"));
        assert!(css.contains(":root:has(#density-compact:checked)"));
        assert!(css.contains(":root:has(#density-comfortable:checked)"));
        assert!(css.contains("--pn-pad-card"));
        assert!(css.contains("--pn-pad-card-sm"));
        assert!(css.contains("--pn-sp-1: 0.15rem"));
        assert!(css.contains("--pn-sp-5: 0.8rem"));
        assert!(css.contains("--nx-pad-card: var(--pn-pad-card)"));
        assert!(css.contains(".section-head + *"));
        assert!(css.contains("--pn-r-ctrl: 10px"));
        assert!(css.contains("--pn-r-pill: 999px"));
        assert!(css.contains("forced-colors: active"));
        let _ = fs::remove_dir_all(&out);
    }
    Ok(())
}
