//! Offline two-profile external consumer compile and SBC isolation verification.

use std::fs;
use std::path::Path;
use std::process::Command;

use crate::to_posix;

fn write_file(path: &Path, contents: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("create_dir_all {}: {e}", parent.display()))?;
    }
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
    let base = repo_root.join("target").join("xtask-consumer-check");
    if base.exists() {
        fs::remove_dir_all(&base)
            .map_err(|e| format!("failed clearing {}: {e}", base.display()))?;
    }
    let crates_dir = to_posix(&repo_root.join("crates"));

    let sbc_dir = base.join("sbc");
    write_file(&sbc_dir.join("Cargo.toml"), &sbc_manifest(&crates_dir))?;
    write_file(&sbc_dir.join("src/main.rs"), SBC_MAIN_RS)?;

    let desktop_dir = base.join("desktop");
    write_file(
        &desktop_dir.join("Cargo.toml"),
        &desktop_manifest(&crates_dir),
    )?;
    write_file(&desktop_dir.join("src/main.rs"), DESKTOP_MAIN_RS)?;

    run_cargo(&sbc_dir, &["run", "--offline", "--no-default-features"])?;
    run_cargo(&desktop_dir, &["check", "--offline"])?;

    fs::remove_dir_all(&base).map_err(|e| format!("failed cleaning {}: {e}", base.display()))?;
    println!("OK: consumer check passed (SBC 0 B tiles + 10-crate desktop offline).");
    Ok(())
}
