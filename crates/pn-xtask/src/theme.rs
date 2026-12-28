//! Pure-Rust offline `ThemePackV1` (`PNT1`) compiler and verifier (`cargo xtask theme`).

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{Read as _, Write as _};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use pn_core::theme::{DesignMetrics, ElevationSpec, ThemePolarity, ThemeTokens};
use pn_core::theme_pack::{
    MAX_THEME_PACK_BYTES, decode_theme_pack_v1, encode_theme_pack_v1, parse_theme_pack_header_v1,
};

const MAX_TOML_BYTES: u64 = 1024 * 1024;
static TMP_SEQ: AtomicU64 = AtomicU64::new(0);

fn read_bytes_capped(path: &Path, max_bytes: u64) -> Result<Vec<u8>, String> {
    let meta = fs::symlink_metadata(path)
        .map_err(|e| format!("failed reading metadata for {}: {e}", path.display()))?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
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
    if let Ok(meta) = fs::symlink_metadata(path)
        && (meta.file_type().is_symlink() || !meta.file_type().is_file())
    {
        return Err(format!(
            "refusing to overwrite symlink or non-file {}",
            path.display()
        ));
    }
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    if !parent.exists() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("failed creating {}: {e}", parent.display()))?;
    }
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("pack");
    let tmp = parent.join(format!(".{name}.{}.{seq}.tmp", std::process::id()));
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    let mut file = opts
        .open(&tmp)
        .map_err(|e| format!("failed creating temp {}: {e}", tmp.display()))?;
    if let Err(e) = file.write_all(bytes).and_then(|()| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(&tmp);
        return Err(format!("failed writing temp {}: {e}", tmp.display()));
    }
    drop(file);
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
    let mut slug = "prangri-dark";
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--in" => {
                i += 1;
                in_path = Some(args.get(i).ok_or("missing value for --in")?.as_str());
            }
            "--out" => {
                i += 1;
                out_path = Some(args.get(i).ok_or("missing value for --out")?.as_str());
            }
            "--theme" => {
                i += 1;
                slug = args.get(i).ok_or("missing value for --theme")?.as_str();
            }
            "--tokens" => {
                i += 1;
                tokens_path = Some(args.get(i).ok_or("missing value for --tokens")?.as_str());
            }
            other => return Err(format!("unknown flag for theme compile: {other}")),
        }
        i += 1;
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

/// Dispatches `cargo xtask theme compile|verify`.
pub fn run(repo_root: &Path, args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("compile") => compile_pack(repo_root, &args[1..]),
        Some("verify") => verify_pack(&args[1..]),
        _ => Err("usage: cargo xtask theme compile --in <toml> --out <pnt1> [--theme <slug>] | verify <pnt1>".to_owned()),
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
}
