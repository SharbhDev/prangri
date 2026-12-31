//! Pure-Rust offline `ThemePackV1` (`PNT1`) compiler and verifier (`cargo xtask theme`).

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{Read as _, Write as _};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use pn_core::theme::{
    DesignMetrics, ElevationSpec, PRANGRI_DARK, PRANGRI_LIGHT, PRANGRI_METRICS, ThemePolarity,
    ThemeTokens, ThemeTrustTier, audit_builtin_themes,
};
use pn_core::theme_pack::{
    MAX_THEME_PACK_BYTES, decode_theme_pack_v1, encode_theme_pack_v1, parse_theme_pack_header_v1,
};

const MAX_TOML_BYTES: u64 = 1024 * 1024;
static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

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

fn reject_symlink_ancestors(path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        for ancestor in parent.ancestors() {
            if ancestor.as_os_str().is_empty() || is_system_root_symlink(ancestor) {
                continue;
            }
            match fs::symlink_metadata(ancestor) {
                Ok(meta) => {
                    if crate::is_symlink_or_reparse(&meta) || !meta.file_type().is_dir() {
                        return Err(format!(
                            "refusing symlink or non-directory ancestor {}",
                            ancestor.display()
                        ));
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => {
                    return Err(format!(
                        "failed reading metadata for {}: {e}",
                        ancestor.display()
                    ));
                }
            }
        }
    }
    Ok(())
}

fn reject_non_regular_target(path: &Path) -> Result<(), String> {
    match fs::symlink_metadata(path) {
        Ok(meta) if crate::is_symlink_or_reparse(&meta) || !meta.file_type().is_file() => {
            Err(format!(
                "refusing to overwrite symlink or non-file {}",
                path.display()
            ))
        }
        Ok(_) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!(
            "failed reading metadata for {}: {e}",
            path.display()
        )),
    }
}

fn read_bytes_capped(path: &Path, max_bytes: u64) -> Result<Vec<u8>, String> {
    reject_symlink_ancestors(path)?;
    let meta = fs::symlink_metadata(path)
        .map_err(|e| format!("failed reading metadata for {}: {e}", path.display()))?;
    if crate::is_symlink_or_reparse(&meta) || !meta.file_type().is_file() {
        return Err(format!(
            "refusing symlink or non-regular file {}",
            path.display()
        ));
    }
    if meta.len() > max_bytes {
        return Err(format!(
            "file {} exceeds {max_bytes} B cap ({} B)",
            path.display(),
            meta.len()
        ));
    }
    let file = OpenOptions::new()
        .read(true)
        .open(path)
        .map_err(|e| format!("failed opening {}: {e}", path.display()))?;
    let opened_meta = file
        .metadata()
        .map_err(|e| format!("failed statting opened {}: {e}", path.display()))?;
    if !opened_meta.file_type().is_file() {
        return Err(format!("refusing non-regular file {}", path.display()));
    }
    let mut buf = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut buf)
        .map_err(|e| format!("failed reading {}: {e}", path.display()))?;
    if buf.len() as u64 > max_bytes {
        return Err(format!("file {} exceeds {max_bytes} B cap", path.display()));
    }
    Ok(buf)
}

fn read_utf8_capped(path: &Path, max_bytes: u64) -> Result<String, String> {
    let bytes = read_bytes_capped(path, max_bytes)?;
    String::from_utf8(bytes).map_err(|e| format!("invalid UTF-8 in {}: {e}", path.display()))
}

fn write_atomic_regular(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if path.as_os_str().is_empty() {
        return Err("output path must not be empty".to_owned());
    }
    reject_symlink_ancestors(path)?;
    reject_non_regular_target(path)?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    if !parent.exists() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("failed creating {}: {e}", parent.display()))?;
    }
    reject_symlink_ancestors(path)?;
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("pack");
    let mut created = None;
    for _ in 0..64 {
        let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp = parent.join(format!(".{name}.{}.{seq}.tmp", std::process::id()));
        let mut opts = OpenOptions::new();
        opts.write(true).create_new(true);
        match opts.open(&tmp) {
            Ok(file) => {
                created = Some((tmp, file));
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("failed creating temp {}: {e}", tmp.display())),
        }
    }
    let Some((tmp, mut file)) = created else {
        return Err(format!(
            "failed allocating unique temp file for {} after 64 attempts",
            path.display()
        ));
    };
    let opened_meta = match file.metadata() {
        Ok(m) => m,
        Err(e) => {
            drop(file);
            let _ = fs::remove_file(&tmp);
            return Err(format!("failed statting temp {}: {e}", tmp.display()));
        }
    };
    if !opened_meta.file_type().is_file() {
        drop(file);
        let _ = fs::remove_file(&tmp);
        return Err(format!("refusing non-regular temp file {}", tmp.display()));
    }
    if let Err(e) = file.write_all(bytes).and_then(|()| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(&tmp);
        return Err(format!("failed writing temp {}: {e}", tmp.display()));
    }
    drop(file);
    if let Err(e) = reject_symlink_ancestors(path).and_then(|()| reject_non_regular_target(path)) {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!(
            "failed renaming {} -> {}: {e}",
            tmp.display(),
            path.display()
        )
    })
}

fn strip_comment(line: &str) -> &str {
    let mut in_quotes = false;
    for (idx, ch) in line.char_indices() {
        if ch == '"' {
            in_quotes = !in_quotes;
        } else if ch == '#' && !in_quotes {
            return &line[..idx];
        }
    }
    line
}

fn parse_flat_toml_sections(
    input: &str,
) -> Result<BTreeMap<String, BTreeMap<String, String>>, String> {
    let mut sections: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    let mut current = String::new();
    for (idx, raw) in input.lines().enumerate() {
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        if let Some(sec) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            current = sec.trim().to_owned();
            sections.entry(current.clone()).or_default();
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            return Err(format!("TOML line {}: expected key = value", idx + 1));
        };
        let key = k.trim().to_owned();
        let val = v.trim().trim_matches('"').to_owned();
        sections
            .entry(current.clone())
            .or_default()
            .insert(key, val);
    }
    Ok(sections)
}

fn parse_hex_argb(map: &BTreeMap<String, String>, key: &str) -> Result<u32, String> {
    let raw = map
        .get(key)
        .ok_or_else(|| format!("missing required color key '{key}'"))?;
    let hex = raw
        .trim()
        .strip_prefix('#')
        .ok_or_else(|| format!("invalid hex color for '{key}': '{raw}'"))?;
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!("invalid 6-digit hex color for '{key}': '{raw}'"));
    }
    let rgb = u32::from_str_radix(hex, 16)
        .map_err(|_| format!("invalid hex color for '{key}': '{raw}'"))?;
    Ok(0xFF00_0000 | rgb)
}

fn parse_alpha_bps(map: &BTreeMap<String, String>, key: &str) -> Result<u16, String> {
    let raw = map
        .get(key)
        .ok_or_else(|| format!("missing required alpha key '{key}'"))?;
    let val = raw
        .parse::<f64>()
        .map_err(|_| format!("invalid alpha float for '{key}': '{raw}'"))?;
    if !val.is_finite() || !(0.0..=1.0).contains(&val) {
        return Err(format!("alpha out of range 0..=1 for '{key}': '{raw}'"));
    }
    Ok((val * 10_000.0).round() as u16)
}

fn parse_u16_key(map: &BTreeMap<String, String>, key: &str) -> Result<u16, String> {
    let raw = map
        .get(key)
        .ok_or_else(|| format!("missing required metric key '{key}'"))?;
    raw.parse::<u16>()
        .map_err(|_| format!("invalid u16 for '{key}': '{raw}'"))
}

fn parse_i16_key(map: &BTreeMap<String, String>, key: &str) -> Result<i16, String> {
    let raw = map
        .get(key)
        .ok_or_else(|| format!("missing required metric key '{key}'"))?;
    raw.parse::<i16>()
        .map_err(|_| format!("invalid i16 for '{key}': '{raw}'"))
}

fn build_tokens_from_toml(
    sections: &BTreeMap<String, BTreeMap<String, String>>,
    slug: &str,
) -> Result<ThemeTokens, String> {
    let head = sections
        .get(&format!("themes.{slug}"))
        .ok_or_else(|| format!("missing [themes.{slug}] section"))?;
    let chrome = sections
        .get(&format!("themes.{slug}.chrome"))
        .ok_or_else(|| format!("missing [themes.{slug}.chrome] section"))?;
    let cvd = sections
        .get(&format!("cvd_overlay.{slug}"))
        .ok_or_else(|| format!("missing [cvd_overlay.{slug}] section"))?;
    let polarity = match head.get("polarity").map(String::as_str) {
        Some("dark") => ThemePolarity::Dark,
        Some("light") => ThemePolarity::Light,
        other => return Err(format!("invalid polarity for {slug}: {other:?}")),
    };
    Ok(ThemeTokens {
        polarity,
        bg_canvas: parse_hex_argb(chrome, "bg_canvas")?,
        bg_recessed: parse_hex_argb(chrome, "bg_recessed")?,
        bg_elevated: parse_hex_argb(chrome, "bg_elevated")?,
        bg_overlay: parse_hex_argb(chrome, "bg_overlay")?,
        bg_hover: parse_hex_argb(chrome, "bg_hover")?,
        bg_hover_alpha_bps: parse_alpha_bps(chrome, "bg_hover_alpha")?,
        bg_active: parse_hex_argb(chrome, "bg_active")?,
        bg_active_alpha_bps: parse_alpha_bps(chrome, "bg_active_alpha")?,
        bg_selection: parse_hex_argb(chrome, "bg_selection")?,
        bg_selection_alpha_bps: parse_alpha_bps(chrome, "bg_selection_alpha")?,
        fg_primary: parse_hex_argb(chrome, "fg_primary")?,
        fg_secondary: parse_hex_argb(chrome, "fg_secondary")?,
        fg_muted: parse_hex_argb(chrome, "fg_muted")?,
        fg_inverse: parse_hex_argb(chrome, "fg_inverse")?,
        fg_disabled: parse_hex_argb(chrome, "fg_disabled")?,
        border_subtle: parse_hex_argb(chrome, "border_subtle")?,
        border_default: parse_hex_argb(chrome, "border_default")?,
        border_strong: parse_hex_argb(chrome, "border_strong")?,
        focus_ring: parse_hex_argb(chrome, "focus_ring")?,
        focus_ring_outer: parse_hex_argb(chrome, "focus_ring_outer")?,
        accent_primary: parse_hex_argb(chrome, "accent_primary")?,
        accent_hover: parse_hex_argb(chrome, "accent_hover")?,
        accent_active: parse_hex_argb(chrome, "accent_active")?,
        accent_on_primary: parse_hex_argb(chrome, "accent_on_primary")?,
        status_pass: parse_hex_argb(chrome, "status_pass")?,
        status_warn: parse_hex_argb(chrome, "status_warn")?,
        status_fail: parse_hex_argb(chrome, "status_fail")?,
        status_info: parse_hex_argb(chrome, "status_info")?,
        cvd_status_pass: parse_hex_argb(cvd, "status_pass")?,
        cvd_status_warn: parse_hex_argb(cvd, "status_warn")?,
        cvd_status_fail: parse_hex_argb(cvd, "status_fail")?,
        cvd_status_info: parse_hex_argb(cvd, "status_info")?,
        reduced_motion: false,
        cvd_safe: false,
    })
}

fn build_metrics_from_toml(
    sections: &BTreeMap<String, BTreeMap<String, String>>,
) -> Result<DesignMetrics, String> {
    let typo = sections
        .get("typography.scale")
        .ok_or_else(|| "missing [typography.scale] section".to_owned())?;
    let radii = sections
        .get("radii")
        .ok_or_else(|| "missing [radii] section".to_owned())?;
    let borders = sections
        .get("borders")
        .ok_or_else(|| "missing [borders] section".to_owned())?;
    let elev = sections
        .get("elevation")
        .ok_or_else(|| "missing [elevation] section".to_owned())?;

    let mut elevation = [ElevationSpec {
        offset_y_px: 0,
        spread_px: 0,
        blur_px: 0,
        alpha_bps: 0,
    }; 4];
    for (lvl, slot) in elevation.iter_mut().enumerate() {
        *slot = ElevationSpec {
            offset_y_px: parse_i16_key(elev, &format!("level_{lvl}_offset_y_px"))?,
            spread_px: parse_u16_key(elev, &format!("level_{lvl}_spread_px"))?,
            blur_px: parse_u16_key(elev, &format!("level_{lvl}_blur_px"))?,
            alpha_bps: parse_u16_key(elev, &format!("level_{lvl}_alpha_bps"))?,
        };
    }

    Ok(DesignMetrics {
        display_px: parse_u16_key(typo, "display_px")?,
        line_height_display_px: parse_u16_key(typo, "line_height_display_px")?,
        title_px: parse_u16_key(typo, "title_px")?,
        line_height_title_px: parse_u16_key(typo, "line_height_title_px")?,
        heading_px: parse_u16_key(typo, "heading_px")?,
        line_height_heading_px: parse_u16_key(typo, "line_height_heading_px")?,
        body_px: parse_u16_key(typo, "body_px")?,
        line_height_body_px: parse_u16_key(typo, "line_height_body_px")?,
        caption_px: parse_u16_key(typo, "caption_px")?,
        line_height_caption_px: parse_u16_key(typo, "line_height_caption_px")?,
        code_px: parse_u16_key(typo, "code_px")?,
        line_height_code_px: parse_u16_key(typo, "line_height_code_px")?,
        radius_none_px: parse_u16_key(radii, "none_px")?,
        radius_sm_px: parse_u16_key(radii, "sm_px")?,
        radius_md_px: parse_u16_key(radii, "md_px")?,
        radius_lg_px: parse_u16_key(radii, "lg_px")?,
        radius_pill_px: parse_u16_key(radii, "pill_px")?,
        border_hairline_px: parse_u16_key(borders, "hairline_px")?,
        border_default_px: parse_u16_key(borders, "default_px")?,
        border_focus_px: parse_u16_key(borders, "focus_px")?,
        elevation,
    })
}

fn compile_pack(repo_root: &Path, args: &[String]) -> Result<(), String> {
    let mut in_path: Option<&str> = None;
    let mut out_path: Option<&str> = None;
    let mut tokens_path: Option<&str> = None;
    let mut theme_arg: Option<&str> = None;
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--in" => {
                if in_path.is_some() {
                    return Err("duplicate flag --in".to_owned());
                }
                i += 1;
                in_path = Some(args.get(i).ok_or("missing value for --in")?.as_str());
            }
            "--out" => {
                if out_path.is_some() {
                    return Err("duplicate flag --out".to_owned());
                }
                i += 1;
                out_path = Some(args.get(i).ok_or("missing value for --out")?.as_str());
            }
            "--theme" => {
                if theme_arg.is_some() {
                    return Err("duplicate flag --theme".to_owned());
                }
                i += 1;
                theme_arg = Some(args.get(i).ok_or("missing value for --theme")?.as_str());
            }
            "--tokens" => {
                if tokens_path.is_some() {
                    return Err("duplicate flag --tokens".to_owned());
                }
                i += 1;
                tokens_path = Some(args.get(i).ok_or("missing value for --tokens")?.as_str());
            }
            other => return Err(format!("unknown flag for theme compile: {other}")),
        }
        i += 1;
    }
    let slug = theme_arg.unwrap_or("prangri-dark");
    if slug.is_empty()
        || slug
            .chars()
            .any(|c| c.is_control() || matches!(c, '/' | '\\'))
    {
        return Err(format!("invalid --theme slug: '{slug}'"));
    }
    let in_p = Path::new(in_path.ok_or("theme compile requires --in <theme.toml>")?);
    let out_p = Path::new(out_path.ok_or("theme compile requires --out <pack.pnt1>")?);
    let tok_owned = repo_root.join("brand/tokens.toml");
    let tok_p = tokens_path.map(Path::new).unwrap_or(tok_owned.as_path());

    let theme_raw = read_utf8_capped(in_p, MAX_TOML_BYTES)?;
    let tokens_raw = read_utf8_capped(tok_p, MAX_TOML_BYTES)?;
    let theme_sections = parse_flat_toml_sections(&theme_raw)?;
    let tokens_sections = parse_flat_toml_sections(&tokens_raw)?;
    let tokens = build_tokens_from_toml(&theme_sections, slug)?;
    let metrics = build_metrics_from_toml(&tokens_sections)?;

    let mut buf = Vec::new();
    let hdr = encode_theme_pack_v1(&tokens, &metrics, &mut buf).map_err(|e| e.to_string())?;
    let _ = decode_theme_pack_v1(&buf).map_err(|e| e.to_string())?;
    write_atomic_regular(out_p, &buf)?;
    println!(
        "OK: theme compile wrote {} ({} B, theme={}, fnv1a64=0x{:016x}).",
        out_p.display(),
        buf.len(),
        slug,
        hdr.fnv1a64
    );
    Ok(())
}

fn verify_pack(args: &[String]) -> Result<(), String> {
    if args.len() != 1 {
        return Err("usage: cargo xtask theme verify <pack.pnt1>".to_owned());
    }
    let p = Path::new(&args[0]);
    let bytes = read_bytes_capped(p, MAX_THEME_PACK_BYTES as u64)?;
    let (hdr, _) = parse_theme_pack_header_v1(&bytes).map_err(|e| e.to_string())?;
    let ds = decode_theme_pack_v1(&bytes).map_err(|e| e.to_string())?;
    println!(
        "OK: theme verify passed for {} (polarity={:?}, bytes={}, fnv1a64=0x{:016x}).",
        p.display(),
        ds.tokens.polarity,
        bytes.len(),
        hdr.fnv1a64
    );
    Ok(())
}

fn check_parity(repo_root: &Path, args: &[String]) -> Result<(), String> {
    if !args.is_empty() {
        return Err("usage: cargo xtask theme check".to_owned());
    }
    let theme_path = repo_root.join("brand/themes/prangri.toml");
    let tokens_path = repo_root.join("brand/tokens.toml");
    let theme_src = read_utf8_capped(&theme_path, MAX_TOML_BYTES)?;
    let tokens_src = read_utf8_capped(&tokens_path, MAX_TOML_BYTES)?;
    let theme_sections = parse_flat_toml_sections(&theme_src)?;
    let token_sections = parse_flat_toml_sections(&tokens_src)?;

    let dark = build_tokens_from_toml(&theme_sections, "prangri-dark")?;
    let light = build_tokens_from_toml(&theme_sections, "prangri-light")?;
    let metrics = build_metrics_from_toml(&token_sections)?;

    if dark != PRANGRI_DARK {
        return Err(
            "brand/themes/prangri.toml [themes.prangri-dark] drifted from pn_core::theme::PRANGRI_DARK"
                .to_owned(),
        );
    }
    if light != PRANGRI_LIGHT {
        return Err(
            "brand/themes/prangri.toml [themes.prangri-light] drifted from pn_core::theme::PRANGRI_LIGHT"
                .to_owned(),
        );
    }
    if metrics != PRANGRI_METRICS {
        return Err(
            "brand/tokens.toml metrics drifted from pn_core::theme::PRANGRI_METRICS".to_owned(),
        );
    }
    let _ = audit_builtin_themes().map_err(|e| format!("builtin theme audit failed: {e}"))?;

    for (slug, expected) in [
        ("prangri-dark", PRANGRI_DARK),
        ("prangri-light", PRANGRI_LIGHT),
    ] {
        let mut buf = Vec::new();
        let _hdr = encode_theme_pack_v1(&expected, &metrics, &mut buf)
            .map_err(|e| format!("failed encoding PNT1 for {slug}: {e}"))?;
        let ds = decode_theme_pack_v1(&buf)
            .map_err(|e| format!("failed decoding PNT1 for {slug}: {e}"))?;
        if ds.tokens != expected || ds.metrics != metrics || ds.trust != ThemeTrustTier::Untrusted {
            return Err(format!("PNT1 roundtrip mismatch for {slug}"));
        }
    }
    println!(
        "OK: theme check passed (prangri-dark + prangri-light + metrics parity with pn-core, PNT1 roundtrip verified)."
    );
    Ok(())
}

/// Dispatches `cargo xtask theme compile|verify|check`.
pub fn run(repo_root: &Path, args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("compile") => compile_pack(repo_root, &args[1..]),
        Some("verify") => verify_pack(&args[1..]),
        Some("check") => check_parity(repo_root, &args[1..]),
        _ => Err("usage: cargo xtask theme compile --in <toml> --out <pnt1> [--theme <slug>] | verify <pnt1> | check".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn theme_compile_and_verify_roundtrips_prangri_themes() -> Result<(), String> {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir =
            std::env::temp_dir().join(format!("pn-xtask-theme-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        for slug in ["prangri-dark", "prangri-light"] {
            let out = dir.join(format!("{slug}.pnt1"));
            let out_str = out.to_str().ok_or("non-utf8 temp path")?.to_owned();
            let compile_args = vec![
                "compile".to_owned(),
                "--in".to_owned(),
                repo.join("brand/themes/prangri.toml")
                    .to_str()
                    .ok_or("non-utf8 path")?
                    .to_owned(),
                "--out".to_owned(),
                out_str.clone(),
                "--theme".to_owned(),
                slug.to_owned(),
            ];
            run(&repo, &compile_args)?;
            run(&repo, &["verify".to_owned(), out_str])?;
        }
        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn theme_check_passes_against_repo_brand_files() -> Result<(), String> {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        run(&repo, &["check".to_owned()])?;
        assert!(run(&repo, &["check".to_owned(), "extra".to_owned()]).is_err());
        Ok(())
    }

    #[test]
    fn theme_io_rejects_symlink_ancestors_symlink_targets_and_retries_stale_temp()
    -> Result<(), String> {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir =
            std::env::temp_dir().join(format!("pn-xtask-theme-sec-{}-{nanos}", std::process::id()));
        let real = dir.join("real");
        fs::create_dir_all(&real).map_err(|e| e.to_string())?;

        // Duplicate flag and invalid theme slug rejection.
        let dup_args = vec![
            "compile".to_owned(),
            "--in".to_owned(),
            "a.toml".to_owned(),
            "--in".to_owned(),
            "b.toml".to_owned(),
            "--out".to_owned(),
            "out.pnt1".to_owned(),
        ];
        assert!(run(&repo, &dup_args).is_err());
        let bad_slug_args = vec![
            "compile".to_owned(),
            "--in".to_owned(),
            "a.toml".to_owned(),
            "--out".to_owned(),
            "out.pnt1".to_owned(),
            "--theme".to_owned(),
            "../evil".to_owned(),
        ];
        assert!(run(&repo, &bad_slug_args).is_err());

        // Pre-existing temp file is skipped by the retry loop.
        let target = real.join("retry.pnt1");
        let seq_next = TMP_SEQ.load(Ordering::Relaxed);
        let colliding = real.join(format!(".retry.pnt1.{}.{seq_next}.tmp", std::process::id()));
        fs::write(&colliding, b"stale").map_err(|e| e.to_string())?;
        write_atomic_regular(&target, b"fresh")?;
        assert_eq!(fs::read(&target).map_err(|e| e.to_string())?, b"fresh");

        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let link_dir = dir.join("linkdir");
            symlink(&real, &link_dir).map_err(|e| e.to_string())?;
            assert!(write_atomic_regular(&link_dir.join("out.pnt1"), b"x").is_err());
            assert!(read_bytes_capped(&link_dir.join("retry.pnt1"), 1024).is_err());

            let link_file = real.join("sym.pnt1");
            symlink(&target, &link_file).map_err(|e| e.to_string())?;
            assert!(write_atomic_regular(&link_file, b"x").is_err());
            assert!(read_bytes_capped(&link_file, 1024).is_err());
        }

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }
}
