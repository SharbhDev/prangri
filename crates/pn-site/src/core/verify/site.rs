//! Site verification entry points.

use super::*;

pub(super) fn verify_favicons(out_dir: &Path) -> Result<(), SiteError> {
    let cap = crate::core::og::FAVICON_HARD_CAP;
    for rel in [
        "favicon.ico",
        "assets/favicon-32x32.png",
        "assets/apple-touch-icon.png",
    ] {
        let p = out_dir.join(rel);
        if !is_real_file(&p) {
            return Err(SiteError::InvalidInput(format!(
                "Missing required favicon artifact '{rel}'."
            )));
        }
        let bytes = read_regular_file_capped(&p, cap as u64)?;
        if bytes.is_empty() || bytes.len() > cap {
            return Err(SiteError::BudgetExceeded(format!(
                "Favicon '{rel}' size {} B out of range (1..={cap} B).",
                bytes.len()
            )));
        }
        if rel.ends_with(".ico") {
            if bytes.len() <= 22
                || bytes[..8] != [0, 0, 1, 0, 1, 0, 32, 32]
                || !bytes[22..].starts_with(PNG_SIGNATURE)
            {
                return Err(SiteError::InvalidInput(format!(
                    "Favicon '{rel}' missing valid PNG-in-ICO header."
                )));
            }
        } else if !bytes.starts_with(PNG_SIGNATURE) {
            return Err(SiteError::InvalidInput(format!(
                "Favicon '{rel}' has invalid PNG signature."
            )));
        }
    }
    Ok(())
}

pub(super) const OG_CARD_HARD_CAP: usize = 65_536;

pub(super) fn verify_route_og_cards(out_dir: &Path) -> Result<(), SiteError> {
    let og_dir = out_dir.join("assets/og");
    if !is_real_dir(&og_dir) {
        return Err(SiteError::SecurityViolation(
            "OG card directory 'assets/og' must be a regular non-symlink directory.".to_owned(),
        ));
    }
    for name in ["studio.png", "proofs.png"] {
        let p = og_dir.join(name);
        if !is_real_file(&p) {
            return Err(SiteError::InvalidInput(format!(
                "Missing required route OG card 'assets/og/{name}'."
            )));
        }
    }
    for (idx, entry) in fs::read_dir(&og_dir)?.enumerate() {
        if idx >= MAX_VERIFY_SCAN_ENTRIES {
            return Err(SiteError::BudgetExceeded(format!(
                "OG card directory '{}' exceeded {MAX_VERIFY_SCAN_ENTRIES} entries.",
                og_dir.display()
            )));
        }
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("png") {
            continue;
        }
        let bytes = read_regular_file_capped(&path, OG_CARD_HARD_CAP as u64)?;
        if bytes.is_empty() || bytes.len() > OG_CARD_HARD_CAP {
            return Err(SiteError::BudgetExceeded(format!(
                "OG card '{}' size {} B is out of range (1..={OG_CARD_HARD_CAP} B).",
                path.display(),
                bytes.len()
            )));
        }
        if !bytes.starts_with(PNG_SIGNATURE) {
            return Err(SiteError::InvalidInput(format!(
                "OG card '{}' has invalid PNG signature.",
                path.display()
            )));
        }
    }
    Ok(())
}

pub fn verify_site(
    repo_root: &Path,
    out_dir: &Path,
    base_path: &str,
) -> Result<VerifyStats, SiteError> {
    verify_site_with_arcade(repo_root, out_dir, base_path, false)
}

pub fn verify_site_with_arcade(
    repo_root: &Path,
    out_dir: &Path,
    base_path: &str,
    arcade_active: bool,
) -> Result<VerifyStats, SiteError> {
    verify_site_for_target(
        repo_root,
        out_dir,
        base_path,
        arcade_active,
        SiteTarget::Website,
    )
}

pub fn verify_site_for_target(
    repo_root: &Path,
    out_dir: &Path,
    base_path: &str,
    arcade_active: bool,
    target: SiteTarget,
) -> Result<VerifyStats, SiteError> {
    verify_site_full(repo_root, out_dir, base_path, arcade_active, false, target)
}

pub fn verify_site_full(
    repo_root: &Path,
    out_dir: &Path,
    base_path: &str,
    arcade_active: bool,
    island_active: bool,
    target: SiteTarget,
) -> Result<VerifyStats, SiteError> {
    verify_site_all(
        repo_root,
        out_dir,
        base_path,
        arcade_active,
        island_active,
        false,
        target,
    )
}

pub fn verify_site_all(
    repo_root: &Path,
    out_dir: &Path,
    base_path: &str,
    arcade_active: bool,
    island_active: bool,
    flagship_active: bool,
    target: SiteTarget,
) -> Result<VerifyStats, SiteError> {
    let repo_js = count_repo_js_files(repo_root)?;
    if repo_js > 0 {
        return Err(SiteError::SecurityViolation(format!(
            "Repository contains {repo_js} tracked/source .js file(s)."
        )));
    }

    let allow_flagship = target == SiteTarget::Website && flagship_active;
    let mut acc = WalkAcc::default();
    let mut visited = 0usize;
    walk_out(out_dir, out_dir, 0, &mut visited, &mut acc)?;

    let mut island_js_rels = Vec::new();
    let mut island_wasm_rels = Vec::new();
    let mut flagship_js_rels = Vec::new();
    let mut flagship_wasm_rels = Vec::new();
    for rel in &acc.js_files {
        if arcade_active && rel == ARCADE_BOOT_REL {
            continue;
        }
        if island_active && rel.starts_with(ISLAND_PREFIX) && rel.ends_with(ISLAND_JS_SUFFIX) {
            island_js_rels.push(rel.clone());
            continue;
        }
        if allow_flagship && rel.starts_with(FLAGSHIP_PREFIX) && rel.ends_with(FLAGSHIP_JS_SUFFIX) {
            flagship_js_rels.push(rel.clone());
            continue;
        }
        return Err(SiteError::SecurityViolation(format!(
            "Unexpected .js file '{rel}' in static output."
        )));
    }
    let tier1_js_bytes = 0u64;
    for rel in &acc.wasm_files {
        if arcade_active && rel == ARCADE_WASM_REL {
            continue;
        }
        if island_active && rel.starts_with(ISLAND_PREFIX) && rel.ends_with(ISLAND_WASM_SUFFIX) {
            island_wasm_rels.push(rel.clone());
            continue;
        }
        if allow_flagship && rel.starts_with(FLAGSHIP_PREFIX) && rel.ends_with(FLAGSHIP_WASM_SUFFIX)
        {
            flagship_wasm_rels.push(rel.clone());
            continue;
        }
        return Err(SiteError::SecurityViolation(format!(
            "Unexpected .wasm file '{rel}' in static output."
        )));
    }
    let flagship_pair = if allow_flagship {
        if flagship_js_rels.len() != 1 || flagship_wasm_rels.len() != 1 {
            return Err(SiteError::SecurityViolation(format!(
                "Flagship mode expects 1 JS and 1 WASM under {FLAGSHIP_PREFIX}, found js={} wasm={}.",
                flagship_js_rels.len(),
                flagship_wasm_rels.len()
            )));
        }
        let js_rel = flagship_js_rels[0].clone();
        let wasm_rel = flagship_wasm_rels[0].clone();
        verify_content_addressed_asset(
            out_dir,
            &js_rel,
            FLAGSHIP_PREFIX,
            FLAGSHIP_JS_SUFFIX,
            FLAGSHIP_BOOT_JS_GZIP_HARD_CAP,
        )?;
        verify_content_addressed_asset(
            out_dir,
            &wasm_rel,
            FLAGSHIP_PREFIX,
            FLAGSHIP_WASM_SUFFIX,
            FLAGSHIP_WASM_GZIP_HARD_CAP,
        )?;
        Some((js_rel, wasm_rel))
    } else {
        None
    };
    let island_pair = if island_active {
        if island_js_rels.len() != 1 || island_wasm_rels.len() != 1 {
            return Err(SiteError::SecurityViolation(format!(
                "Island mode expects exactly 1 JS and 1 WASM under {ISLAND_PREFIX}, found js={} wasm={}.",
                island_js_rels.len(),
                island_wasm_rels.len()
            )));
        }
        let js_rel = island_js_rels[0].clone();
        let wasm_rel = island_wasm_rels[0].clone();
        verify_content_addressed_asset(
            out_dir,
            &js_rel,
            ISLAND_PREFIX,
            ISLAND_JS_SUFFIX,
            ISLAND_BOOT_JS_GZIP_HARD_CAP,
        )?;
        verify_content_addressed_asset(
            out_dir,
            &wasm_rel,
            ISLAND_PREFIX,
            ISLAND_WASM_SUFFIX,
            ISLAND_WASM_GZIP_HARD_CAP,
        )?;
        Some((js_rel, wasm_rel))
    } else {
        None
    };
    if arcade_active {
        let wasm_path = out_dir.join(ARCADE_WASM_REL);
        let boot_path = out_dir.join(ARCADE_BOOT_REL);
        if !is_real_file(&wasm_path) || !is_real_file(&boot_path) {
            return Err(SiteError::SecurityViolation(
                "Arcade mode enabled but staged assets/arcade/ files are missing.".to_owned(),
            ));
        }
        let wasm_gz = deterministic_gzip_len(&read_regular_file_capped(
            &wasm_path,
            MAX_VERIFY_ASSET_BYTES,
        )?)?;
        let boot_gz = deterministic_gzip_len(&read_regular_file_capped(
            &boot_path,
            MAX_VERIFY_TEXT_BYTES,
        )?)?;
        if wasm_gz > ARCADE_WASM_GZIP_HARD_CAP {
            return Err(SiteError::BudgetExceeded(format!(
                "{ARCADE_WASM_REL} gzip {wasm_gz} B exceeds {ARCADE_WASM_GZIP_HARD_CAP} B cap."
            )));
        }
        if boot_gz > ARCADE_BOOT_JS_GZIP_HARD_CAP {
            return Err(SiteError::BudgetExceeded(format!(
                "{ARCADE_BOOT_REL} gzip {boot_gz} B exceeds {ARCADE_BOOT_JS_GZIP_HARD_CAP} B cap."
            )));
        }
    }
    let js_count = acc.js_files.len();
    let wasm_count = acc.wasm_files.len();
    let total_bytes = acc.total_bytes;
    let html_files = acc.html_files;
    let all_rel_paths = acc.all_rel_paths;

    for rel in &all_rel_paths {
        if rel.contains("brand/drafts/") || rel.contains("brand/social/") {
            return Err(SiteError::SecurityViolation(format!(
                "Forbidden archive asset leaked into output: {rel}"
            )));
        }
        if rel.ends_with(".html")
            || rel.ends_with(".xml")
            || rel.ends_with(".txt")
            || rel.ends_with(".svg")
        {
            let full = out_dir.join(rel);
            let raw = read_regular_file_capped(&full, MAX_VERIFY_TEXT_BYTES)?;
            let text = String::from_utf8_lossy(&raw);
            check_legacy_sharbhdev_urls(rel, &text)?;
        }
        if rel.starts_with("assets/proofs/") && rel.ends_with(".png") {
            let full = out_dir.join(rel);
            let bytes = read_regular_file_capped(&full, PROOF_PNG_HARD_CAP)?;
            if bytes.len() as u64 > PROOF_PNG_HARD_CAP {
                return Err(SiteError::BudgetExceeded(format!(
                    "Proof PNG {rel} ({} B) exceeds {PROOF_PNG_HARD_CAP} B cap.",
                    bytes.len()
                )));
            }
            if !bytes.starts_with(PNG_SIGNATURE) || probe_png_dims(&bytes).is_none() {
                return Err(SiteError::InvalidInput(format!(
                    "Proof PNG {rel} has invalid PNG header."
                )));
            }
        }
    }

    verify_route_og_cards(out_dir)?;
    verify_favicons(out_dir)?;

    let total_cap = match target {
        SiteTarget::Website => WEBSITE_TOTAL_HARD_CAP,
        SiteTarget::GhPages => SITE_TOTAL_HARD_CAP,
    };
    if total_bytes > total_cap {
        return Err(SiteError::BudgetExceeded(format!(
            "Output size {total_bytes} B exceeds {total_cap} B cap."
        )));
    }

    match target {
        SiteTarget::Website => {
            let headers_path = out_dir.join("_headers");
            if !is_real_file(&headers_path) {
                return Err(SiteError::SecurityViolation(
                    "Output missing Cloudflare _headers file.".to_owned(),
                ));
            }
            let headers = read_verify_utf8_capped(&headers_path, MAX_VERIFY_TEXT_BYTES)?;
            verify_cloudflare_headers_all(&headers, arcade_active, island_active, allow_flagship)?;
            let redirects_path = out_dir.join("_redirects");
            if !is_real_file(&redirects_path) {
                return Err(SiteError::SecurityViolation(
                    "Output missing Cloudflare _redirects file.".to_owned(),
                ));
            }
            let redirects = read_verify_utf8_capped(&redirects_path, MAX_VERIFY_TEXT_BYTES)?;
            let html_rels: Vec<String> = html_files
                .iter()
                .map(|p| {
                    p.strip_prefix(out_dir)
                        .unwrap_or(p)
                        .to_string_lossy()
                        .replace('\\', "/")
                })
                .collect();
            verify_redirects_no_static_shadowing(&redirects, &html_rels)?;
        }
        SiteTarget::GhPages => {
            if !is_real_file(&out_dir.join(".nojekyll")) {
                return Err(SiteError::SecurityViolation(
                    "gh-pages output missing .nojekyll file.".to_owned(),
                ));
            }
            if fs::symlink_metadata(out_dir.join("_headers")).is_ok() {
                return Err(SiteError::SecurityViolation(
                    "gh-pages output must not include Cloudflare _headers.".to_owned(),
                ));
            }
        }
    }

    let css_assets = verify_top_level_css_assets(out_dir, allow_flagship)?;

    let mut broken = 0usize;
    let mut max_gzip = 0usize;
    let mut seen_titles: BTreeSet<String> = BTreeSet::new();

    for path in &html_files {
        let bytes = read_regular_file_capped(path, MAX_VERIFY_TEXT_BYTES)?;
        let html = String::from_utf8_lossy(&bytes).into_owned();
        let lower = html.to_ascii_lowercase();
        let rel_out = path
            .strip_prefix(out_dir)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");

        if arcade_active && let Some((_, _, expected_gid)) = arcade_route_meta(&rel_out) {
            verify_arcade_script_tag(out_dir, &rel_out, &html, expected_gid)?;
            if lower.contains("<noscript") {
                return Err(SiteError::SecurityViolation(format!(
                    "{rel_out}: forbidden <noscript> tag; use normal-DOM fallback."
                )));
            }
        } else if let Some((ref js_rel, ref wasm_rel)) = island_pair
            && rel_out == ISLAND_ROUTE_REL
        {
            verify_island_script_tag(out_dir, &rel_out, &html, js_rel, wasm_rel)?;
            if lower.contains("<noscript") {
                return Err(SiteError::SecurityViolation(format!(
                    "{rel_out}: forbidden <noscript> tag; use normal-DOM fallback."
                )));
            }
        } else if let Some((ref js_rel, ref wasm_rel)) = flagship_pair
            && let Some((_, _, gid, grid)) = FLAGSHIP_ROUTES
                .iter()
                .copied()
                .find(|(r, _, _, _)| *r == rel_out)
        {
            verify_flagship_script_tag(out_dir, &rel_out, &html, js_rel, wasm_rel, gid, grid)?;
            if lower.contains("<noscript") {
                return Err(SiteError::SecurityViolation(format!(
                    "{rel_out}: forbidden <noscript> tag; use normal-DOM fallback."
                )));
            }
        } else {
            verify_tier1_no_executable_scripts(Path::new(&rel_out), &html)?;
        }

        for banned in [
            "href=\"javascript:",
            "src=\"javascript:",
            "action=\"javascript:",
            "formaction=\"javascript:",
            "vbscript:",
            "data:text/html",
            "<base",
            "srcdoc=",
            "<iframe",
            "<object",
            "<embed",
            "<applet",
            "style=\"",
            "assets/brand/drafts/",
            "assets/brand/social/",
        ] {
            if lower.contains(banned) {
                return Err(SiteError::SecurityViolation(format!(
                    "{rel_out}: forbidden token '{banned}' detected."
                )));
            }
        }
        if let Some(attr) = find_inline_event_handler(&lower) {
            return Err(SiteError::SecurityViolation(format!(
                "{rel_out}: forbidden inline event handler '{attr}' detected."
            )));
        }

        if target == SiteTarget::GhPages {
            for req in [
                "<meta http-equiv=\"content-security-policy\"",
                "script-src 'none'",
                "<meta name=\"robots\" content=\"noindex",
            ] {
                if !lower.contains(req) {
                    return Err(SiteError::SecurityViolation(format!(
                        "{rel_out}: gh-pages output missing required '{req}'."
                    )));
                }
            }
            if let Some(meta_start) = lower.find("<meta http-equiv=\"content-security-policy\"")
                && let Some(meta_end) = lower[meta_start..].find('>')
                && lower[meta_start..meta_start + meta_end].contains("frame-ancestors")
            {
                return Err(SiteError::SecurityViolation(format!(
                    "{rel_out}: gh-pages meta CSP must not contain 'frame-ancestors'."
                )));
            }
        }

        check_external_assets(&rel_out, &html)?;
        check_pre_ga_html_links(&rel_out, &html)?;
        check_img_dimensions(&rel_out, out_dir, &html, base_path)?;
        check_internal_links(out_dir, &rel_out, &html, base_path, &mut broken)?;
        check_unguarded_emails(&rel_out, &html)?;
        check_m4_selectors_and_hero(&rel_out, &html)?;

        let visible = strip_style_and_svg(&html).to_ascii_lowercase();
        if rel_out == "index.html" {
            check_zone1_terms(&rel_out, &visible)?;
        } else if rel_out == "brand/index.html"
            && let Some(origin_idx) = visible.find("id=\"origin\"")
        {
            let slice = &visible[origin_idx..];
            let end = slice.find("</main>").unwrap_or(slice.len());
            check_zone1_terms("brand/index.html#origin", &slice[..end])?;
        }
        if contains_word_token(&visible, "prx") {
            return Err(SiteError::SecurityViolation(format!(
                "{rel_out}: forbidden legacy prefix 'prx' detected in visible text."
            )));
        }
        for banned_jargon in [
            "goldfish",
            "egm-zoom-out",
            "egm-synthesizer",
            "reviewed via egm",
        ] {
            if visible.contains(banned_jargon) {
                return Err(SiteError::SecurityViolation(format!(
                    "{rel_out}: forbidden internal workflow jargon '{banned_jargon}' detected."
                )));
            }
        }

        let gz_len = deterministic_gzip_len(&bytes)?;
        if gz_len > max_gzip {
            max_gzip = gz_len;
        }
        if rel_out == "reference/index.html" && gz_len > 61_440 {
            return Err(SiteError::BudgetExceeded(format!(
                "{rel_out} gzip size {gz_len} B exceeds 61440 B (60 KiB) cap."
            )));
        }
        if rel_out == "docs/search/index.html" && gz_len > 122_880 {
            return Err(SiteError::BudgetExceeded(format!(
                "{rel_out} gzip size {gz_len} B exceeds 122880 B (120 KiB) cap."
            )));
        }
        if gz_len > PAGE_GZIP_SOFT_WARN && gz_len <= PAGE_GZIP_HARD_CAP {
            eprintln!(
                "WARN: {rel_out} gzip size {gz_len} B exceeds soft target {PAGE_GZIP_SOFT_WARN} B."
            );
        }
        if gz_len > PAGE_GZIP_HARD_CAP {
            return Err(SiteError::BudgetExceeded(format!(
                "{rel_out} gzip size {gz_len} B exceeds {PAGE_GZIP_HARD_CAP} B cap."
            )));
        }

        if rel_out != "404.html"
            && let Some(title) = extract_title(&html)
            && !seen_titles.insert(title.clone())
        {
            return Err(SiteError::InvalidInput(format!(
                "Duplicate <title> '{title}' detected in '{rel_out}'."
            )));
        }
    }

    let llms_path = out_dir.join("llms.txt");
    if is_real_file(&llms_path) {
        let llms = read_verify_utf8_capped(&llms_path, MAX_VERIFY_TEXT_BYTES)?;
        check_pre_ga_markdown_links("llms.txt", &llms)?;
        check_zone1_terms("llms.txt", &llms.to_ascii_lowercase())?;
    }

    if broken > 0 {
        return Err(SiteError::BrokenLink(format!(
            "Found {broken} broken internal link(s)."
        )));
    }

    verify_corpus_propagation(repo_root, out_dir)?;

    Ok(VerifyStats {
        js_file_count: repo_js + js_count,
        wasm_file_count: wasm_count,
        max_page_gzip_bytes: max_gzip,
        total_bytes,
        broken_link_count: broken,
        tier1_js_bytes,
        css_assets,
    })
}
