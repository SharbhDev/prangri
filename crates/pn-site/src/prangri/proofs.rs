use crate::core::error::SiteError;
use crate::core::png::{
    encode_indexed_c8, encode_rgb8, encode_rgba8, has_multiple_colors_c8, has_multiple_colors_rgb,
    has_multiple_colors_rgba,
};
use crate::core::verify::PROOF_PNG_HARD_CAP;

fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}
use pn_core::{FidelityMode, FidelityProfile, OverlayEntry, OverlayLayer, Rect};
use pn_diff::{render_diff_heatmap, render_theme_swatch_sheet};
use pn_sbc::{
    DisplaySurface, PaneId, PlaneCaps, QuantizedPaletteAuditReport, RiskTier, SbcHost, SbcThemeId,
    SbcViewModel, WorkspaceKind, audit_all_quantized_themes, unpack_rgb565,
};
use pn_shell::{
    GateSuiteReport, PrangriWorkbench, SurfacePreset, render_surface_preset, run_all_gates,
};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(unix)]
const fn unix_o_nofollow() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios"
    ))]
    {
        0x0100
    }
    #[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
    {
        0o100000
    }
    #[cfg(all(
        target_os = "linux",
        not(any(target_arch = "aarch64", target_arch = "arm"))
    ))]
    {
        0x2_0000
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios",
        target_os = "linux"
    )))]
    {
        0
    }
}

#[cfg(unix)]
const fn unix_o_nonblock() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios"
    ))]
    {
        0x0004
    }
    #[cfg(target_os = "linux")]
    {
        0x0800
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios",
        target_os = "linux"
    )))]
    {
        0
    }
}

fn reject_symlink_dir(dir: &Path) -> Result<(), SiteError> {
    match fs::symlink_metadata(dir) {
        Ok(meta) => {
            if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
                return Err(SiteError::SecurityViolation(format!(
                    "directory '{}' must be a regular non-symlink directory",
                    dir.display()
                )));
            }
            Ok(())
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(SiteError::Io(e)),
    }
}

fn reject_symlink_or_nonfile(path: &Path) -> Result<(), SiteError> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if meta.file_type().is_symlink() || !meta.file_type().is_file() {
                return Err(SiteError::SecurityViolation(format!(
                    "path '{}' must be a regular non-symlink file",
                    path.display()
                )));
            }
            Ok(())
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(SiteError::Io(e)),
    }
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

pub(crate) fn ensure_real_dir(dir: &Path) -> Result<(), SiteError> {
    for ancestor in dir.ancestors() {
        if ancestor.as_os_str().is_empty() || is_system_root_symlink(ancestor) {
            continue;
        }
        if let Ok(meta) = fs::symlink_metadata(ancestor)
            && (meta.file_type().is_symlink() || !meta.file_type().is_dir())
        {
            return Err(SiteError::SecurityViolation(format!(
                "directory ancestor '{}' must be a regular non-symlink directory",
                ancestor.display()
            )));
        }
    }
    reject_symlink_dir(dir)?;
    fs::create_dir_all(dir)?;
    reject_symlink_dir(dir)
}

pub(crate) fn write_regular_atomic(path: &Path, bytes: &[u8]) -> Result<(), SiteError> {
    static TMP_SEQ: AtomicU64 = AtomicU64::new(0);
    reject_symlink_or_nonfile(path)?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    reject_symlink_dir(parent)?;
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("site");
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = parent.join(format!(".{name}.{}.{seq}.tmp", std::process::id()));
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(unix_o_nofollow() | unix_o_nonblock());
    }
    let mut file = opts.open(&tmp)?;
    let fmeta = match file.metadata() {
        Ok(m) => m,
        Err(e) => {
            let _ = fs::remove_file(&tmp);
            return Err(SiteError::Io(e));
        }
    };
    if !fmeta.file_type().is_file() {
        drop(file);
        let _ = fs::remove_file(&tmp);
        return Err(SiteError::SecurityViolation(format!(
            "temp file '{}' is not a regular file",
            tmp.display()
        )));
    }
    if let Err(e) = file.write_all(bytes).and_then(|()| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(&tmp);
        return Err(SiteError::Io(e));
    }
    drop(file);
    if let Err(e) = reject_symlink_or_nonfile(path) {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        SiteError::Io(e)
    })
}

pub const PROOF_WIDTH: u32 = 640;
pub const PROOF_HEIGHT: u32 = 360;

#[derive(Debug, Clone)]
pub struct ProofArtifact {
    pub id: &'static str,
    pub filename: &'static str,
    pub rel_asset: String,
    pub title: &'static str,
    pub format_label: &'static str,
    pub producer: &'static str,
    pub caption: &'static str,
    pub alt: &'static str,
    pub width: u32,
    pub height: u32,
    pub bytes: usize,
    pub fnv1a64: String,
}

#[derive(Debug, Clone)]
pub struct ProofBundle {
    pub artifacts: Vec<ProofArtifact>,
    pub g13_audit: QuantizedPaletteAuditReport,
    pub gate_report: GateSuiteReport,
}

/// Runs Prangri's pure-CPU crates (`pn-sbc`, `pn-diff`, `pn-render`, `pn-shell`) to emit
/// real deterministic PNG proof images, G13 contrast audit, and all live gate verdicts.
pub fn generate_proofs(out_dir: &Path) -> Result<ProofBundle, SiteError> {
    let proofs_dir = out_dir.join("assets/proofs");
    ensure_real_dir(&proofs_dir)?;

    let gate_report = run_all_gates();
    if !gate_report.all_passed {
        let failed: Vec<&str> = gate_report
            .gates
            .iter()
            .filter(|g| !g.passed)
            .map(|g| g.id)
            .collect();
        return Err(SiteError::GateFailure(format!(
            "pn-shell gate suite failed: {}",
            failed.join(", ")
        )));
    }
    let gates_total = gate_report.gates.len();

    let artifacts = vec![
        // 1. SBC W2 4-pane C8 Indexed (Dark)
        emit_sbc_c8(
            &proofs_dir,
            "c8-dark",
            "sbc-w2-c8-dark.png",
            "SBC 4-Pane Workspace (C8 Dark)",
            "pn-sbc::SbcHost (C8 indexed PLTE)",
            "Indexed-color PNG color type 3 encoded directly from hardware C8 LUT slots.",
            "Prangri SBC four-pane IDE rendered by pn-sbc in dark C8 indexed mode.",
            SbcThemeId::PrangriDark,
            RiskTier::High,
            false,
        )?,
        // 2. SBC W2 4-pane C8 Indexed (CVD-Safe)
        emit_sbc_c8(
            &proofs_dir,
            "c8-cvd",
            "sbc-w2-c8-cvd.png",
            "SBC 4-Pane Workspace (C8 CVD-Safe)",
            "pn-sbc::SbcHost (C8 CVD bank 16..32)",
            "Color-vision deficiency Safety Capsule palette bank locked in hardware slots 16..32.",
            "Prangri SBC four-pane IDE rendered by pn-sbc with colorblind-safe palette bank active.",
            SbcThemeId::PrangriDark,
            RiskTier::High,
            true,
        )?,
        // 3. SBC W2 4-pane C8 Indexed (Light)
        emit_sbc_c8(
            &proofs_dir,
            "c8-light",
            "sbc-w2-c8-light.png",
            "SBC 4-Pane Workspace (C8 Light)",
            "pn-sbc::SbcHost (C8 indexed PLTE)",
            "Light polarity quantized C8 palette rendered directly from brand/themes/prangri.toml.",
            "Prangri SBC four-pane IDE rendered by pn-sbc in light C8 indexed mode.",
            SbcThemeId::PrangriLight,
            RiskTier::Low,
            false,
        )?,
        // 4. SBC W2 4-pane RGB565 fallback (Dark)
        emit_sbc_rgb565(
            &proofs_dir,
            "rgb565-dark",
            "sbc-w2-rgb565-dark.png",
            "SBC 4-Pane Workspace (RGB565 Fallback)",
            "pn-sbc::SbcHost (RGB565 5-6-5)",
            "Double-buffered RGB565 fallback unpacked via hardware bit replication.",
            "Prangri SBC four-pane IDE rendered by pn-sbc in RGB565 fallback format.",
            SbcThemeId::PrangriDark,
            RiskTier::High,
            false,
        )?,
        // 5. Integrated 3-band SoftwareCompositor workbench (RGBA8)
        emit_workbench_rgba(
            &proofs_dir,
            "wb-dark",
            "workbench-rgba-dark.png",
            "3-Band Compositor Workbench (RGBA8)",
            "pn-shell::PrangriWorkbench + pn-render",
            "Integrated four-pane workbench rendered through the 3-band software compositor.",
            "PrangriWorkbench four-pane desktop layout rendered by pn-render in RGBA8.",
            false,
            gates_total,
        )?,
        // 6. Integrated 3-band SoftwareCompositor with SafetyModal overlay (INV-GUI-08)
        emit_workbench_rgba(
            &proofs_dir,
            "wb-overlay",
            "workbench-rgba-overlay.png",
            "SafetyModal Occlusion Proof (INV-GUI-08)",
            "pn-shell::PrangriWorkbench (Band 2 Overlay)",
            "Fail-closed modal overlay composited in Band 2 over the four-pane workspace.",
            "PrangriWorkbench showing a sealed SafetyModal overlay in compositor Band 2.",
            true,
            gates_total,
        )?,
        // 7. Curated CVD-safe swatch sheet (pn-diff, VER-SURF-66)
        emit_diff_swatch(
            &proofs_dir,
            "diff-swatch-cvd",
            "pn-diff-swatch-dark-cvd.png",
            "Theme & SafetyCapsule Swatch Sheet (CVD-Safe)",
            "pn-diff::render_theme_swatch_sheet",
            "Six core swatches and four sealed SafetyCapsule cards rendered from PrangriDark CVD bank.",
            "PrangriDark colorblind-safe swatch sheet emitted by pn-diff during site build.",
            SbcThemeId::PrangriDark,
            true,
        )?,
        // 8. Normal vs CVD-safe pixeldiff heatmap (pn-diff, VER-SURF-66)
        emit_diff_heatmap(
            &proofs_dir,
            "diff-heatmap-cvd",
            "pn-diff-heatmap-cvd.png",
            "Normal vs. CVD-Safe Pixeldiff Heatmap",
            "pn-diff::render_diff_heatmap",
            "Exact per-pixel regression heatmap isolating SafetyCapsule bank shifts between normal and CVD modes.",
            "High-contrast pixeldiff heatmap emitted by pn-diff comparing normal and CVD-safe swatch sheets.",
            SbcThemeId::PrangriDark,
        )?,
        // 9. Adaptive Fidelity F2 Flat proof specimen
        emit_fidelity_proof(
            &proofs_dir,
            "fidelity-f2",
            "proof-fidelity-f2.png",
            "Adaptive Fidelity F2 Flat",
            "pn-shell::PrangriWorkbench + FidelityControlWidget",
            "Sharp flat panels with zero shadows and zero blur under pinned F2 Flat mode.",
            "PrangriWorkbench rendering the F2 Flat FidelityPopover control.",
            FidelityProfile::F2,
            gates_total,
        )?,
        // 10. Adaptive Fidelity F3 Balanced proof specimen
        emit_fidelity_proof(
            &proofs_dir,
            "fidelity-f3",
            "proof-fidelity-f3.png",
            "Adaptive Fidelity F3 Balanced",
            "pn-shell::PrangriWorkbench + FidelityControlWidget",
            "Balanced tier with APCA contrast scrim and non-safety elevation shadows.",
            "PrangriWorkbench rendering the F3 Balanced FidelityPopover control.",
            FidelityProfile::F3,
            gates_total,
        )?,
        // 11. Adaptive Fidelity F4 Layered proof specimen
        emit_fidelity_proof(
            &proofs_dir,
            "fidelity-f4",
            "proof-fidelity-f4.png",
            "Adaptive Fidelity F4 Layered",
            "pn-shell::PrangriWorkbench + FidelityControlWidget",
            "Layered desktop tier with finite settle pass and opaque SealedSafety boundary.",
            "PrangriWorkbench rendering the F4 Layered FidelityPopover control.",
            FidelityProfile::F4,
            gates_total,
        )?,
        // 12-14. Phase-S1 design system surface showcase proofs (SBC, Desktop, Web)
        emit_showcase_surface_proof(
            &proofs_dir,
            "showcase-sbc",
            "showcase-sbc.png",
            "Design System Showcase (SBC 640x360 1x)",
            "pn-shell::render_surface_preset(Sbc)",
            "PRANGRI_DARK design system preset rendered at 640x360 1x without SDF AA.",
            "Prangri design system showcase card rendered for SBC 1x surface.",
            SurfacePreset::Sbc,
        )?,
        emit_showcase_surface_proof(
            &proofs_dir,
            "showcase-desktop",
            "showcase-desktop.png",
            "Design System Showcase (Desktop 1280x720 2x)",
            "pn-shell::render_surface_preset(Desktop)",
            "PRANGRI_DARK design system preset rendered at 1280x720 2x with integer SDF AA.",
            "Prangri design system showcase card rendered for Desktop 2x surface.",
            SurfacePreset::Desktop,
        )?,
        emit_showcase_surface_proof(
            &proofs_dir,
            "showcase-web",
            "showcase-web.png",
            "Design System Showcase (Web 1280x720 2x)",
            "pn-shell::render_surface_preset(Web)",
            "PRANGRI_DARK design system preset rendered at 1280x720 2x matching Web wire playback.",
            "Prangri design system showcase card rendered for Web 2x surface.",
            SurfacePreset::Web,
        )?,
    ];

    let g13_audit = audit_all_quantized_themes();
    if !g13_audit.passed {
        return Err(SiteError::GateFailure(format!(
            "G13 quantized theme audit failed ({} states checked).",
            g13_audit.states_checked
        )));
    }

    Ok(ProofBundle {
        artifacts,
        g13_audit,
        gate_report,
    })
}

#[allow(clippy::too_many_arguments)]
fn emit_sbc_c8(
    proofs_dir: &Path,
    id: &'static str,
    filename: &'static str,
    title: &'static str,
    producer: &'static str,
    caption: &'static str,
    alt: &'static str,
    theme: SbcThemeId,
    risk_tier: RiskTier,
    cvd_safe: bool,
) -> Result<ProofArtifact, SiteError> {
    let caps = PlaneCaps {
        has_c8: 1,
        has_gamma_lut: 1,
        reserved: 0,
    };
    let mut host = SbcHost::new(
        PROOF_WIDTH,
        PROOF_HEIGHT,
        caps,
        theme,
        WorkspaceKind::IdeFull,
        risk_tier,
        cvd_safe,
    )
    .map_err(|e| SiteError::GateFailure(format!("SbcHost init ({id}): {e}")))?;
    let mut vm = SbcViewModel::sample_ide(theme, cvd_safe);
    vm.risk_tier = risk_tier;
    host.apply_view_model(&vm)
        .map_err(|e| SiteError::GateFailure(format!("SbcHost apply ({id}): {e}")))?;
    host.flush_to_idle()
        .map_err(|e| SiteError::GateFailure(format!("SbcHost flush ({id}): {e}")))?;

    let spec = host.display().spec();
    let front = host.display().framebuffer().front_bytes();
    let stride = spec.stride_bytes as usize;
    if !has_multiple_colors_c8(front, stride, spec.width, spec.height) {
        return Err(SiteError::GateFailure(format!(
            "Proof {id} produced a blank single-color C8 framebuffer."
        )));
    }
    let png = encode_indexed_c8(
        spec.width,
        spec.height,
        stride,
        front,
        host.palette().entries(),
    )?;
    let digest = format!("{:016x}", fnv1a64(&png));
    let bytes = png.len();
    write_regular_atomic(&proofs_dir.join(filename), &png)?;

    Ok(ProofArtifact {
        id,
        filename,
        rel_asset: format!("proofs/{filename}"),
        title,
        format_label: "C8 Indexed (PNG PLTE)",
        producer,
        caption,
        alt,
        width: spec.width,
        height: spec.height,
        bytes,
        fnv1a64: digest,
    })
}

#[allow(clippy::too_many_arguments)]
fn emit_sbc_rgb565(
    proofs_dir: &Path,
    id: &'static str,
    filename: &'static str,
    title: &'static str,
    producer: &'static str,
    caption: &'static str,
    alt: &'static str,
    theme: SbcThemeId,
    risk_tier: RiskTier,
    cvd_safe: bool,
) -> Result<ProofArtifact, SiteError> {
    let caps = PlaneCaps {
        has_c8: 0,
        has_gamma_lut: 0,
        reserved: 0,
    };
    let mut host = SbcHost::new(
        PROOF_WIDTH,
        PROOF_HEIGHT,
        caps,
        theme,
        WorkspaceKind::IdeFull,
        risk_tier,
        cvd_safe,
    )
    .map_err(|e| SiteError::GateFailure(format!("SbcHost init ({id}): {e}")))?;
    let mut vm = SbcViewModel::sample_ide(theme, cvd_safe);
    vm.risk_tier = risk_tier;
    host.apply_view_model(&vm)
        .map_err(|e| SiteError::GateFailure(format!("SbcHost apply ({id}): {e}")))?;
    host.flush_to_idle()
        .map_err(|e| SiteError::GateFailure(format!("SbcHost flush ({id}): {e}")))?;

    let spec = host.display().spec();
    let front = host.display().framebuffer().front_bytes();
    let stride = spec.stride_bytes as usize;
    let w = spec.width as usize;
    let h = spec.height as usize;
    let mut rgb = Vec::with_capacity(w * h * 3);
    for y in 0..h {
        let row_start = y * stride;
        for x in 0..w {
            let off = row_start + x * 2;
            let lo = front.get(off).copied().unwrap_or(0);
            let hi = front.get(off + 1).copied().unwrap_or(0);
            let (r, g, b) = unpack_rgb565(u16::from_le_bytes([lo, hi]));
            rgb.push(r);
            rgb.push(g);
            rgb.push(b);
        }
    }
    if !has_multiple_colors_rgb(&rgb) {
        return Err(SiteError::GateFailure(format!(
            "Proof {id} produced a blank single-color RGB565 framebuffer."
        )));
    }
    let png = encode_rgb8(spec.width, spec.height, &rgb)?;
    let digest = format!("{:016x}", fnv1a64(&png));
    let bytes = png.len();
    write_regular_atomic(&proofs_dir.join(filename), &png)?;

    Ok(ProofArtifact {
        id,
        filename,
        rel_asset: format!("proofs/{filename}"),
        title,
        format_label: "RGB565 -> RGB8 PNG",
        producer,
        caption,
        alt,
        width: spec.width,
        height: spec.height,
        bytes,
        fnv1a64: digest,
    })
}

#[allow(clippy::too_many_arguments)]
fn emit_workbench_rgba(
    proofs_dir: &Path,
    id: &'static str,
    filename: &'static str,
    title: &'static str,
    producer: &'static str,
    caption: &'static str,
    alt: &'static str,
    with_overlay: bool,
    gates_total: usize,
) -> Result<ProofArtifact, SiteError> {
    let mut wb = PrangriWorkbench::new(
        PROOF_WIDTH,
        PROOF_HEIGHT,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::High,
        false,
    )
    .map_err(|e| SiteError::GateFailure(format!("PrangriWorkbench init ({id}): {e}")))?;

    wb.set_pane_text(
        PaneId::Rail,
        "CRATES\npn-core\npn-diff\npn-layout\npn-platform\npn-render\npn-sbc\npn-seam\npn-shell\npn-web\npn-widgets",
    );
    wb.set_pane_text(
        PaneId::Editor,
        "//! PrangriWorkbench 3-band compositor\npub fn step() -> u32 {\n    0 // 0 Hz dormant idle\n}",
    );
    wb.set_pane_text(
        PaneId::Diff,
        "--- a/theme.rs\n+++ b/theme.rs\n+bg_canvas: 0xFF05_1925",
    );
    wb.set_pane_text(
        PaneId::Terminal,
        format!("$ srx-gui gates --json\nOK all_passed=true gates={gates_total}/{gates_total}"),
    );

    if with_overlay {
        wb.open_overlay(OverlayEntry {
            id: 999,
            layer: OverlayLayer::SafetyModal,
            title: "SAFETY POLICY: CONFIRM EGRESS".to_owned(),
            bounds: Rect::new(140, 108, 360, 144),
            traps_focus: true,
        })
        .map_err(|e| SiteError::GateFailure(format!("open_overlay ({id}): {e}")))?;
    }

    wb.step_frame(0)
        .map_err(|e| SiteError::GateFailure(format!("step_frame ({id}): {e}")))?;

    let surf = wb.compositor().surface();
    let pixels = surf.pixels();
    if !has_multiple_colors_rgba(pixels) {
        return Err(SiteError::GateFailure(format!(
            "Proof {id} produced a blank single-color RGBA8 surface."
        )));
    }
    let png = encode_rgba8(surf.width(), surf.height(), pixels)?;
    let digest = format!("{:016x}", fnv1a64(&png));
    let bytes = png.len();
    write_regular_atomic(&proofs_dir.join(filename), &png)?;

    Ok(ProofArtifact {
        id,
        filename,
        rel_asset: format!("proofs/{filename}"),
        title,
        format_label: "RGBA8 3-Band PNG",
        producer,
        caption,
        alt,
        width: surf.width(),
        height: surf.height(),
        bytes,
        fnv1a64: digest,
    })
}

#[allow(clippy::too_many_arguments)]
fn emit_fidelity_proof(
    proofs_dir: &Path,
    id: &'static str,
    filename: &'static str,
    title: &'static str,
    producer: &'static str,
    caption: &'static str,
    alt: &'static str,
    tier: FidelityProfile,
    gates_total: usize,
) -> Result<ProofArtifact, SiteError> {
    let mut wb = PrangriWorkbench::new(
        PROOF_WIDTH,
        PROOF_HEIGHT,
        SbcThemeId::PrangriDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    )
    .map_err(|e| SiteError::GateFailure(format!("PrangriWorkbench init ({id}): {e}")))?;
    let _ = wb.set_fidelity_mode(FidelityMode::Pinned(tier), 0);
    wb.set_pane_text(
        PaneId::Rail,
        "ADAPTIVE\nF0 Terminal\nF1 Embedded\nF2 Flat\nF3 Balanced\nF4 Full",
    );
    wb.set_pane_text(
        PaneId::Editor,
        format!(
            "//! Adaptive Fidelity {}\npub const TIER: u8 = {};",
            tier.name(),
            tier.as_u8()
        ),
    );
    wb.set_pane_text(
        PaneId::Diff,
        "--- a/pacer.rs\n+++ b/pacer.rs\n+ InteractiveNative { refresh_mhz }",
    );
    wb.set_pane_text(
        PaneId::Terminal,
        format!("$ srx-gui gates --json\nOK gates={gates_total}/{gates_total}"),
    );
    wb.open_fidelity_popover(Rect::new(180, 110, 280, 72))
        .map_err(|e| SiteError::GateFailure(format!("open_fidelity_popover ({id}): {e}")))?;
    wb.step_frame(0)
        .map_err(|e| SiteError::GateFailure(format!("step_frame ({id}): {e}")))?;

    let surf = wb.compositor().surface();
    let pixels = surf.pixels();
    if !has_multiple_colors_rgba(pixels) {
        return Err(SiteError::GateFailure(format!(
            "Proof {id} produced a blank single-color RGBA8 surface."
        )));
    }
    let png = encode_rgba8(surf.width(), surf.height(), pixels)?;
    let bytes = png.len();
    if bytes > 102_400 {
        return Err(SiteError::GateFailure(format!(
            "Proof {filename} exceeds 102,400 byte budget ({bytes} bytes)."
        )));
    }
    let digest = format!("{:016x}", fnv1a64(&png));
    write_regular_atomic(&proofs_dir.join(filename), &png)?;

    Ok(ProofArtifact {
        id,
        filename,
        rel_asset: format!("proofs/{filename}"),
        title,
        format_label: "RGBA8 Fidelity PNG",
        producer,
        caption,
        alt,
        width: surf.width(),
        height: surf.height(),
        bytes,
        fnv1a64: digest,
    })
}

#[allow(clippy::too_many_arguments)]
fn emit_diff_swatch(
    proofs_dir: &Path,
    id: &'static str,
    filename: &'static str,
    title: &'static str,
    producer: &'static str,
    caption: &'static str,
    alt: &'static str,
    theme: SbcThemeId,
    cvd_safe: bool,
) -> Result<ProofArtifact, SiteError> {
    let (surf, _) = render_theme_swatch_sheet(theme, cvd_safe)
        .map_err(|e| SiteError::GateFailure(format!("swatch sheet ({id}): {e}")))?;
    let pixels = surf.pixels();
    if !has_multiple_colors_rgba(pixels) {
        return Err(SiteError::GateFailure(format!(
            "Proof {id} produced a blank single-color swatch PNG."
        )));
    }
    let png = encode_rgba8(surf.width(), surf.height(), pixels)?;
    let digest = format!("{:016x}", fnv1a64(&png));
    let bytes = png.len();
    write_regular_atomic(&proofs_dir.join(filename), &png)?;
    Ok(ProofArtifact {
        id,
        filename,
        rel_asset: format!("proofs/{filename}"),
        title,
        format_label: "RGBA8 Swatch PNG",
        producer,
        caption,
        alt,
        width: surf.width(),
        height: surf.height(),
        bytes,
        fnv1a64: digest,
    })
}

#[allow(clippy::too_many_arguments)]
fn emit_diff_heatmap(
    proofs_dir: &Path,
    id: &'static str,
    filename: &'static str,
    title: &'static str,
    producer: &'static str,
    caption: &'static str,
    alt: &'static str,
    theme: SbcThemeId,
) -> Result<ProofArtifact, SiteError> {
    let (normal, _) = render_theme_swatch_sheet(theme, false)
        .map_err(|e| SiteError::GateFailure(format!("normal swatch ({id}): {e}")))?;
    let (cvd, _) = render_theme_swatch_sheet(theme, true)
        .map_err(|e| SiteError::GateFailure(format!("CVD swatch ({id}): {e}")))?;
    let heatmap = render_diff_heatmap(&normal, &cvd, 0)
        .map_err(|e| SiteError::GateFailure(format!("diff heatmap ({id}): {e}")))?;
    let pixels = heatmap.pixels();
    if !has_multiple_colors_rgba(pixels) {
        return Err(SiteError::GateFailure(format!(
            "Proof {id} produced a blank single-color heatmap PNG."
        )));
    }
    let png = encode_rgba8(heatmap.width(), heatmap.height(), pixels)?;
    let digest = format!("{:016x}", fnv1a64(&png));
    let bytes = png.len();
    write_regular_atomic(&proofs_dir.join(filename), &png)?;
    Ok(ProofArtifact {
        id,
        filename,
        rel_asset: format!("proofs/{filename}"),
        title,
        format_label: "RGBA8 Diff Heatmap",
        producer,
        caption,
        alt,
        width: heatmap.width(),
        height: heatmap.height(),
        bytes,
        fnv1a64: digest,
    })
}

#[allow(clippy::too_many_arguments)]
fn emit_showcase_surface_proof(
    proofs_dir: &Path,
    id: &'static str,
    filename: &'static str,
    title: &'static str,
    producer: &'static str,
    caption: &'static str,
    alt: &'static str,
    preset: SurfacePreset,
) -> Result<ProofArtifact, SiteError> {
    let surf = render_surface_preset(preset)
        .map_err(|e| SiteError::GateFailure(format!("showcase preset ({id}): {e}")))?;
    let pixels = surf.pixels();
    if !has_multiple_colors_rgba(pixels) {
        return Err(SiteError::GateFailure(format!(
            "Proof {id} produced a blank single-color PNG."
        )));
    }
    let png = encode_rgba8(surf.width(), surf.height(), pixels)?;
    let bytes = png.len();
    if (bytes as u64) > PROOF_PNG_HARD_CAP {
        return Err(SiteError::BudgetExceeded(format!(
            "Proof {filename} exceeds {PROOF_PNG_HARD_CAP} B cap ({bytes} B)."
        )));
    }
    let digest = format!("{:016x}", fnv1a64(&png));
    write_regular_atomic(&proofs_dir.join(filename), &png)?;
    Ok(ProofArtifact {
        id,
        filename,
        rel_asset: format!("proofs/{filename}"),
        title,
        format_label: "RGBA8 Showcase PNG",
        producer,
        caption,
        alt,
        width: surf.width(),
        height: surf.height(),
        bytes,
        fnv1a64: digest,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_dir(tag: &str) -> PathBuf {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "pn-site-proofs-{tag}-{}-{nanos}-{seq}",
            std::process::id()
        ))
    }

    #[test]
    fn write_regular_atomic_writes_file_cleanly() {
        let dir = unique_temp_dir("ok");
        assert!(ensure_real_dir(&dir).is_ok());
        let p = dir.join("proof.png");
        assert!(write_regular_atomic(&p, b"\x89PNG").is_ok());
        assert_eq!(fs::read(&p).ok().as_deref(), Some(&b"\x89PNG"[..]));
        let _ = fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn write_regular_atomic_rejects_symlink_target() {
        use std::os::unix::fs::symlink;

        let dir = unique_temp_dir("sym");
        let _ = fs::create_dir_all(&dir);
        let outside = dir.join("outside.txt");
        let _ = fs::write(&outside, b"keep");
        let link = dir.join("proof.png");
        let _ = symlink(&outside, &link);
        assert!(write_regular_atomic(&link, b"overwrite").is_err());
        assert_eq!(fs::read(&outside).ok().as_deref(), Some(&b"keep"[..]));

        let real_dir = dir.join("real-dir");
        let _ = fs::create_dir_all(&real_dir);
        let sym_dir = dir.join("sym-dir");
        let _ = symlink(&real_dir, &sym_dir);
        assert!(ensure_real_dir(&sym_dir.join("nested")).is_err());
        assert!(!real_dir.join("nested").exists());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn showcase_proof_pngs_under_100_kib() -> Result<(), SiteError> {
        let dir = unique_temp_dir("showcase");
        ensure_real_dir(&dir)?;
        for (preset, id, file, exp_w, exp_h) in [
            (
                SurfacePreset::Sbc,
                "showcase-sbc",
                "showcase-sbc.png",
                640,
                360,
            ),
            (
                SurfacePreset::Desktop,
                "showcase-desktop",
                "showcase-desktop.png",
                1280,
                720,
            ),
            (
                SurfacePreset::Web,
                "showcase-web",
                "showcase-web.png",
                1280,
                720,
            ),
        ] {
            let art =
                emit_showcase_surface_proof(&dir, id, file, id, "test", "test", "test", preset)?;
            assert_eq!(art.width, exp_w);
            assert_eq!(art.height, exp_h);
            assert!(
                (art.bytes as u64) <= PROOF_PNG_HARD_CAP,
                "{file} exceeded cap: {} B",
                art.bytes
            );
        }
        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }
}
