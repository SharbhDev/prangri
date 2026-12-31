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
            Ok(meta) if crate::is_symlink_or_reparse(&meta) => {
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
    ActionItem, ButtonBar, DesignSystem, DisplayOp, KeyModifiers, KitError, KitHandle, KitSurface,
    PRANGRI_DARK, PRANGRI_LIGHT, PnKitHost, PointerButton, Rect, SrxDisplayList, TextField,
    WidgetAction, WidgetEvent, WidgetId, WidgetKey,
};

fn main() {
    let host = PnKitHost::new().expect(\"host\");
    let err = host.check_window_feature().expect_err(\"headless build must reject window\");
    assert_eq!(err, KitError::WindowFeatureDisabled);
    let msg = err.to_string();
    assert!(msg.contains(\"window\"));
    assert!(msg.contains(\"cargo add pn-kit --features window\"));

    let _marker: fn(KitHandle<KitSurface>, &DesignSystem) = |_, _| {};
    let _theme_pair = (PRANGRI_DARK, PRANGRI_LIGHT);
    let _list = SrxDisplayList::new();
    let _rect = Rect::new(0, 0, 320, 200);
    let _op_name = std::any::type_name::<DisplayOp>();

    let bar_id = WidgetId(1);
    let mut bar = ButtonBar::new(bar_id, \"Hello\", vec![ActionItem::new(1, \"Hello\")]);
    assert_eq!(
        bar.handle_event(&WidgetEvent::FocusChanged { focused: Some(bar_id) }),
        WidgetAction::Redraw
    );
    assert_eq!(
        bar.handle_event(&WidgetEvent::PointerDown {
            x: 8,
            y: 8,
            button: PointerButton::Primary,
            now_ms: 1,
        }),
        WidgetAction::Activated { widget_id: bar_id, item_index: 0 }
    );

    let field_id = WidgetId(2);
    let mut field = TextField::new(field_id, \"Name\", \"Type\", 64);
    assert_eq!(
        field.handle_event(&WidgetEvent::FocusChanged { focused: Some(field_id) }),
        WidgetAction::Redraw
    );
    assert_eq!(
        field.handle_event(&WidgetEvent::Key {
            key: WidgetKey::Char('A'),
            modifiers: KeyModifiers::none(),
            now_ms: 2,
        }),
        WidgetAction::TextChanged { widget_id: field_id }
    );
    assert_eq!(field.text(), \"A\");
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
    #[cfg(unix)]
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
