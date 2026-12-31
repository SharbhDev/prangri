//! PPM preview, diff, swatch, and compositor benchmark commands.

use super::*;

pub(super) fn build_bench_scene(width: u32, height: u32) -> (pn_core::SrxDisplayList, String) {
    use pn_core::{DisplayOp, RenderBand, SrxDisplayList};
    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::with_capacity(256);
    let _ = list.push(
        RenderBand::Chrome,
        DisplayOp::FillRect {
            rect: Rect::new(0, 0, width, height),
            color_argb: 0xFF05_1925,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        },
    );
    let pane_w = (width / 2).saturating_sub(16);
    let pane_h = height.saturating_sub(48);
    let _ = list.push(
        RenderBand::Chrome,
        DisplayOp::FillRect {
            rect: Rect::new(8, 32, pane_w, pane_h),
            color_argb: 0xFF0B_2230,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        },
    );
    let sample = "Prangri Stage A · Café Straße ﬁle";
    let start = glyph_buf.len() as u32;
    glyph_buf.push_str(sample);
    let len = sample.len() as u32;
    let _ = list.push(
        RenderBand::GlyphGrid,
        DisplayOp::GlyphSlab {
            rect: Rect::new(16, 48, pane_w.saturating_sub(16), 16),
            cols: sample.chars().count() as u16,
            rows: 1,
            cell_w: 8,
            cell_h: 16,
            fg_argb: 0xFFEB_F3F9,
            bg_argb: 0x0000_0000,
            glyph_offset: start,
            glyph_len: len,
        },
    );
    let _ = list.push(
        RenderBand::Overlay,
        DisplayOp::FillRect {
            rect: Rect::new(0, 0, width, height),
            color_argb: 0x6600_0000,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        },
    );
    let modal_w = (width / 2).min(420);
    let modal_h = (height / 2).min(200);
    let mx = ((width.saturating_sub(modal_w)) / 2) as i32;
    let my = ((height.saturating_sub(modal_h)) / 2) as i32;
    let _ = list.push(
        RenderBand::Overlay,
        DisplayOp::FillRect {
            rect: Rect::new(mx, my, modal_w, modal_h),
            color_argb: 0xFF10_2A3A,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        },
    );
    (list, glyph_buf)
}

pub(super) fn run_bench_workload(
    name: &str,
    width: u32,
    height: u32,
    frames: usize,
) -> Result<String, String> {
    use pn_core::RenderBackend as _;
    use pn_render::SoftwareCompositor;
    use std::time::Instant;

    let (list, glyph_buf) = build_bench_scene(width, height);
    let mut comp = SoftwareCompositor::new(width, height, 0xFF00_0000)
        .map_err(|e| format!("compositor init failed: {e}"))?;
    comp.set_glyph_buffer_str(&glyph_buf);

    let mut samples_us = Vec::with_capacity(frames);
    for _ in 0..frames {
        let t0 = Instant::now();
        comp.submit_frame(&list, &[])
            .map_err(|e| format!("submit_frame failed: {e}"))?;
        samples_us.push(t0.elapsed().as_micros() as u64);
    }
    samples_us.sort_unstable();
    let p50 = samples_us[frames / 2];
    let p95 = samples_us[(frames * 95) / 100];
    let max = samples_us[frames - 1];
    let stats = comp.stats();

    // Force overlapping multi-damage path to compare fast output against per-pixel reference.
    let mut ref_comp = SoftwareCompositor::new(width, height, 0xFF00_0000)
        .map_err(|e| format!("ref compositor init failed: {e}"))?;
    ref_comp.set_glyph_buffer_str(&glyph_buf);
    let half_w = width / 2 + 1;
    let overlap_dmg = [
        Rect::new(0, 0, half_w, height),
        Rect::new((width / 2).saturating_sub(1) as i32, 0, half_w, height),
    ];
    ref_comp
        .submit_frame(&list, &overlap_dmg)
        .map_err(|e| format!("ref submit_frame failed: {e}"))?;
    let diff_pixels = comp
        .surface()
        .pixels()
        .as_chunks::<4>()
        .0
        .iter()
        .zip(ref_comp.surface().pixels().as_chunks::<4>().0.iter())
        .filter(|(a, b)| a != b)
        .count() as u64;

    Ok(format!(
        "{{\"workload\":\"{name}\",\"width\":{width},\"height\":{height},\"frames\":{frames},\
         \"p50_us\":{p50},\"p95_us\":{p95},\"max_us\":{max},\
         \"band0_clears\":{},\"flat_rect_fast_fills\":{},\"diff_pixels\":{diff_pixels}}}",
        stats.band0_clears, stats.flat_rect_fast_fills
    ))
}

pub(super) fn cmd_bench_compositor(args: &[String]) -> u8 {
    let mut json = false;
    for arg in args {
        match arg.as_str() {
            "--json" => {
                if let Err(err) = set_once_flag(&mut json, "--json") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            other => {
                eprintln!(
                    "ERR unknown flag for bench-compositor: {}",
                    sanitize_cli_err(other)
                );
                return 1;
            }
        }
    }
    let desktop = match run_bench_workload("desktop_1280x720", 1280, 720, 60) {
        Ok(s) => s,
        Err(err) => {
            eprintln!("ERR {}", sanitize_cli_err(&err));
            return 1;
        }
    };
    let sbc = match run_bench_workload("sbc_640x480", 640, 480, 60) {
        Ok(s) => s,
        Err(err) => {
            eprintln!("ERR {}", sanitize_cli_err(&err));
            return 1;
        }
    };
    if !desktop.contains("\"diff_pixels\":0") || !sbc.contains("\"diff_pixels\":0") {
        eprintln!("ERR compositor fast-path mismatch against overlapping-damage reference");
        return 1;
    }
    if json {
        println!(
            "{{\"schema_version\":1,\"hardware\":\"{}-{}\",\
             \"command\":\"srx-gui bench-compositor --json\",\
             \"workloads\":[{desktop},{sbc}]}}",
            std::env::consts::OS,
            std::env::consts::ARCH
        );
    } else {
        println!("desktop_1280x720 {desktop}");
        println!("sbc_640x480 {sbc}");
    }
    0
}

pub(super) fn cmd_preview_ppm(args: &[String]) -> u8 {
    let mut out_path: Option<String> = None;
    let mut width_opt: Option<u32> = None;
    let mut height_opt: Option<u32> = None;
    let mut theme_opt: Option<SbcThemeId> = None;
    let mut chrome_posture_opt: Option<ChromePosture> = None;
    let mut cvd_safe = false;
    let mut safety_modal = false;
    let mut m3b_chrome = false;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--out" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("ERR missing value for --out");
                    return 1;
                };
                if let Err(err) = set_once_path(&mut out_path, val, "--out") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            "--width" => {
                i += 1;
                let Some(raw) = args.get(i) else {
                    eprintln!("ERR missing value for --width");
                    return 1;
                };
                let Some(v) = parse_strict_u32(raw) else {
                    eprintln!("ERR invalid u32 for --width: {}", sanitize_cli_err(raw));
                    return 1;
                };
                if let Err(err) = set_once_val(&mut width_opt, v, "--width") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            "--height" => {
                i += 1;
                let Some(raw) = args.get(i) else {
                    eprintln!("ERR missing value for --height");
                    return 1;
                };
                let Some(v) = parse_strict_u32(raw) else {
                    eprintln!("ERR invalid u32 for --height: {}", sanitize_cli_err(raw));
                    return 1;
                };
                if let Err(err) = set_once_val(&mut height_opt, v, "--height") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            "--theme" => {
                i += 1;
                let Some(slug) = args.get(i) else {
                    eprintln!("ERR missing value for --theme");
                    return 1;
                };
                let Some(parsed) = SbcThemeId::from_slug(slug) else {
                    eprintln!("ERR unknown theme slug: {}", sanitize_cli_err(slug));
                    return 1;
                };
                if let Err(err) = set_once_val(&mut theme_opt, parsed, "--theme") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            "--cvd" => {
                if let Err(err) = set_once_flag(&mut cvd_safe, "--cvd") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            "--safety-modal" => {
                if let Err(err) = set_once_flag(&mut safety_modal, "--safety-modal") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            "--chrome-posture" => {
                i += 1;
                let Some(raw) = args.get(i) else {
                    eprintln!("ERR missing value for --chrome-posture");
                    return 1;
                };
                let Some(posture) = ChromePosture::parse_str(raw) else {
                    eprintln!("ERR invalid chrome posture: {}", sanitize_cli_err(raw));
                    return 1;
                };
                if let Err(err) = set_once_val(&mut chrome_posture_opt, posture, "--chrome-posture")
                {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            "--m3b-chrome" => {
                if let Err(err) = set_once_flag(&mut m3b_chrome, "--m3b-chrome") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            other => {
                eprintln!(
                    "ERR unknown flag for preview-ppm: {}",
                    sanitize_cli_err(other)
                );
                return 1;
            }
        }
        i += 1;
    }

    let Some(path) = out_path else {
        eprintln!("ERR preview-ppm requires --out PATH");
        return 1;
    };
    let width = width_opt.unwrap_or(1280);
    let height = height_opt.unwrap_or(720);
    let theme = theme_opt.unwrap_or(SbcThemeId::PrangriDark);

    let risk = if safety_modal {
        RiskTier::High
    } else {
        RiskTier::Low
    };
    let mut wb =
        match PrangriWorkbench::new(width, height, theme, WorkspaceKind::IdeFull, risk, cvd_safe) {
            Ok(w) => w,
            Err(err) => {
                eprintln!(
                    "ERR workbench init failed: {}",
                    sanitize_cli_err(&err.to_string())
                );
                return 1;
            }
        };

    wb.set_pane_text(
        PaneId::Rail,
        "EXPLORER\npn-core\npn-diff\npn-layout\npn-platform\npn-render\npn-sbc\npn-seam\npn-shell\npn-web\npn-widgets",
    );
    wb.set_pane_text(
        PaneId::Editor,
        "//! PrangriWorkbench preview\npub fn idle_hz() -> u32 { 0 }",
    );
    wb.set_pane_text(
        PaneId::Diff,
        "--- a/lib.rs\n+++ b/lib.rs\n+ // 22/22 gates passed",
    );
    wb.set_pane_text(
        PaneId::Terminal,
        "$ srx-gui gates --json\nOK all_passed=true",
    );

    if let Some(posture) = chrome_posture_opt {
        let _ = wb.set_chrome_posture(posture, false);
    }

    if m3b_chrome {
        wb.set_m3b_chrome(Some(WorkbenchM3bChrome::demo(theme, cvd_safe)));
    }

    if safety_modal {
        let mw = (width / 2).max(32);
        let mh = (height / 3).max(24);
        let mx = ((width.saturating_sub(mw)) / 2) as i32;
        let my = ((height.saturating_sub(mh)) / 2) as i32;
        if let Err(err) = wb.open_overlay(OverlayEntry {
            id: 900,
            layer: OverlayLayer::SafetyModal,
            title: "Cedar Approval Required".to_owned(),
            bounds: Rect::new(mx, my, mw, mh),
            traps_focus: true,
        }) {
            eprintln!(
                "ERR open overlay failed: {}",
                sanitize_cli_err(&err.to_string())
            );
            return 1;
        }
    }

    if let Err(err) = wb.step_frame(0) {
        eprintln!(
            "ERR frame render failed: {}",
            sanitize_cli_err(&err.to_string())
        );
        return 1;
    }

    let ppm = wb.encode_ppm();
    let digest = wb.fnv1a64();
    if let Err(err) = write_atomic_nofollow(Path::new(&path), &ppm) {
        eprintln!(
            "ERR write failed for {}: {}",
            sanitize_cli_err(&path),
            sanitize_cli_err(&err.to_string())
        );
        return 1;
    }

    println!(
        "OK ppm={path} width={width} height={height} theme={} safety_modal={safety_modal} fnv1a64=0x{digest:016x}",
        theme.slug()
    );
    0
}

pub(super) fn cmd_diff_ppm(args: &[String]) -> u8 {
    let mut left_path: Option<String> = None;
    let mut right_path: Option<String> = None;
    let mut heatmap_path: Option<String> = None;
    let mut tolerance_opt: Option<u8> = None;
    let mut max_ppm_opt: Option<u32> = None;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--left" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("ERR missing value for --left");
                    return 1;
                };
                if let Err(err) = set_once_path(&mut left_path, val, "--left") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            "--right" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("ERR missing value for --right");
                    return 1;
                };
                if let Err(err) = set_once_path(&mut right_path, val, "--right") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            "--heatmap" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("ERR missing value for --heatmap");
                    return 1;
                };
                if let Err(err) = set_once_path(&mut heatmap_path, val, "--heatmap") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            "--tolerance" => {
                i += 1;
                let Some(raw) = args.get(i) else {
                    eprintln!("ERR missing value for --tolerance");
                    return 1;
                };
                let Some(v) = parse_strict_u8(raw) else {
                    eprintln!("ERR invalid u8 for --tolerance: {}", sanitize_cli_err(raw));
                    return 1;
                };
                if let Err(err) = set_once_val(&mut tolerance_opt, v, "--tolerance") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            "--max-ppm" => {
                i += 1;
                let Some(raw) = args.get(i) else {
                    eprintln!("ERR missing value for --max-ppm");
                    return 1;
                };
                let Some(v) = parse_strict_u32(raw) else {
                    eprintln!("ERR invalid u32 for --max-ppm: {}", sanitize_cli_err(raw));
                    return 1;
                };
                if v > MAX_DIFF_RATIO_PPM {
                    eprintln!("ERR --max-ppm must be <= {MAX_DIFF_RATIO_PPM}: {v}");
                    return 1;
                }
                if let Err(err) = set_once_val(&mut max_ppm_opt, v, "--max-ppm") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            other => {
                eprintln!("ERR unknown flag for diff-ppm: {}", sanitize_cli_err(other));
                return 1;
            }
        }
        i += 1;
    }

    let (Some(lp), Some(rp)) = (left_path, right_path) else {
        eprintln!("ERR diff-ppm requires --left PATH and --right PATH");
        return 1;
    };
    let tolerance = tolerance_opt.unwrap_or(0);
    let max_ppm = max_ppm_opt.unwrap_or(0);
    let (Ok(lbytes), Ok(rbytes)) = (
        read_regular_file_capped_nofollow(Path::new(&lp), MAX_PPM_FILE_BYTES),
        read_regular_file_capped_nofollow(Path::new(&rp), MAX_PPM_FILE_BYTES),
    ) else {
        eprintln!("ERR failed to read input PPM files");
        return 1;
    };
    let (Ok(left), Ok(right)) = (decode_ppm(&lbytes), decode_ppm(&rbytes)) else {
        eprintln!("ERR failed to decode input PPM files");
        return 1;
    };

    let cfg = PixelDiffConfig {
        max_channel_delta: tolerance,
        max_diff_ratio_ppm: max_ppm,
    };
    let report = match diff_surfaces(&left, &right, cfg) {
        Ok(r) => r,
        Err(err) => {
            eprintln!("ERR diff failed: {}", sanitize_cli_err(&err.to_string()));
            return 1;
        }
    };

    if let Some(hp) = heatmap_path {
        let heatmap = match render_diff_heatmap(&left, &right, tolerance) {
            Ok(h) => h,
            Err(err) => {
                eprintln!("ERR heatmap failed: {}", sanitize_cli_err(&err.to_string()));
                return 1;
            }
        };
        if let Err(err) = write_atomic_nofollow(Path::new(&hp), &heatmap.encode_ppm()) {
            eprintln!(
                "ERR write failed for {}: {}",
                sanitize_cli_err(&hp),
                sanitize_cli_err(&err.to_string())
            );
            return 1;
        }
    }

    println!("{}", report.to_json());
    if report.passed { 0 } else { 1 }
}

pub(super) fn cmd_swatch_sheet(args: &[String]) -> u8 {
    let mut theme_slug: Option<String> = None;
    let mut out_path: Option<String> = None;
    let mut cvd_safe = false;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--theme" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("ERR missing value for --theme");
                    return 1;
                };
                if let Err(err) = set_once_path(&mut theme_slug, val, "--theme") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            "--out" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("ERR missing value for --out");
                    return 1;
                };
                if let Err(err) = set_once_path(&mut out_path, val, "--out") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            "--cvd" => {
                if let Err(err) = set_once_flag(&mut cvd_safe, "--cvd") {
                    eprintln!("ERR {err}");
                    return 1;
                }
            }
            other => {
                eprintln!(
                    "ERR unknown flag for swatch-sheet: {}",
                    sanitize_cli_err(other)
                );
                return 1;
            }
        }
        i += 1;
    }

    let (Some(slug), Some(path)) = (theme_slug, out_path) else {
        eprintln!("ERR swatch-sheet requires --theme SLUG and --out PATH");
        return 1;
    };
    let Some(theme) = SbcThemeId::from_slug(&slug) else {
        eprintln!("ERR unknown theme slug: {}", sanitize_cli_err(&slug));
        return 1;
    };
    let (surf, summary) = match render_theme_swatch_sheet(theme, cvd_safe) {
        Ok(res) => res,
        Err(err) => {
            eprintln!(
                "ERR swatch-sheet failed: {}",
                sanitize_cli_err(&err.to_string())
            );
            return 1;
        }
    };
    if let Err(err) = write_atomic_nofollow(Path::new(&path), &surf.encode_ppm()) {
        eprintln!(
            "ERR write failed for {}: {}",
            sanitize_cli_err(&path),
            sanitize_cli_err(&err.to_string())
        );
        return 1;
    }
    println!(
        "OK swatch={path} theme={} cvd_safe={cvd_safe} width={} height={} fnv1a64=0x{:016x}",
        theme.slug(),
        summary.width,
        summary.height,
        summary.fnv1a64
    );
    0
}
