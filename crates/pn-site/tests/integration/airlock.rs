// Arcade, deploy, search, and Nx component cases.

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
    assert!(web_css.contains(".carousel-track"));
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
    let out = temp_out("editorial-home");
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
    for band in 1..=6 {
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
        6,
        "index.html must contain exactly 6 top-level home-band <section> elements inside <main>"
    );
    for banned in [
        "density-slider",
        "foundry-hero.jpg",
        "icon.jpg",
        "themes.",
        "interactive.",
    ] {
        assert!(!index.contains(banned), "index.html must omit {banned}");
    }
    for required in [
        "appearance-popover",
        "id=\"morph-auto\" checked",
        "id=\"density-normal\" checked",
        "id=\"theme-auto\" checked",
        "pal-opt",
        "class=\"ed-stage\"",
    ] {
        assert!(index.contains(required), "index.html must include {required}");
    }
    assert!(index.contains("https://tantrh.com/#org"));
    assert!(index.contains("property=\"og:locale\" content=\"en_US\""));
    assert!(index.contains("name=\"twitter:title\""));
    assert!(index.contains("name=\"twitter:description\""));
    assert!(index.contains(
        "name=\"robots\" content=\"index,follow,max-image-preview:large,max-snippet:-1\""
    ));
    assert!(!index.contains("assets/prefs.js"));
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
    let showcase = fs::read_to_string(out.join("showcase/index.html"))?;
    assert!(showcase.contains("name=\"nx-morph\""));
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
    let site_name = find_hashed_css(&out, "site")?
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("missing site filename")?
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
    let site_tag = format!("<link rel=\"stylesheet\" href=\"/assets/{site_name}\">");
    let nx_tag = format!("<link rel=\"stylesheet\" href=\"/assets/{nx_name}\">");
    assert!(
        index.contains(&format!("{site_tag}\n{nx_tag}")),
        "index.html must link nx.<sha12>.css immediately after site.<sha12>.css"
    );
    let interactive_css = fs::read_to_string(find_hashed_css(&out, "interactive")?)?;
    assert!(interactive_css.contains("nx-step-enter"));
    assert!(site_css.contains("--nx-accent"));
    assert!(!site_css.contains("nx-step-enter"));
    assert!(nx_css.contains("--nx-accent"));
    assert!(!nx_css.contains("nx-step-enter"));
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
fn flagship_and_arcade_pages_render_grounded_briefs_and_pass_verification()
-> Result<(), Box<dyn Error>> {
    let repo = repo_root();
    pn_site::prangri::narratives::validate_game_narratives(&repo)?;
    for (target, origin, base_path, prefix, label) in [
        (SiteTarget::Website, "https://prangri.dev", "/", "", "brief-web"),
        (
            SiteTarget::GhPages,
            "https://tantrh.github.io",
            "/prangri",
            "/prangri",
            "brief-gh",
        ),
    ] {
        let out = temp_out(label);
        let manifest = build_site(&BuildOptions {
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
        assert_eq!(manifest.broken_link_count, 0, "{label} broken links");
        for rel in [
            "play/skyrail/index.html",
            "play/prismlift/index.html",
            "play/prismdive/index.html",
            "play/capsule/index.html",
            "play/contrast/index.html",
            "play/input/index.html",
        ] {
            let html = fs::read_to_string(out.join(rel))?;
            assert!(
                html.contains("class=\"card game-brief\""),
                "{label} {rel} missing game-brief"
            );
            assert!(
                html.contains("Interactive Concept Trainer &middot; Not a Runtime Benchmark"),
                "{label} {rel} missing honesty pill"
            );
            assert!(
                html.contains(&format!("href=\"{prefix}/docs/principles/")),
                "{label} {rel} missing principle link"
            );
            assert!(
                html.contains(&format!("href=\"{prefix}/docs/specs/")),
                "{label} {rel} missing spec link"
            );
            assert!(
                html.contains(&format!("href=\"{prefix}/docs/adr/")),
                "{label} {rel} missing adr link"
            );
            assert!(
                html.contains(&format!("href=\"{prefix}/docs/research/")),
                "{label} {rel} missing research link"
            );
            assert!(
                html.contains(&format!("href=\"{prefix}/play/studio/\"")),
                "{label} {rel} missing studio link"
            );
            if target == SiteTarget::GhPages {
                assert!(
                    pn_site::core::verify::verify_tier1_no_executable_scripts(
                        std::path::Path::new(rel),
                        &html
                    )
                    .is_ok(),
                    "{label} {rel} must have zero executable scripts"
                );
            }
        }
        let _ = fs::remove_dir_all(&out);
    }
    Ok(())
}
