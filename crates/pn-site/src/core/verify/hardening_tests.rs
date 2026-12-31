use super::*;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

fn unique_temp_dir(tag: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "pn-site-verify-{tag}-{}-{nanos}-{seq}",
        std::process::id()
    ))
}

#[test]
fn read_regular_file_capped_enforces_limit() {
    let dir = unique_temp_dir("cap");
    let _ = fs::create_dir_all(&dir);
    let f = dir.join("sample.txt");
    let _ = fs::write(&f, b"0123456789");
    assert!(read_regular_file_capped(&f, 10).is_ok());
    assert!(read_regular_file_capped(&f, 9).is_err());
    let _ = fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn walk_out_rejects_symlinks() {
    use std::os::unix::fs::symlink;

    let dir = unique_temp_dir("sym");
    let out = dir.join("out");
    let _ = fs::create_dir_all(&out);
    let outside = dir.join("outside.html");
    let _ = fs::write(&outside, b"<html></html>");
    let _ = symlink(&outside, out.join("index.html"));

    let mut acc = WalkAcc::default();
    let mut visited = 0usize;
    assert!(walk_out(&out, &out, 0, &mut visited, &mut acc).is_err());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn pre_ga_links_reject_clickable_and_allow_plain_text() {
    assert!(
        check_pre_ga_html_links("index.html", "<a href=\"https://app.prangri.dev/\">App</a>")
            .is_err()
    );
    assert!(
        check_pre_ga_html_links("index.html", "<a href=\"https://sharbh.shop/\">Shop</a>").is_err()
    );
    assert!(
        check_pre_ga_html_links("roadmap/index.html", "<p>app.prangri.dev (Planned)</p>").is_ok()
    );
    assert!(check_pre_ga_markdown_links("llms.txt", "- [App](https://app.prangri.dev/)").is_err());
    assert!(
        check_pre_ga_html_links("index.html", "<a href=\"https://hub.prangri.dev/\">Hub</a>")
            .is_ok()
    );
    assert!(
        check_pre_ga_html_links(
            "index.html",
            "<a href=\"https://market.prangri.dev/\">Market</a>"
        )
        .is_ok()
    );
    assert!(check_pre_ga_markdown_links("llms.txt", "- [Hub](https://hub.prangri.dev/)").is_ok());
    assert!(
        check_pre_ga_markdown_links("llms.txt", "- [Market](https://market.prangri.dev/)").is_ok()
    );
    assert!(check_pre_ga_markdown_links("llms.txt", "- Prangri Hub (Planned)").is_ok());
}

#[test]
fn zone1_and_encoded_email_and_headers_checks() {
    assert!(check_zone1_terms("index.html", "fierce pratyangira guardian").is_err());
    assert!(check_zone1_terms("index.html", "prangri ui toolkit").is_ok());
    assert!(check_unguarded_emails("index.html", "<body>a&#64;b.dev</body>").is_err());
    assert!(
        check_unguarded_emails(
            "index.html",
            "<body><!--email_off-->a&#64;b.dev<!--/email_off--></body>"
        )
        .is_ok()
    );
    assert!(
        verify_cloudflare_headers_all(crate::core::edge::CLOUDFLARE_HEADERS, false, false, false)
            .is_ok()
    );
    let bad = crate::core::edge::CLOUDFLARE_HEADERS
        .replace("media-src 'none'; ", "media-src https://sharbh.dev; ");
    assert!(verify_cloudflare_headers_all(&bad, false, false, false).is_err());
    let ok_html = vec![
        "index.html".to_owned(),
        "docs/design/renderer/index.html".to_owned(),
        "proofs/index.html".to_owned(),
    ];
    assert!(
        verify_redirects_no_static_shadowing(crate::core::edge::CLOUDFLARE_REDIRECTS, &ok_html)
            .is_ok()
    );
    for shadowed in [
        "investors/index.html",
        "investors/deck/index.html",
        "investors.html",
        "design/foo/index.html",
        "gates/index.html",
    ] {
        let files = vec![shadowed.to_owned()];
        assert!(
            verify_redirects_no_static_shadowing(crate::core::edge::CLOUDFLARE_REDIRECTS, &files)
                .is_err(),
            "expected shadowing error for {shadowed}"
        );
    }
    assert!(
        verify_redirects_no_static_shadowing("/old /new 302\n", &["old/index.html".to_owned()])
            .is_err()
    );
    assert!(
        verify_redirects_no_static_shadowing(
            "/old/* /new/:splat 302\n",
            &["old/page/index.html".to_owned()]
        )
        .is_err()
    );
}

#[test]
fn tier1_script_guard_allows_only_strict_json_ld() {
    let p = Path::new("index.html");
    let ok = r#"<head><script type="application/ld+json">{"@context":"https://schema.org","@type":"SoftwareApplication","name":"Prangri"}</script></head>"#;
    assert!(verify_tier1_no_executable_scripts(p, ok).is_ok());

    for bad in [
        r#"<script>alert(1)</script>"#,
        r#"<script type="module" src="x.js"></script>"#,
        r#"<script type="application/ld+json" src="x.js">{"@context":"https://schema.org"}</script>"#,
        r#"<script type="application/ld+json" onload="x">{"@context":"https://schema.org"}</script>"#,
        r#"<script type="application/ld+json">alert(1)</script>"#,
        r#"<script type="application/ld+json">{"@context":"https://schema.org","a":"</script><script>"}</script>"#,
        r#"<script type="application/ld+json">{"@context":"https://schema.org","u":"javascript:alert(1)"}</script>"#,
    ] {
        assert!(
            verify_tier1_no_executable_scripts(p, bad).is_err(),
            "must reject: {bad}"
        );
    }
    assert!(
        verify_tier1_no_executable_scripts(
            p,
            r#"<head></head><body><script type="application/ld+json">{"@context":"https://schema.org"}</script></body>"#
        )
        .is_err(),
        "must reject JSON-LD outside <head>"
    );
    assert!(
        verify_tier1_no_executable_scripts(
            p,
            r#"<head><script type="application/ld+json">{"@context":"https://schema.org",}</script></head>"#
        )
        .is_err(),
        "must reject trailing comma in JSON-LD"
    );
}

#[test]
fn legacy_sharbhdev_guard_enforces_active_and_allows_historical_adrs() {
    assert!(
        check_legacy_sharbhdev_urls("index.html", "https://sharbhdev.github.io/prangri").is_err()
    );
    assert!(
        check_legacy_sharbhdev_urls(
            "docs/adr/0001/index.html",
            "https://sharbhdev.github.io/prangri"
        )
        .is_err()
    );
    assert!(
        check_legacy_sharbhdev_urls("index.html", "https://github.com/SharbhDev/prangri").is_err()
    );
    assert!(
        check_legacy_sharbhdev_urls(
            "docs/adr/0001/index.html",
            "https://github.com/SharbhDev/sharbh"
        )
        .is_ok()
    );
    assert!(
        check_legacy_sharbhdev_urls(
            "docs/design/gui/index.html",
            "https://github.com/SharbhDev/sharbh"
        )
        .is_ok()
    );
    assert!(
        check_legacy_sharbhdev_urls(
            "llms-full.txt",
            "# Corpus\n<!-- source: adr/0001-toolkit.md -->\nhttps://github.com/SharbhDev/sharbh\n"
        )
        .is_ok()
    );
    assert!(
        check_legacy_sharbhdev_urls(
            "llms-full.txt",
            "# Corpus\n<!-- source: design/renderer.md -->\nhttps://github.com/SharbhDev/sharbh\n"
        )
        .is_err()
    );
}

#[test]
fn verify_brand_token_parity_passes_full_tokens() -> Result<(), SiteError> {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let theme_raw = fs::read_to_string(repo.join("brand/themes/prangri.toml"))?;
    let themes = crate::core::theme_toml::parse_theme_toml(&theme_raw)?;
    verify_brand_token_parity(&repo, &themes)
}

#[test]
fn verify_brand_token_parity_rejects_drift() -> Result<(), SiteError> {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let theme_raw = fs::read_to_string(repo.join("brand/themes/prangri.toml"))?;
    let base = crate::core::theme_toml::parse_theme_toml(&theme_raw)?;

    // 1. Hex color drift.
    let mut color_drift = base.clone();
    if let Some(d) = color_drift.get_mut("prangri-dark") {
        d.chrome
            .insert("accent_hover".to_owned(), "#000000".to_owned());
    }
    assert!(verify_brand_token_parity(&repo, &color_drift).is_err());

    // 2. Alpha float drift.
    let mut alpha_drift = base.clone();
    if let Some(d) = alpha_drift.get_mut("prangri-dark") {
        d.chrome
            .insert("bg_hover_alpha".to_owned(), "0.99".to_owned());
    }
    assert!(verify_brand_token_parity(&repo, &alpha_drift).is_err());

    // 3. CVD overlay drift.
    let mut cvd_drift = base.clone();
    if let Some(l) = cvd_drift.get_mut("prangri-light") {
        l.cvd_overlay
            .insert("status_pass".to_owned(), "#FFFFFF".to_owned());
    }
    assert!(verify_brand_token_parity(&repo, &cvd_drift).is_err());

    Ok(())
}

#[test]
fn verify_top_level_css_assets_enforces_hash_and_combined_keyframes() -> Result<(), SiteError> {
    let base = std::env::temp_dir().join(format!("pn-site-verify-css-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let assets = base.join("assets");
    fs::create_dir_all(&assets)?;

    // Reject unhashed top-level CSS (including unhashed nx.css).
    fs::write(assets.join("site.css"), b"body{color:red;}\n")?;
    assert!(verify_top_level_css_assets(&base, false).is_err());
    fs::remove_file(assets.join("site.css"))?;

    let a = b"@keyframes shared-spin { from { opacity: 0; } to { opacity: 1; } }\n";
    let a_hex = sha256_hex(a);
    let b = b"body { color: #fff; }\n";
    let b_hex = sha256_hex(b);
    fs::write(assets.join(format!("studio.{}.css", &b_hex[..12])), b)?;
    fs::write(assets.join(format!("site.{}.css", &a_hex[..12])), a)?;

    // Reject missing assets/nx.<sha12>.css.
    assert!(verify_top_level_css_assets(&base, false).is_err());

    // Reject forbidden assets/themes.<sha12>.css.
    let bad_themes = b".pal-radio { opacity: 0; }\n";
    let bad_themes_hex = sha256_hex(bad_themes);
    let bad_themes_path = assets.join(format!("themes.{}.css", &bad_themes_hex[..12]));
    fs::write(&bad_themes_path, bad_themes)?;
    assert!(verify_top_level_css_assets(&base, false).is_err());
    fs::remove_file(&bad_themes_path)?;

    // Reject unhashed assets/nx.css.
    let nx = pn_web::NX_COMPONENTS_CSS.as_bytes();
    let nx_hex = sha256_hex(nx);
    assert_eq!(nx_hex, EXPECTED_NX_CSS_SHA256);
    fs::write(assets.join("nx.css"), nx)?;
    assert!(verify_top_level_css_assets(&base, false).is_err());
    fs::remove_file(assets.join("nx.css"))?;

    // Reject wrong-digest assets/nx.<sha12>.css.
    let bad_nx = b".nx-badge { color: red; }\n";
    let bad_nx_hex = sha256_hex(bad_nx);
    let bad_nx_path = assets.join(format!("nx.{}.css", &bad_nx_hex[..12]));
    fs::write(&bad_nx_path, bad_nx)?;
    assert!(verify_top_level_css_assets(&base, false).is_err());
    fs::remove_file(&bad_nx_path)?;

    // Accept valid hashed CSS including locked nx.<sha12>.css and return sorted metadata.
    fs::write(assets.join(format!("nx.{}.css", &nx_hex[..12])), nx)?;
    let entries = verify_top_level_css_assets(&base, false)?;
    assert_eq!(entries.len(), 3);
    assert_eq!(entries[0].path, format!("assets/nx.{}.css", &nx_hex[..12]));
    assert_eq!(entries[0].sha256, nx_hex);
    assert_eq!(entries[0].raw_bytes, nx.len() as u64);
    assert_eq!(entries[0].gzip_bytes, deterministic_gzip_len(nx)? as u64);
    assert_eq!(entries[1].path, format!("assets/site.{}.css", &a_hex[..12]));
    assert_eq!(entries[1].sha256, a_hex);
    assert_eq!(entries[1].raw_bytes, a.len() as u64);
    assert_eq!(entries[1].gzip_bytes, deterministic_gzip_len(a)? as u64);
    assert_eq!(
        entries[2].path,
        format!("assets/studio.{}.css", &b_hex[..12])
    );
    assert!(verify_top_level_css_assets(&base, true).is_err());

    // Reject duplicate @keyframes across separate top-level CSS files.
    let c = b"@keyframes shared-spin { to { opacity: 0.5; } }\n";
    let c_hex = sha256_hex(c);
    fs::write(assets.join(format!("extra.{}.css", &c_hex[..12])), c)?;
    assert!(verify_top_level_css_assets(&base, false).is_err());

    let _ = fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn script_tag_verifiers_reject_event_handlers_external_urls_and_spoofing() -> Result<(), SiteError>
{
    let base = std::env::temp_dir().join(format!("pn-site-script-tags-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let arcade_dir = base.join("assets/arcade");
    let island_dir = base.join("assets/islands");
    let flag_dir = base.join("assets/flagship");
    fs::create_dir_all(&arcade_dir)?;
    fs::create_dir_all(&island_dir)?;
    fs::create_dir_all(&flag_dir)?;

    let js_bytes = b"export {};";
    let wasm_bytes = b"\0asm\x01\0\0\0";
    let js_sri = crate::core::edge::sha256_sri(js_bytes);
    let wasm_sri = crate::core::edge::sha256_sri(wasm_bytes);
    fs::write(arcade_dir.join("boot.js"), js_bytes)?;
    fs::write(arcade_dir.join("pn_arcade.wasm"), wasm_bytes)?;
    let isl_js = "assets/islands/0123456789ab-pn_island.js";
    let isl_wasm = "assets/islands/0123456789ab-pn_island.wasm";
    fs::write(base.join(isl_js), js_bytes)?;
    fs::write(base.join(isl_wasm), wasm_bytes)?;
    let flg_js = "assets/flagship/0123456789ab-pn_flagship.js";
    let flg_wasm = "assets/flagship/0123456789ab-pn_flagship.wasm";
    fs::write(base.join(flg_js), js_bytes)?;
    fs::write(base.join(flg_wasm), wasm_bytes)?;

    let ok_arcade = format!(
        r#"<script type="module" data-note="a > b" src="/assets/arcade/boot.js?v=0123456789ab" integrity="{js_sri}" crossorigin="anonymous" data-game-id="1" data-wasm-url="/assets/arcade/pn_arcade.wasm" data-wasm-integrity="{wasm_sri}"></script>"#
    );
    assert!(verify_arcade_script_tag(&base, "play/demo/index.html", &ok_arcade, "1").is_ok());

    for bad in [
        // Swapped integrity attributes (catches parse_str_attr("integrity=\"") collision).
        format!(
            r#"<script type="module" src="/assets/arcade/boot.js" data-wasm-integrity="{js_sri}" integrity="{wasm_sri}" crossorigin="anonymous" data-game-id="1" data-wasm-url="/assets/arcade/pn_arcade.wasm"></script>"#
        ),
        // External, protocol-relative, and Cf invisible-format script/WASM URLs.
        format!(
            r#"<script type="module" src="https://evil.example/assets/arcade/boot.js" integrity="{js_sri}" crossorigin="anonymous" data-game-id="1" data-wasm-url="/assets/arcade/pn_arcade.wasm" data-wasm-integrity="{wasm_sri}"></script>"#
        ),
        format!(
            r#"<script type="module" src="/assets/arcade/boot.js" integrity="{js_sri}" crossorigin="anonymous" data-game-id="1" data-wasm-url="//evil.example/assets/arcade/pn_arcade.wasm" data-wasm-integrity="{wasm_sri}"></script>"#
        ),
        format!(
            "<script type=\"module\" src=\"/assets/arcade/boot.js\u{1BCA0}\" integrity=\"{js_sri}\" crossorigin=\"anonymous\" data-game-id=\"1\" data-wasm-url=\"/assets/arcade/pn_arcade.wasm\" data-wasm-integrity=\"{wasm_sri}\"></script>"
        ),
        // Event handlers (standard, HTML5 `/` tag-name delimiter, mid-tag `/`, and after quoted `>`).
        format!(
            r#"<script type="module" onload="x" src="/assets/arcade/boot.js" integrity="{js_sri}" crossorigin="anonymous" data-game-id="1" data-wasm-url="/assets/arcade/pn_arcade.wasm" data-wasm-integrity="{wasm_sri}"></script>"#
        ),
        format!(
            r#"<script/onload="x" type="module" src="/assets/arcade/boot.js" integrity="{js_sri}" crossorigin="anonymous" data-game-id="1" data-wasm-url="/assets/arcade/pn_arcade.wasm" data-wasm-integrity="{wasm_sri}"></script>"#
        ),
        format!(
            r#"<script type="module" src="/assets/arcade/boot.js" /onload="x" integrity="{js_sri}" crossorigin="anonymous" data-game-id="1" data-wasm-url="/assets/arcade/pn_arcade.wasm" data-wasm-integrity="{wasm_sri}"></script>"#
        ),
        format!(
            r#"<script type="module" data-note=">" onload="x" src="/assets/arcade/boot.js" integrity="{js_sri}" crossorigin="anonymous" data-game-id="1" data-wasm-url="/assets/arcade/pn_arcade.wasm" data-wasm-integrity="{wasm_sri}"></script>"#
        ),
        // Duplicate `src` smuggled via `/` tag-name delimiter.
        format!(
            r#"<script/src="https://evil.example/x.js" type="module" src="/assets/arcade/boot.js" integrity="{js_sri}" crossorigin="anonymous" data-game-id="1" data-wasm-url="/assets/arcade/pn_arcade.wasm" data-wasm-integrity="{wasm_sri}"></script>"#
        ),
        // Attribute-value substring spoofing.
        format!(
            r#"<script data-spoof='type="module" crossorigin="anonymous" data-game-id="1"' src="/assets/arcade/boot.js" integrity="{js_sri}" data-wasm-url="/assets/arcade/pn_arcade.wasm" data-wasm-integrity="{wasm_sri}"></script>"#
        ),
    ] {
        assert!(
            verify_arcade_script_tag(&base, "play/demo/index.html", &bad, "1").is_err(),
            "arcade must reject: {bad}"
        );
    }

    for bad_isl in [
        format!(
            r#"<script type="module" data-island="studio" src="https://evil.example/{isl_js}" integrity="{js_sri}" crossorigin="anonymous" data-wasm-url="/{isl_wasm}" data-wasm-integrity="{wasm_sri}"></script>"#
        ),
        format!(
            r#"<script data-spoof='type="module" data-island="studio" crossorigin="anonymous"' src="/{isl_js}" integrity="{js_sri}" data-wasm-url="/{isl_wasm}" data-wasm-integrity="{wasm_sri}"></script>"#
        ),
        format!(
            r#"<script/onload="x" type="module" data-island="studio" src="/{isl_js}" integrity="{js_sri}" crossorigin="anonymous" data-wasm-url="/{isl_wasm}" data-wasm-integrity="{wasm_sri}"></script>"#
        ),
    ] {
        assert!(
            verify_island_script_tag(&base, "learn/studio/index.html", &bad_isl, isl_js, isl_wasm)
                .is_err(),
            "island must reject: {bad_isl}"
        );
    }

    for bad_flg in [
        format!(
            r#"<script type="module" ontoggle="x" src="/{flg_js}" integrity="{js_sri}" crossorigin="anonymous" data-game-id="1" data-grid="8" data-wasm="/{flg_wasm}" data-wasm-sri="{wasm_sri}"></script>"#
        ),
        format!(
            r#"<script type="module" src="/{flg_js}" integrity="{js_sri}" crossorigin="anonymous" data-game-id="1" data-grid="8" data-wasm="//evil.example/{flg_wasm}" data-wasm-sri="{wasm_sri}"></script>"#
        ),
        format!(
            r#"<script data-spoof='type="module" crossorigin="anonymous" data-game-id="1" data-grid="8"' src="/{flg_js}" integrity="{js_sri}" data-wasm="/{flg_wasm}" data-wasm-sri="{wasm_sri}"></script>"#
        ),
    ] {
        assert!(
            verify_flagship_script_tag(
                &base,
                "play/skyrail/index.html",
                &bad_flg,
                flg_js,
                flg_wasm,
                "1",
                "8"
            )
            .is_err(),
            "flagship must reject: {bad_flg}"
        );
    }

    let _ = fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn external_assets_internal_links_and_img_dims_enforce_protocol_rel_srcset_traversal_and_symlinks()
-> Result<(), SiteError> {
    // Protocol-relative, leading-whitespace, and multi-candidate srcset external URLs fail.
    for bad in [
        r#"<script src="//evil.example/x.js"></script>"#,
        r#"<img src=" https://evil.example/x.png">"#,
        r#"<img srcset="/local.png 1x, https://evil.example/x.png 2x">"#,
        r#"<img srcset="/local.png 1x, //evil.example/x.png 2x">"#,
    ] {
        assert!(
            check_external_assets("index.html", bad).is_err(),
            "must reject external asset: {bad}"
        );
    }
    assert!(check_external_assets("index.html", r#"<img srcset="/a.png 1x, /b.png 2x">"#).is_ok());

    let base = std::env::temp_dir().join(format!("pn-site-links-hardening-{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base)?;
    fs::write(base.join("index.html"), b"ok")?;

    // Quote-embedded '>' inside alt attribute must not break img dimension check, while
    // spoofed data-width/data-height must not satisfy width/height.
    assert!(
        check_img_dimensions(
            "index.html",
            &base,
            r#"<img alt="a > b" width="640" height="360" src="/assets/missing.png">"#,
            ""
        )
        .is_ok()
    );
    assert!(
        check_img_dimensions(
            "index.html",
            &base,
            r#"<img data-width="640" data-height="360" src="/assets/missing.png">"#,
            ""
        )
        .is_err()
    );

    // Traversal and protocol-relative internal links must be counted as broken.
    let mut broken = 0usize;
    check_internal_links(
        &base,
        "index.html",
        r#"<a href="/../../etc/passwd">t</a><a href="//evil.example/x">p</a>"#,
        "",
        &mut broken,
    )?;
    assert_eq!(broken, 2);

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let outside = base.join("outside.html");
        fs::write(&outside, b"secret")?;
        symlink(&outside, base.join("sym.html"))?;
        let mut sym_broken = 0usize;
        check_internal_links(
            &base,
            "index.html",
            r#"<a href="/sym.html">sym</a>"#,
            "",
            &mut sym_broken,
        )?;
        assert_eq!(sym_broken, 1);
    }

    let _ = fs::remove_dir_all(&base);
    Ok(())
}

#[test]
fn v31_polish_invariants_hold() {
    let base_css = include_str!("../../../assets/tokens/base.css");
    assert!(base_css.contains("--nx-p-acc-l: #0369A1;"));
    assert!(base_css.contains("--nx-p-acc-d: #38BDF8;"));
    assert!(base_css.contains("--nx-p-bg-d: #07101C;"));
    assert!(!base_css.contains(".brand-link img { width: 24px; height: 24px; display: block; }"));
    assert!(!base_css.contains(".home-band:first-child"));
    assert!(!base_css.contains("backdrop-filter"));
    assert!(base_css.contains(".pf-switcher"));
    let nx_sha = sha256_hex(pn_web::NX_COMPONENTS_CSS.as_bytes());
    assert_eq!(nx_sha, EXPECTED_NX_CSS_SHA256);
    assert!(!pn_web::NX_COMPONENTS_CSS.contains("999px"));
    assert!(pn_web::NX_COMPONENTS_CSS.contains(".ed-stage-bar::before"));
}
