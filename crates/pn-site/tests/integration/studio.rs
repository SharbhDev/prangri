// Island, webfont, flagship, and density cases.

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
