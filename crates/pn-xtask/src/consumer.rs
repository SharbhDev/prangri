//! Offline two-profile external consumer compile and SBC isolation verification.

use std::fs;
use std::path::Path;
use std::process::Command;

use crate::to_posix;

fn toml_escape_path(raw: &str) -> Result<String, String> {
    if raw.chars().any(char::is_control) {
        return Err(format!(
            "crates path '{raw}' contains disallowed control characters"
        ));
    }
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            _ => out.push(ch),
        }
    }
    Ok(out)
}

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
    for ancestor in path.ancestors() {
        if ancestor.as_os_str().is_empty() || is_system_root_symlink(ancestor) {
            continue;
        }
        match fs::symlink_metadata(ancestor) {
            Ok(meta) if meta.file_type().is_symlink() => {
                return Err(format!(
                    "path '{}' must not be a symlink",
                    ancestor.display()
                ));
            }
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("failed inspecting '{}': {e}", ancestor.display())),
        }
    }
    Ok(())
}

fn write_file(path: &Path, contents: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        reject_symlink_ancestors(parent)?;
        fs::create_dir_all(parent)
            .map_err(|e| format!("create_dir_all {}: {e}", parent.display()))?;
        reject_symlink_ancestors(parent)?;
    }
    reject_symlink_ancestors(path)?;
    fs::write(path, contents).map_err(|e| format!("write {}: {e}", path.display()))
}

fn sbc_manifest(crates_dir: &str) -> String {
    format!(
        "[workspace]\n\n\
         [package]\n\
         name = \"pn-consumer-sbc\"\n\
         version = \"0.0.1\"\n\
         edition = \"2024\"\n\
         publish = false\n\n\
         [dependencies]\n\
         pn-core = {{ path = \"{crates_dir}/pn-core\" }}\n\
         pn-sbc = {{ path = \"{crates_dir}/pn-sbc\" }}\n\
         pn-layout = {{ path = \"{crates_dir}/pn-layout\" }}\n\
         pn-render = {{ path = \"{crates_dir}/pn-render\", default-features = false }}\n\
         pn-widgets = {{ path = \"{crates_dir}/pn-widgets\", default-features = false }}\n\
         pn-seam = {{ path = \"{crates_dir}/pn-seam\" }}\n"
    )
}

const SBC_MAIN_RS: &str = "\
use pn_core::{FocusModality, Rect, SrxDisplayList, folded_contains};
use pn_layout::LayoutTree;
use pn_render::SoftwareCompositor;
use pn_sbc::SbcThemeId;
use pn_seam::AirgapBadgeState;
use pn_widgets::{SurfaceMetrics, SurfaceProfile, focus_ring_visible};

fn main() {
    let _ = folded_contains(\"Café\", \"cafe\");
    let _ = SrxDisplayList::new();
    let _ = LayoutTree::new();
    let _ = AirgapBadgeState::AirgapLocal;
    let _ = Rect::new(0, 0, 16, 16);
    let _ = focus_ring_visible(SurfaceProfile::Sbc512MiB, SbcThemeId::ShunyaDark, FocusModality::Pointer, false, None);
    let comp = SoftwareCompositor::new(32, 32, 0xFF00_0000).expect(\"compositor\");
    assert_eq!(comp.tile_cache().max_bytes(), 0);
    assert_eq!(
        SurfaceMetrics::for_profile(SurfaceProfile::Desktop, SbcThemeId::PrangriDark).vector_tile_budget_bytes,
        0
    );
}
";

fn desktop_manifest(crates_dir: &str) -> String {
    format!(
        "[workspace]\n\n\
         [package]\n\
         name = \"pn-consumer-desktop\"\n\
         version = \"0.0.1\"\n\
         edition = \"2024\"\n\
         publish = false\n\n\
         [dependencies]\n\
         pn-core = {{ path = \"{crates_dir}/pn-core\" }}\n\
         pn-layout = {{ path = \"{crates_dir}/pn-layout\" }}\n\
         pn-sbc = {{ path = \"{crates_dir}/pn-sbc\" }}\n\
         pn-render = {{ path = \"{crates_dir}/pn-render\" }}\n\
         pn-widgets = {{ path = \"{crates_dir}/pn-widgets\" }}\n\
         pn-platform = {{ path = \"{crates_dir}/pn-platform\" }}\n\
         pn-seam = {{ path = \"{crates_dir}/pn-seam\" }}\n\
         pn-diff = {{ path = \"{crates_dir}/pn-diff\" }}\n\
         pn-web = {{ path = \"{crates_dir}/pn-web\" }}\n\
         pn-shell = {{ path = \"{crates_dir}/pn-shell\" }}\n"
    )
}

const DESKTOP_MAIN_RS: &str = "\
use pn_core::SrxDisplayList;
use pn_diff::PixelDiffConfig;
use pn_layout::LayoutTree;
use pn_platform::KeybindingResolver;
use pn_render::SoftwareCompositor;
use pn_sbc::SbcThemeId;
use pn_seam::AirgapBadgeState;
use pn_shell::PrangriWorkbench;
use pn_web::WebDomBridge;
use pn_widgets::CommandPaletteWidget;

fn main() {
    let _ = SrxDisplayList::new();
    let _ = LayoutTree::new();
    let _ = SbcThemeId::PrangriDark;
    let _ = SoftwareCompositor::new(16, 16, 0xFF00_0000);
    let _ = CommandPaletteWidget::new(1, \"Cmd\", Vec::new(), 4);
    let _ = KeybindingResolver::with_defaults();
    let _ = AirgapBadgeState::AirgapLocal;
    let _ = PixelDiffConfig::default();
    let _ = WebDomBridge::new();
    let _ = core::any::type_name::<PrangriWorkbench>();
}
";

fn pn_kit_manifest(crates_dir: &str) -> String {
    format!(
        "[workspace]\n\n\
         [package]\n\
         name = \"pn-consumer-kit\"\n\
         version = \"0.0.1\"\n\
         edition = \"2024\"\n\
         publish = false\n\n\
         [dependencies]\n\
         pn-kit = {{ path = \"{crates_dir}/pn-kit\" }}\n"
    )
}

const PN_KIT_MAIN_RS: &str = "\
use pn_kit::{
    ASSURANCE_CARD_EXT_TAG, AssuranceBannerModel, AssuranceTone, BentoCard, BentoGrid,
    CachedGlyphProvider, CopyableCodeChip, CtaBadge, DisplayOp, FlexDirection, GaugeMetric,
    GaugeTone, GlyphKey, GlyphProvider, HitMap, IslandCtaCard, NX_COMPONENTS_CSS, NxBentoCard,
    NxTone, OverlayDispatcher, OverlayEntry, OverlayLayer, PRANGRI_DARK, PRANGRI_LIGHT,
    PRANGRI_METRICS, PaintContext, PnKitHost, RadialGaugeStrip, Rect, RenderContext, RiskTier,
    Rom8x16Provider, SafetyCapsuleCard, SbcThemeId, SplitDivider, SrxDisplayList, SurfaceKind,
    ThemeTrustTier, TrustLayer, TrustedModalKind, WIDGET_CATALOG, WidgetId,
    clip_untrusted_rect_against_trusted, encode_theme_pack_v1, rects_intersect, render_bento,
    validate_wire_v1,
};

fn main() {
    let mut host = PnKitHost::new().expect(\"host\");
    let mut pack = Vec::new();
    let _header = encode_theme_pack_v1(&PRANGRI_LIGHT, &PRANGRI_METRICS, &mut pack).expect(\"pack\");
    let light = host.register_theme_pack(&pack).expect(\"register\");
    assert_eq!(host.theme(light).expect(\"theme\").trust, ThemeTrustTier::Untrusted);
    assert_eq!(host.catalog_entries().len(), WIDGET_CATALOG.len());
    assert_eq!(WIDGET_CATALOG.len(), 78);

    let mut list = SrxDisplayList::new();
    let mut glyph_buf = String::new();
    let mut shaped_runs = Vec::new();
    let mut hit_map = HitMap::new();
    let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceKind::Desktop.to_surface_profile(), true, 0);
    let mut overlays = OverlayDispatcher::new();
    overlays
        .push(OverlayEntry {
            id: 1,
            layer: OverlayLayer::SafetyModal,
            title: \"Gate\".to_owned(),
            bounds: Rect::new(8, 8, 220, 64),
            traps_focus: true,
        })
        .expect(\"overlay\");
    let card = SafetyCapsuleCard::new(1, \"Gate\", \"Check\", RiskTier::High, true);
    let mut ctx = PaintContext::new(&mut list, &mut glyph_buf, &mut shaped_runs, &mut hit_map, None, &render);
    ctx.push_chrome_op(DisplayOp::FillRect {
        rect: Rect::new(0, 0, 320, 240),
        color_argb: PRANGRI_DARK.bg_canvas,
        radius_px: 0,
        border_width_px: 0,
        border_argb: 0,
    })
    .expect(\"bg\");
    let token = ctx.begin_band2_pass(&overlays).expect(\"band2\");
    let _ = card.paint_with_context(Rect::new(8, 8, 220, 64), &token, &mut ctx).expect(\"card\");
    ctx.finalize().expect(\"finalize\");

    for (kind, w, h) in [
        (SurfaceKind::Desktop, 320u32, 240u32),
        (SurfaceKind::Web, 320, 240),
        (SurfaceKind::Mobile, 320, 240),
        (SurfaceKind::Tablet, 320, 240),
        (SurfaceKind::Tv10ft, 1280, 720),
        (SurfaceKind::Sbc512MiB, 320, 240),
    ] {
        let s = host.create_surface(kind, w, h).expect(\"surface\");
        let out = host.present_surface(s, &list, &[], &glyph_buf).expect(\"present\");
        assert_eq!(out.next_deadline_us, None);
        if matches!(kind, SurfaceKind::Tv10ft) {
            assert_eq!(host.surface_capabilities(s).expect(\"caps\").safe_insets_px, [36, 64, 36, 64]);
        }
        if matches!(kind, SurfaceKind::Web) {
            let wire = host.surface_wire_bytes(s).expect(\"wire\").expect(\"some\");
            assert!(validate_wire_v1(wire).is_ok());
        } else {
            let pixels = host.surface_rgba_pixels(s).expect(\"rgba\").expect(\"pixels\");
            assert_eq!(pixels.len(), (w as usize) * (h as usize) * 4);
        }
    }
    assert!(host.catalog_spec(\"composites.safety_capsule_card\").is_some());
    let t = host.schedule_timer(16_667).expect(\"timer\");
    assert_eq!(host.next_timer_deadline_us(), Some(16_667));
    assert_eq!(host.poll_due_timers(16_667), vec![t]);
    assert_eq!(host.next_timer_deadline_us(), None);
    assert_eq!(host.glyph_atlas().allocated_bytes(), 0);
    let _divider = SplitDivider::new(WidgetId(9001), \"Split\", FlexDirection::Row, 5_000, 6);
    let mut cached = CachedGlyphProvider::with_default_budget(Box::new(Rom8x16Provider));
    let key = GlyphKey { codepoint: u32::from(b'A'), font_role: 0, px_size_q4: 256, scale_q8: 256 };
    let mut r8 = [0u8; 128];
    let _ = cached.rasterize_into(key, &mut r8).expect(\"first raster\");
    let _ = cached.rasterize_into(key, &mut r8).expect(\"cached raster\");
    assert_eq!(cached.hits(), 1);
    assert_eq!(cached.misses(), 1);
    assert_eq!(ASSURANCE_CARD_EXT_TAG, 0x0008);
    assert_ne!(TrustLayer::TrustedChrome, TrustLayer::UntrustedSlot);
    assert_ne!(TrustedModalKind::ApprovalCard, TrustedModalKind::AirgapReceipt);
    assert!(clip_untrusted_rect_against_trusted(Rect::new(16, 16, 40, 20), &[Rect::new(8, 8, 220, 64)]).is_none());
    assert!(rects_intersect(Rect::new(16, 16, 40, 20), Rect::new(8, 8, 220, 64)));
    let banner = AssuranceBannerModel::new(AssuranceTone::ReviewNeeded, \"Gate\", \"Verify\", Some(\"mcp:fs\"), true, true).expect(\"banner\");
    assert_eq!(banner.to_safety_capsule(2).expect(\"capsule\").taint_origin_label(), Some(\"mcp:fs\"));
    let chip = CopyableCodeChip::new(WidgetId(9002), \"Key\", \"pn-demo\").with_masked(true);
    assert!(chip.is_masked());
    let gauges = RadialGaugeStrip::new(WidgetId(9003), \"Budgets\", vec![GaugeMetric::new(1, \"100%\", \"Zero JS\", \"Pass\", 100, GaugeTone::Ok)]);
    assert_eq!(gauges.metrics().len(), 1);
    let bento_widget = BentoGrid::new(WidgetId(9004), \"Pillars\", vec![BentoCard::new(1, 6, \"Kit\", \"Single Crate\", \"Pure Rust\", GaugeTone::Accent)]);
    assert_eq!(bento_widget.cards().len(), 1);
    let cta = IslandCtaCard::new(WidgetId(9005), \"Launch\", \"Prangri\", \"Zero JS\", \"Docs\", \"https://prangri.dev/docs\").with_badges(vec![CtaBadge::new(\"Apache-2.0\", GaugeTone::Ok)]);
    assert_eq!(cta.primary_href(), Some(\"https://prangri.dev/docs\"));
    let html = render_bento(&[NxBentoCard { span: 6, eyebrow: \"Kit\", title: \"Single Crate\", body: \"Zero JS\", foot: Some(\"78 widgets\"), href: Some(\"https://prangri.dev\"), tone: Some(NxTone::Ok) }]);
    assert!(html.contains(\"nx-bento\"));
    assert!(!NX_COMPONENTS_CSS.is_empty());
}
";

fn run_cargo(dir: &Path, args: &[&str]) -> Result<(), String> {
    let status = Command::new("cargo")
        .current_dir(dir)
        .args(args)
        .status()
        .map_err(|e| format!("failed invoking cargo {:?} in {}: {e}", args, dir.display()))?;
    if !status.success() {
        return Err(format!(
            "consumer check failed: cargo {} in {} exited with {status} (manifest preserved)",
            args.join(" "),
            dir.display()
        ));
    }
    Ok(())
}

/// Generates and checks two standalone external consumer crates offline:
/// Slice A (SBC `--no-default-features`, asserting `desktop-vector-tiles` is off) and
/// Slice B (full ten-crate desktop profile).
///
/// Deletes `target/xtask-consumer-check` before each run and on success; preserves it on failure.
pub fn check(repo_root: &Path) -> Result<(), String> {
    let target_dir = repo_root.join("target");
    reject_symlink_ancestors(&target_dir)?;
    let base = target_dir.join("xtask-consumer-check");
    reject_symlink_ancestors(&base)?;
    if base.exists() {
        fs::remove_dir_all(&base)
            .map_err(|e| format!("failed clearing {}: {e}", base.display()))?;
    }
    let crates_dir = toml_escape_path(&to_posix(&repo_root.join("crates")))?;

    let sbc_dir = base.join("sbc");
    write_file(&sbc_dir.join("Cargo.toml"), &sbc_manifest(&crates_dir))?;
    write_file(&sbc_dir.join("src/main.rs"), SBC_MAIN_RS)?;

    let desktop_dir = base.join("desktop");
    write_file(
        &desktop_dir.join("Cargo.toml"),
        &desktop_manifest(&crates_dir),
    )?;
    write_file(&desktop_dir.join("src/main.rs"), DESKTOP_MAIN_RS)?;

    let kit_dir = base.join("kit");
    write_file(&kit_dir.join("Cargo.toml"), &pn_kit_manifest(&crates_dir))?;
    write_file(&kit_dir.join("src/main.rs"), PN_KIT_MAIN_RS)?;

    run_cargo(&sbc_dir, &["run", "--offline", "--no-default-features"])?;
    run_cargo(&desktop_dir, &["check", "--offline"])?;
    run_cargo(&kit_dir, &["run", "--offline"])?;

    reject_symlink_ancestors(&target_dir)?;
    reject_symlink_ancestors(&base)?;
    fs::remove_dir_all(&base).map_err(|e| format!("failed cleaning {}: {e}", base.display()))?;
    println!(
        "OK: consumer check passed (SBC 0 B tiles + 10-crate desktop + single-crate pn-kit offline)."
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    #[test]
    fn toml_escape_path_escapes_quotes_backslashes_and_rejects_controls() {
        assert_eq!(
            toml_escape_path(r#"C:\work\a"b\crates"#),
            Ok(r#"C:\\work\\a\"b\\crates"#.to_owned())
        );
        assert!(toml_escape_path("bad\npath").is_err());
        assert!(toml_escape_path("bad\rpath").is_err());
        assert!(toml_escape_path("bad\0path").is_err());
    }

    #[cfg(unix)]
    #[test]
    fn write_file_rejects_symlink_parent_and_target() {
        use std::os::unix::fs::symlink;
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "pn-xtask-consumer-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        let real_dir = dir.join("real");
        let link_dir = dir.join("link-dir");
        assert!(fs::create_dir_all(&real_dir).is_ok());
        assert!(symlink(&real_dir, &link_dir).is_ok());
        assert!(write_file(&link_dir.join("Cargo.toml"), "x").is_err());
        assert!(write_file(&link_dir.join("sub").join("Cargo.toml"), "x").is_err());
        assert!(!real_dir.join("sub").exists());

        let real_file = real_dir.join("orig.toml");
        let link_file = real_dir.join("link.toml");
        assert!(fs::write(&real_file, "orig").is_ok());
        assert!(symlink(&real_file, &link_file).is_ok());
        assert!(write_file(&link_file, "evil").is_err());
        assert_eq!(fs::read_to_string(&real_file).ok().as_deref(), Some("orig"));
        let _ = fs::remove_dir_all(&dir);
    }
}
