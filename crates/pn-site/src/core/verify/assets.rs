//! Font, stylesheet, and script tag checks.

use super::*;

pub(super) fn verify_webfonts_and_css_urls(out_dir: &Path, css: &str) -> Result<(), SiteError> {
    let fonts_dir = out_dir.join("assets/fonts");
    let brand_dir = out_dir.join("assets/brand");
    let mut rest = css;
    while let Some(idx) = rest.find("url(") {
        let after = &rest[idx + 4..];
        let Some(end) = after.find(')') else {
            break;
        };
        let raw = after[..end].trim().trim_matches('\'').trim_matches('"');
        if let Some(rel) = raw.strip_prefix("./fonts/") {
            if rel.is_empty() || rel.contains("..") || rel.contains('/') || rel.contains('\\') {
                return Err(SiteError::SecurityViolation(format!(
                    "Unsafe CSS webfont URL '{raw}'."
                )));
            }
            let target = fonts_dir.join(rel);
            if !target.is_file() {
                return Err(SiteError::BrokenLink(format!(
                    "CSS references missing webfont '{raw}'."
                )));
            }
            let bytes = fs::read(&target)?;
            if !bytes.starts_with(b"wOFF") {
                return Err(SiteError::SecurityViolation(format!(
                    "Webfont '{raw}' does not have WOFF 1.0 magic header."
                )));
            }
        } else if let Some(rel) = raw
            .strip_prefix("brand/")
            .or_else(|| raw.strip_prefix("./brand/"))
        {
            if rel.is_empty() || rel.contains("..") || rel.contains('/') || rel.contains('\\') {
                return Err(SiteError::SecurityViolation(format!(
                    "Unsafe CSS brand asset URL '{raw}'."
                )));
            }
            let target = brand_dir.join(rel);
            if !target.is_file() {
                return Err(SiteError::BrokenLink(format!(
                    "CSS references missing brand asset '{raw}'."
                )));
            }
            if rel.to_ascii_lowercase().ends_with(".svg") {
                let bytes = read_regular_file_capped(&target, 3 * 1024)?;
                let text = String::from_utf8_lossy(&bytes)
                    .to_ascii_lowercase()
                    .replace("xmlns=\"http://www.w3.org/2000/svg\"", "")
                    .replace("xmlns='http://www.w3.org/2000/svg'", "");
                if text.contains("<script")
                    || text.contains("data:")
                    || text.contains("http://")
                    || text.contains("https://")
                {
                    return Err(SiteError::SecurityViolation(format!(
                        "CSS SVG backdrop '{raw}' contains forbidden script, data:, or external URL."
                    )));
                }
            }
        }
        rest = &after[end + 1..];
    }
    if fonts_dir.is_dir() {
        let mut total = 0u64;
        for entry in fs::read_dir(&fonts_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("woff") {
                let bytes = fs::read(&path)?;
                if !bytes.starts_with(b"wOFF") {
                    return Err(SiteError::SecurityViolation(format!(
                        "Webfont '{}' does not have WOFF 1.0 magic header.",
                        path.display()
                    )));
                }
                total = total.saturating_add(bytes.len() as u64);
            }
        }
        if total > crate::core::webfont::MAX_WEBFONT_TOTAL_BYTES {
            return Err(SiteError::BudgetExceeded(format!(
                "assets/fonts/ total {total} B exceeds {} B cap.",
                crate::core::webfont::MAX_WEBFONT_TOTAL_BYTES
            )));
        }
    }
    Ok(())
}

pub(super) fn verify_content_addressed_asset(
    out_dir: &Path,
    rel: &str,
    dir_prefix: &str,
    suffix: &str,
    gzip_cap: usize,
) -> Result<(), SiteError> {
    let name = rel
        .strip_prefix(dir_prefix)
        .ok_or_else(|| SiteError::SecurityViolation(format!("Bad asset path '{rel}'.")))?;
    let prefix = name
        .strip_suffix(suffix)
        .ok_or_else(|| SiteError::SecurityViolation(format!("Bad asset suffix '{rel}'.")))?;
    if prefix.len() != 12 || !prefix.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(SiteError::SecurityViolation(format!(
            "Asset '{rel}' must use a 12-hex content-address prefix."
        )));
    }
    let bytes = read_regular_file_capped(&out_dir.join(rel), MAX_VERIFY_ASSET_BYTES)?;
    let actual = crate::core::edge::sha256_hex12(&bytes);
    if prefix != actual {
        return Err(SiteError::SecurityViolation(format!(
            "Asset content-address mismatch for '{rel}': filename has '{prefix}', SHA-256 is '{actual}'."
        )));
    }
    let gz = deterministic_gzip_len(&bytes)?;
    if gz > gzip_cap {
        return Err(SiteError::BudgetExceeded(format!(
            "Asset '{rel}' gzip {gz} B exceeds {gzip_cap} B cap."
        )));
    }
    Ok(())
}

pub(super) fn verify_top_level_css_assets(
    out_dir: &Path,
    require_flagship: bool,
) -> Result<Vec<CssAssetEntry>, SiteError> {
    let assets_dir = out_dir.join("assets");
    if !is_real_dir(&assets_dir) {
        if require_flagship {
            return Err(SiteError::SecurityViolation(
                "Flagship mode enabled but assets/ directory is missing.".to_owned(),
            ));
        }
        return Ok(Vec::new());
    }
    let mut entries = Vec::new();
    for entry in fs::read_dir(&assets_dir)? {
        if entries.len() >= MAX_VERIFY_SCAN_ENTRIES {
            return Err(SiteError::BudgetExceeded(format!(
                "assets/ directory '{}' exceeded {MAX_VERIFY_SCAN_ENTRIES} entries.",
                assets_dir.display()
            )));
        }
        entries.push(entry?);
    }
    entries.sort_by_key(|e| e.file_name());

    let mut css_assets = Vec::new();
    let mut seen_keyframes = BTreeSet::new();
    let mut found_flagship = false;
    let mut nx_count = 0usize;
    for entry in entries {
        let path = entry.path();
        let meta = fs::symlink_metadata(&path)?;
        if crate::is_symlink_or_reparse(&meta) || !meta.file_type().is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        if !name.ends_with(".css") {
            continue;
        }
        let Some((stem, file_hash)) = crate::core::url::split_hashed_css_filename(name) else {
            return Err(SiteError::SecurityViolation(format!(
                "Top-level CSS asset 'assets/{name}' must use immutable <stem>.<sha12>.css naming."
            )));
        };
        let bytes = read_regular_file_capped(&path, MAX_VERIFY_TEXT_BYTES)?;
        let css = String::from_utf8(bytes).map_err(|e| {
            SiteError::InvalidInput(format!("file '{}' is not valid UTF-8: {e}", path.display()))
        })?;
        let digest = sha256_hex(css.as_bytes());
        if &digest[..12] != file_hash {
            return Err(SiteError::SecurityViolation(format!(
                "CSS asset 'assets/{name}' content-address mismatch: filename has '{file_hash}', SHA-256 is '{}'.",
                &digest[..12]
            )));
        }
        let gz_len = deterministic_gzip_len(css.as_bytes())?;
        if stem == "themes" {
            return Err(SiteError::SecurityViolation(format!(
                "assets/{name} is forbidden: themes.<sha12>.css was removed in editorial-v2."
            )));
        }
        if stem == "site" && gz_len > SITE_CSS_GZIP_HARD_CAP {
            return Err(SiteError::BudgetExceeded(format!(
                "assets/{name} gzip size {gz_len} B exceeds {SITE_CSS_GZIP_HARD_CAP} B cap."
            )));
        }
        if stem == "interactive" && gz_len > NX_CSS_GZIP_HARD_CAP {
            return Err(SiteError::BudgetExceeded(format!(
                "assets/{name} gzip size {gz_len} B exceeds {NX_CSS_GZIP_HARD_CAP} B cap."
            )));
        }
        if stem == "nx" {
            nx_count += 1;
            if digest != EXPECTED_NX_CSS_SHA256 {
                return Err(SiteError::SecurityViolation(format!(
                    "assets/{name} SHA-256 mismatch: expected '{EXPECTED_NX_CSS_SHA256}', got '{digest}'."
                )));
            }
            if gz_len > NX_CSS_GZIP_HARD_CAP {
                return Err(SiteError::BudgetExceeded(format!(
                    "assets/{name} gzip size {gz_len} B exceeds {NX_CSS_GZIP_HARD_CAP} B cap."
                )));
            }
        }
        if stem == "flagship" {
            found_flagship = true;
            if gz_len > FLAGSHIP_CSS_GZIP_HARD_CAP {
                return Err(SiteError::BudgetExceeded(format!(
                    "assets/{name} gzip size {gz_len} B exceeds {FLAGSHIP_CSS_GZIP_HARD_CAP} B cap."
                )));
            }
        }
        check_duplicate_keyframes_into(&path, &css, &mut seen_keyframes)?;
        verify_webfonts_and_css_urls(out_dir, &css)?;
        if stem == "site" {
            for legacy in [
                ".ade-stage",
                ".ade-topbar",
                ".ade-tab",
                ".ade-pane",
                ".stage-frame",
                ".btn--primary",
                ".cli-strip-lbl",
                ".cli-label",
            ] {
                if css.contains(legacy) {
                    return Err(SiteError::InvalidInput(format!(
                        "assets/{name} contains legacy selector '{legacy}'."
                    )));
                }
            }
            for banned in [
                "Sharbh Mono Nerd Font",
                "Sharbh Nerd Font",
                "backdrop-filter",
                "foundry-hero.jpg",
            ] {
                if css.contains(banned) {
                    return Err(SiteError::SecurityViolation(format!(
                        "assets/{name} contains banned Tier-1 token '{banned}'."
                    )));
                }
            }
            for token in css.split(|c: char| !c.is_ascii_alphanumeric() && c != '-') {
                if token.eq_ignore_ascii_case("serif") {
                    return Err(SiteError::SecurityViolation(format!(
                        "assets/{name} contains banned standalone 'serif' font keyword."
                    )));
                }
            }
        }
        css_assets.push(CssAssetEntry {
            path: format!("assets/{name}"),
            raw_bytes: css.len() as u64,
            gzip_bytes: gz_len as u64,
            sha256: digest,
        });
    }
    if nx_count != 1 {
        return Err(SiteError::SecurityViolation(format!(
            "Expected exactly 1 hashed assets/nx.<sha12>.css, found {nx_count}."
        )));
    }
    if require_flagship && !found_flagship {
        return Err(SiteError::SecurityViolation(
            "Flagship mode enabled but hashed assets/flagship.<sha12>.css is missing.".to_owned(),
        ));
    }
    css_assets.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(css_assets)
}

pub(super) fn verify_flagship_script_tag(
    out_dir: &Path,
    rel_out: &str,
    html: &str,
    js_rel: &str,
    wasm_rel: &str,
    expected_gid: &str,
    expected_grid: &str,
) -> Result<(), SiteError> {
    let no_ld = strip_and_verify_json_ld(Path::new(rel_out), html)?;
    let html = no_ld.as_str();
    let lower = html.to_ascii_lowercase();
    let count = lower.matches("<script").count();
    if count != 1 {
        return Err(SiteError::SecurityViolation(format!(
            "{rel_out}: expected 1 <script> tag on flagship page, found {count}."
        )));
    }
    let start = lower.find("<script").unwrap_or(0);
    let end_open = find_html_tag_end(&html[start..])
        .ok_or_else(|| SiteError::SecurityViolation("Unclosed <script> tag.".to_owned()))?;
    let tag = &html[start..start + end_open + 1];
    let after_open = &html[start + end_open + 1..];
    let Some(close_idx) = after_open.to_ascii_lowercase().find("</script>") else {
        return Err(SiteError::SecurityViolation(
            "Missing </script> closing tag on flagship page.".to_owned(),
        ));
    };
    if !after_open[..close_idx].trim().is_empty() {
        return Err(SiteError::SecurityViolation(
            "Flagship <script> tag must have an empty body.".to_owned(),
        ));
    }
    if extract_tag_attr(tag, "type").as_deref() != Some("module") {
        return Err(SiteError::SecurityViolation(
            "Flagship <script> tag missing 'type=\"module\"'.".to_owned(),
        ));
    }
    if extract_tag_attr(tag, "crossorigin").as_deref() != Some("anonymous") {
        return Err(SiteError::SecurityViolation(
            "Flagship <script> tag missing 'crossorigin=\"anonymous\"'.".to_owned(),
        ));
    }
    if extract_tag_attr(tag, "data-game-id").as_deref() != Some(expected_gid) {
        return Err(SiteError::SecurityViolation(format!(
            "{rel_out}: flagship <script> tag missing 'data-game-id=\"{expected_gid}\"'."
        )));
    }
    if extract_tag_attr(tag, "data-grid").as_deref() != Some(expected_grid) {
        return Err(SiteError::SecurityViolation(format!(
            "{rel_out}: flagship <script> tag missing 'data-grid=\"{expected_grid}\"'."
        )));
    }
    if tag_has_event_handler_attr(tag) {
        return Err(SiteError::SecurityViolation(format!(
            "{rel_out}: flagship <script> tag must not contain event handler attributes."
        )));
    }
    let src = extract_tag_attr(tag, "src")
        .ok_or_else(|| SiteError::SecurityViolation("Missing flagship script src.".to_owned()))?;
    let wasm_url = extract_tag_attr(tag, "data-wasm")
        .ok_or_else(|| SiteError::SecurityViolation("Missing flagship wasm URL.".to_owned()))?;
    if !is_safe_local_asset_url(&src, js_rel) {
        return Err(SiteError::SecurityViolation(format!(
            "Flagship script src '{src}' is unsafe or does not reference '{js_rel}'."
        )));
    }
    if !is_safe_local_asset_url(&wasm_url, wasm_rel) {
        return Err(SiteError::SecurityViolation(format!(
            "Flagship wasm URL '{wasm_url}' is unsafe or does not reference '{wasm_rel}'."
        )));
    }
    let boot_sri = extract_tag_attr(tag, "integrity")
        .ok_or_else(|| SiteError::SecurityViolation("Missing flagship JS integrity.".to_owned()))?;
    let wasm_sri = extract_tag_attr(tag, "data-wasm-sri").ok_or_else(|| {
        SiteError::SecurityViolation("Missing flagship WASM integrity.".to_owned())
    })?;
    if !boot_sri.starts_with("sha256-") {
        return Err(SiteError::SecurityViolation(
            "Flagship <script> tag missing 'integrity=\"sha256-'.".to_owned(),
        ));
    }
    if !wasm_sri.starts_with("sha256-") {
        return Err(SiteError::SecurityViolation(
            "Flagship <script> tag missing 'data-wasm-sri=\"sha256-'.".to_owned(),
        ));
    }
    let expected_boot = crate::core::edge::sha256_sri(&read_regular_file_capped(
        &out_dir.join(js_rel),
        MAX_VERIFY_TEXT_BYTES,
    )?);
    let expected_wasm = crate::core::edge::sha256_sri(&read_regular_file_capped(
        &out_dir.join(wasm_rel),
        MAX_VERIFY_ASSET_BYTES,
    )?);
    if boot_sri != expected_boot {
        return Err(SiteError::SecurityViolation(format!(
            "Flagship JS SRI mismatch: HTML has '{boot_sri}', disk is '{expected_boot}'."
        )));
    }
    if wasm_sri != expected_wasm {
        return Err(SiteError::SecurityViolation(format!(
            "Flagship WASM SRI mismatch: HTML has '{wasm_sri}', disk is '{expected_wasm}'."
        )));
    }
    Ok(())
}

pub(super) fn verify_island_script_tag(
    out_dir: &Path,
    rel_out: &str,
    html: &str,
    js_rel: &str,
    wasm_rel: &str,
) -> Result<(), SiteError> {
    let no_ld = strip_and_verify_json_ld(Path::new(rel_out), html)?;
    let html = no_ld.as_str();
    let lower = html.to_ascii_lowercase();
    let count = lower.matches("<script").count();
    if count != 1 {
        return Err(SiteError::SecurityViolation(format!(
            "{rel_out}: expected exactly 1 <script> tag on studio page, found {count}."
        )));
    }
    let start = lower.find("<script").unwrap_or(0);
    let end_open = find_html_tag_end(&html[start..])
        .ok_or_else(|| SiteError::SecurityViolation("Unclosed <script> tag.".to_owned()))?;
    let tag = &html[start..start + end_open + 1];
    let after_open = &html[start + end_open + 1..];
    let Some(close_idx) = after_open.to_ascii_lowercase().find("</script>") else {
        return Err(SiteError::SecurityViolation(
            "Missing </script> closing tag on studio page.".to_owned(),
        ));
    };
    if !after_open[..close_idx].trim().is_empty() {
        return Err(SiteError::SecurityViolation(
            "Studio <script> tag must have an empty body.".to_owned(),
        ));
    }
    if extract_tag_attr(tag, "type").as_deref() != Some("module") {
        return Err(SiteError::SecurityViolation(
            "Studio <script> tag missing 'type=\"module\"'.".to_owned(),
        ));
    }
    if extract_tag_attr(tag, "data-island").as_deref() != Some("studio") {
        return Err(SiteError::SecurityViolation(
            "Studio <script> tag missing 'data-island=\"studio\"'.".to_owned(),
        ));
    }
    if extract_tag_attr(tag, "crossorigin").as_deref() != Some("anonymous") {
        return Err(SiteError::SecurityViolation(
            "Studio <script> tag missing 'crossorigin=\"anonymous\"'.".to_owned(),
        ));
    }
    if tag_has_event_handler_attr(tag) {
        return Err(SiteError::SecurityViolation(format!(
            "{rel_out}: studio <script> tag must not contain event handler attributes."
        )));
    }
    let src = extract_tag_attr(tag, "src")
        .ok_or_else(|| SiteError::SecurityViolation("Missing studio script src.".to_owned()))?;
    let wasm_url = extract_tag_attr(tag, "data-wasm-url")
        .ok_or_else(|| SiteError::SecurityViolation("Missing studio wasm URL.".to_owned()))?;
    if !is_safe_local_asset_url(&src, js_rel) {
        return Err(SiteError::SecurityViolation(format!(
            "Studio script src '{src}' is unsafe or does not reference '{js_rel}'."
        )));
    }
    if !is_safe_local_asset_url(&wasm_url, wasm_rel) {
        return Err(SiteError::SecurityViolation(format!(
            "Studio wasm URL '{wasm_url}' is unsafe or does not reference '{wasm_rel}'."
        )));
    }
    let boot_sri = extract_tag_attr(tag, "integrity")
        .ok_or_else(|| SiteError::SecurityViolation("Missing studio JS integrity.".to_owned()))?;
    let wasm_sri = extract_tag_attr(tag, "data-wasm-integrity")
        .ok_or_else(|| SiteError::SecurityViolation("Missing studio WASM integrity.".to_owned()))?;
    if !boot_sri.starts_with("sha256-") {
        return Err(SiteError::SecurityViolation(
            "Studio <script> tag missing 'integrity=\"sha256-'.".to_owned(),
        ));
    }
    if !wasm_sri.starts_with("sha256-") {
        return Err(SiteError::SecurityViolation(
            "Studio <script> tag missing 'data-wasm-integrity=\"sha256-'.".to_owned(),
        ));
    }
    let expected_boot = crate::core::edge::sha256_sri(&read_regular_file_capped(
        &out_dir.join(js_rel),
        MAX_VERIFY_TEXT_BYTES,
    )?);
    let expected_wasm = crate::core::edge::sha256_sri(&read_regular_file_capped(
        &out_dir.join(wasm_rel),
        MAX_VERIFY_ASSET_BYTES,
    )?);
    if boot_sri != expected_boot {
        return Err(SiteError::SecurityViolation(format!(
            "Studio JS SRI mismatch: HTML has '{boot_sri}', disk is '{expected_boot}'."
        )));
    }
    if wasm_sri != expected_wasm {
        return Err(SiteError::SecurityViolation(format!(
            "Studio WASM SRI mismatch: HTML has '{wasm_sri}', disk is '{expected_wasm}'."
        )));
    }
    Ok(())
}

pub(super) fn verify_arcade_script_tag(
    out_dir: &Path,
    rel_out: &str,
    html: &str,
    expected_gid: &str,
) -> Result<(), SiteError> {
    let no_ld = strip_and_verify_json_ld(Path::new(rel_out), html)?;
    let html = no_ld.as_str();
    let lower = html.to_ascii_lowercase();
    let count = lower.matches("<script").count();
    if count != 1 {
        return Err(SiteError::SecurityViolation(format!(
            "{rel_out}: expected exactly 1 <script> tag on arcade page, found {count}."
        )));
    }
    let start = lower.find("<script").unwrap_or(0);
    let end_open = find_html_tag_end(&html[start..])
        .ok_or_else(|| SiteError::SecurityViolation("Unclosed <script> tag.".to_owned()))?;
    let tag = &html[start..start + end_open + 1];
    let after_open = &html[start + end_open + 1..];
    let Some(close_idx) = after_open.to_ascii_lowercase().find("</script>") else {
        return Err(SiteError::SecurityViolation(
            "Missing </script> closing tag on arcade page.".to_owned(),
        ));
    };
    if !after_open[..close_idx].trim().is_empty() {
        return Err(SiteError::SecurityViolation(
            "Arcade <script> tag must have an empty body.".to_owned(),
        ));
    }
    if extract_tag_attr(tag, "type").as_deref() != Some("module") {
        return Err(SiteError::SecurityViolation(
            "Arcade <script> tag missing 'type=\"module\"'.".to_owned(),
        ));
    }
    if extract_tag_attr(tag, "crossorigin").as_deref() != Some("anonymous") {
        return Err(SiteError::SecurityViolation(
            "Arcade <script> tag missing 'crossorigin=\"anonymous\"'.".to_owned(),
        ));
    }
    if extract_tag_attr(tag, "data-game-id").as_deref() != Some(expected_gid) {
        return Err(SiteError::SecurityViolation(format!(
            "{rel_out}: missing expected 'data-game-id=\"{expected_gid}\"'."
        )));
    }
    if tag_has_event_handler_attr(tag) {
        return Err(SiteError::SecurityViolation(format!(
            "{rel_out}: arcade <script> tag must not contain event handler attributes."
        )));
    }
    let src = extract_tag_attr(tag, "src")
        .ok_or_else(|| SiteError::SecurityViolation("Missing arcade script src.".to_owned()))?;
    let wasm_url = extract_tag_attr(tag, "data-wasm-url")
        .ok_or_else(|| SiteError::SecurityViolation("Missing arcade wasm URL.".to_owned()))?;
    if !is_safe_local_asset_url(&src, ARCADE_BOOT_REL) {
        return Err(SiteError::SecurityViolation(format!(
            "Arcade script src '{src}' is unsafe or does not reference '{ARCADE_BOOT_REL}'."
        )));
    }
    if !is_safe_local_asset_url(&wasm_url, ARCADE_WASM_REL) {
        return Err(SiteError::SecurityViolation(format!(
            "Arcade wasm URL '{wasm_url}' is unsafe or does not reference '{ARCADE_WASM_REL}'."
        )));
    }
    let boot_sri = extract_tag_attr(tag, "integrity")
        .ok_or_else(|| SiteError::SecurityViolation("Missing boot.js integrity.".to_owned()))?;
    let wasm_sri = extract_tag_attr(tag, "data-wasm-integrity").ok_or_else(|| {
        SiteError::SecurityViolation("Missing pn_arcade.wasm integrity.".to_owned())
    })?;
    if !boot_sri.starts_with("sha256-") {
        return Err(SiteError::SecurityViolation(
            "Arcade <script> tag missing 'integrity=\"sha256-'.".to_owned(),
        ));
    }
    if !wasm_sri.starts_with("sha256-") {
        return Err(SiteError::SecurityViolation(
            "Arcade <script> tag missing 'data-wasm-integrity=\"sha256-'.".to_owned(),
        ));
    }
    let expected_boot = crate::core::edge::sha256_sri(&read_regular_file_capped(
        &out_dir.join(ARCADE_BOOT_REL),
        MAX_VERIFY_TEXT_BYTES,
    )?);
    let expected_wasm = crate::core::edge::sha256_sri(&read_regular_file_capped(
        &out_dir.join(ARCADE_WASM_REL),
        MAX_VERIFY_ASSET_BYTES,
    )?);
    if boot_sri != expected_boot {
        return Err(SiteError::SecurityViolation(format!(
            "boot.js SRI mismatch: HTML has '{boot_sri}', disk is '{expected_boot}'."
        )));
    }
    if wasm_sri != expected_wasm {
        return Err(SiteError::SecurityViolation(format!(
            "pn_arcade.wasm SRI mismatch: HTML has '{wasm_sri}', disk is '{expected_wasm}'."
        )));
    }
    Ok(())
}
