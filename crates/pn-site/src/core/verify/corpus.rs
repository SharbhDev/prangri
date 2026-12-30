//! Corpus, header, and redirect checks.

use super::*;

pub(super) fn verify_corpus_propagation(repo_root: &Path, out_dir: &Path) -> Result<(), SiteError> {
    if !repo_root.join("design").is_dir() {
        return Ok(());
    }
    for subdir in [
        "design",
        "specs",
        "adr",
        "principles",
        "features",
        "research",
        "learn",
    ] {
        let dir = repo_root.join(subdir);
        if !dir.is_dir() {
            continue;
        }
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.ends_with(".md") || name.eq_ignore_ascii_case("README.md") {
                continue;
            }
            let stem = name.trim_end_matches(".md");
            let emitted = out_dir
                .join("docs")
                .join(subdir)
                .join(stem)
                .join("index.html");
            if !emitted.is_file() {
                return Err(SiteError::InvalidInput(format!(
                    "Missing propagated doc route for '{subdir}/{name}' ({}).",
                    emitted.display()
                )));
            }
        }
    }
    let dossiers_dir = repo_root.join("dossiers");
    if dossiers_dir.is_dir() {
        for entry in fs::read_dir(&dossiers_dir)? {
            let entry = entry?;
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            let slug = if path.is_dir() && path.join("README.md").is_file() {
                name
            } else if path.is_file() && name == "sources.md" {
                "sources".to_owned()
            } else {
                continue;
            };
            let emitted = out_dir.join("docs/dossiers").join(&slug).join("index.html");
            if !emitted.is_file() {
                return Err(SiteError::InvalidInput(format!(
                    "Missing propagated dossier route for 'dossiers/{slug}' ({}).",
                    emitted.display()
                )));
            }
        }
    }
    for (subdir, prefix) in [("plan/epics", "epic"), ("plan/tasks", "task")] {
        let dir = repo_root.join(subdir);
        if !dir.is_dir() {
            continue;
        }
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.ends_with(".md") {
                continue;
            }
            let stem = name.trim_end_matches(".md");
            let emitted = out_dir
                .join("docs/plan")
                .join(format!("{prefix}-{stem}"))
                .join("index.html");
            if !emitted.is_file() {
                return Err(SiteError::InvalidInput(format!(
                    "Missing propagated plan route for '{subdir}/{name}' ({}).",
                    emitted.display()
                )));
            }
        }
    }
    Ok(())
}

pub(super) fn verify_cloudflare_headers_all(
    headers: &str,
    allow_arcade: bool,
    allow_island: bool,
    allow_flagship: bool,
) -> Result<(), SiteError> {
    let mut sections: Vec<(String, Vec<String>)> = Vec::new();
    for line in headers.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if !line.starts_with(' ') && !line.starts_with('\t') {
            sections.push((trimmed.to_owned(), Vec::new()));
        } else if let Some((_, lines)) = sections.last_mut() {
            lines.push(trimmed.to_owned());
        }
    }
    let global = sections
        .iter()
        .find(|(pat, _)| pat == "/*")
        .map(|(_, l)| l.join("\n"))
        .ok_or_else(|| SiteError::SecurityViolation("_headers missing '/*' section.".to_owned()))?;
    for required in [
        "script-src 'none'",
        "img-src 'self'",
        "media-src 'none'",
        "font-src 'self'",
        "frame-ancestors 'none'",
        "form-action 'none'",
        "Cache-Control: no-cache, must-revalidate",
        "X-Frame-Options: DENY",
        "Cross-Origin-Opener-Policy: same-origin",
        "Strict-Transport-Security: max-age=31536000",
        "bluetooth=()",
    ] {
        if !global.contains(required) {
            return Err(SiteError::SecurityViolation(format!(
                "_headers '/*' missing required directive '{required}'."
            )));
        }
    }
    for forbidden in [
        "script-src 'self'",
        "'unsafe-inline'",
        "'unsafe-eval'",
        "'wasm-unsafe-eval'",
    ] {
        if global.contains(forbidden) {
            return Err(SiteError::SecurityViolation(format!(
                "_headers '/*' must not contain '{forbidden}'."
            )));
        }
    }
    if headers.contains("https://sharbh.dev") {
        return Err(SiteError::SecurityViolation(
            "_headers must remain standalone and must not allow https://sharbh.dev.".to_owned(),
        ));
    }
    if allow_arcade {
        for &(_, pat, _) in ARCADE_ROUTES {
            let (_, lines) = sections.iter().find(|(p, _)| p == pat).ok_or_else(|| {
                SiteError::SecurityViolation(format!("_headers missing '{pat}' section."))
            })?;
            let joined = lines.join("\n");
            for req in [
                "! Content-Security-Policy",
                "'wasm-unsafe-eval'",
                "connect-src 'self'",
                "worker-src 'none'",
                "frame-ancestors 'none'",
            ] {
                if !joined.contains(req) {
                    return Err(SiteError::SecurityViolation(format!(
                        "_headers '{pat}' missing '{req}'."
                    )));
                }
            }
            if joined.contains("blob:") || joined.contains("data:") {
                return Err(SiteError::SecurityViolation(format!(
                    "_headers '{pat}' must not allow blob: or data:."
                )));
            }
            for line in lines {
                if let Some((name, _)) = line.split_once(':')
                    && !name.trim().eq_ignore_ascii_case("content-security-policy")
                {
                    return Err(SiteError::SecurityViolation(format!(
                        "_headers '{pat}' duplicates non-CSP header '{}'.",
                        name.trim()
                    )));
                }
            }
        }
    } else if (!allow_island && !allow_flagship && headers.contains("wasm-unsafe-eval"))
        || ARCADE_ROUTES
            .iter()
            .any(|&(_, pat, _)| sections.iter().any(|(p, _)| p == pat))
    {
        return Err(SiteError::SecurityViolation(
            "Non-arcade _headers must not contain wasm-unsafe-eval or arcade route override."
                .to_owned(),
        ));
    }
    if allow_island {
        let (_, lines) = sections
            .iter()
            .find(|(p, _)| p == ISLAND_HEADER_PAT)
            .ok_or_else(|| {
                SiteError::SecurityViolation(format!(
                    "_headers missing '{ISLAND_HEADER_PAT}' section."
                ))
            })?;
        let joined = lines.join("\n");
        for req in [
            "! Content-Security-Policy",
            "'wasm-unsafe-eval'",
            "connect-src 'self'",
            "worker-src 'none'",
            "frame-ancestors 'none'",
        ] {
            if !joined.contains(req) {
                return Err(SiteError::SecurityViolation(format!(
                    "_headers '{ISLAND_HEADER_PAT}' missing '{req}'."
                )));
            }
        }
        if joined.contains("blob:") || joined.contains("data:") {
            return Err(SiteError::SecurityViolation(format!(
                "_headers '{ISLAND_HEADER_PAT}' must not allow blob: or data:."
            )));
        }
    } else if sections.iter().any(|(p, _)| p == ISLAND_HEADER_PAT) {
        return Err(SiteError::SecurityViolation(format!(
            "Non-island _headers must not contain '{ISLAND_HEADER_PAT}'."
        )));
    }
    let (_, fonts_lines) = sections
        .iter()
        .find(|(p, _)| p == "/assets/fonts/*")
        .ok_or_else(|| {
            SiteError::SecurityViolation("_headers missing '/assets/fonts/*' section.".to_owned())
        })?;
    let fonts_joined = fonts_lines.join("\n");
    if !fonts_joined.contains("! Cache-Control") || !fonts_joined.contains("immutable") {
        return Err(SiteError::SecurityViolation(
            "_headers '/assets/fonts/*' must detach Cache-Control and set immutable.".to_owned(),
        ));
    }
    let (_, islands_lines) = sections
        .iter()
        .find(|(p, _)| p == "/assets/islands/*")
        .ok_or_else(|| {
            SiteError::SecurityViolation("_headers missing '/assets/islands/*' section.".to_owned())
        })?;
    let islands_joined = islands_lines.join("\n");
    if !islands_joined.contains("! Cache-Control") || !islands_joined.contains("immutable") {
        return Err(SiteError::SecurityViolation(
            "_headers '/assets/islands/*' must detach Cache-Control and set immutable.".to_owned(),
        ));
    }
    if allow_flagship {
        for &(_, pat, _, _) in FLAGSHIP_ROUTES {
            let (_, lines) = sections.iter().find(|(p, _)| p == pat).ok_or_else(|| {
                SiteError::SecurityViolation(format!("_headers missing '{pat}' section."))
            })?;
            let joined = lines.join("\n");
            for req in [
                "! Content-Security-Policy",
                "'wasm-unsafe-eval'",
                "connect-src 'self'",
                "worker-src 'none'",
                "frame-ancestors 'none'",
            ] {
                if !joined.contains(req) {
                    return Err(SiteError::SecurityViolation(format!(
                        "_headers '{pat}' missing '{req}'."
                    )));
                }
            }
            if joined.contains("blob:") || joined.contains("data:") {
                return Err(SiteError::SecurityViolation(format!(
                    "_headers '{pat}' must not allow blob: or data:."
                )));
            }
        }
    } else if FLAGSHIP_ROUTES
        .iter()
        .any(|&(_, pat, _, _)| sections.iter().any(|(p, _)| p == pat))
    {
        return Err(SiteError::SecurityViolation(
            "Non-flagship _headers must not contain flagship route override.".to_owned(),
        ));
    }
    Ok(())
}

pub(super) fn verify_redirects_no_static_shadowing(
    redirects: &str,
    html_rels: &[String],
) -> Result<(), SiteError> {
    let mut rules: Vec<(String, String)> = Vec::new();
    for raw in redirects.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 3 {
            continue;
        }
        let source = parts[0];
        let status = parts[2].trim_end_matches('!');
        if (status == "301" || status == "302") && source.starts_with('/') {
            rules.push((source.to_owned(), status.to_owned()));
        }
    }
    for rel in html_rels {
        let norm_rel = rel.trim_start_matches('/');
        let mut routes: Vec<String> = Vec::new();
        if norm_rel == "index.html" {
            routes.push("/".to_owned());
        } else if let Some(dir) = norm_rel.strip_suffix("/index.html") {
            routes.push(format!("/{dir}/"));
            routes.push(format!("/{dir}"));
        } else if let Some(stem) = norm_rel.strip_suffix(".html") {
            routes.push(format!("/{norm_rel}"));
            routes.push(format!("/{stem}"));
        } else {
            routes.push(format!("/{norm_rel}"));
        }
        for (source, status) in &rules {
            let shadowed = if let Some(prefix_no_star) = source.strip_suffix("/*") {
                let prefix_slash = format!("{prefix_no_star}/");
                routes
                    .iter()
                    .any(|r| r == prefix_no_star || r.starts_with(&prefix_slash))
            } else if let Some((prefix, _)) = source.split_once('*') {
                !prefix.is_empty() && prefix != "/" && routes.iter().any(|r| r.starts_with(prefix))
            } else if source == "/" {
                routes.iter().any(|r| r == "/")
            } else {
                let trimmed = source.trim_end_matches('/');
                let with_slash = format!("{trimmed}/");
                routes.iter().any(|r| r == trimmed || r == &with_slash)
            };
            if shadowed {
                return Err(SiteError::SecurityViolation(format!(
                    "Static file '{norm_rel}' shadows _redirects {status} rule '{source}'."
                )));
            }
        }
    }
    Ok(())
}
