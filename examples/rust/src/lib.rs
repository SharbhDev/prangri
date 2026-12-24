//! Standalone zero-dependency pure-Rust starter rendering a `320x180` three-band Prangri frame.

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use pn_core::{Rect, RenderBackend, SrxDisplayList};
use pn_diff::{PixelDiffConfig, decode_ppm, diff_surfaces};
use pn_layout::{LineRenderPath, classify_line};
use pn_render::SoftwareCompositor;
use pn_sbc::{RiskTier, SbcThemeId, theme_swatches};
use pn_widgets::{CodeEditorWidget, SafetyCapsuleCard};

/// Starter frame width in pixels.
pub const FRAME_WIDTH: u32 = 320;

/// Starter frame height in pixels.
pub const FRAME_HEIGHT: u32 = 180;

/// Deterministic JSON summary emitted after rendering and roundtrip verification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StarterReport {
    pub theme: &'static str,
    pub cvd_safe: bool,
    pub width: u32,
    pub height: u32,
    pub display_ops: usize,
    pub ppm_bytes: usize,
    pub fnv1a64: u64,
    pub passed: bool,
}

impl StarterReport {
    /// Formats the starter report as a single-line JSON object.
    #[must_use]
    pub fn to_json(&self) -> String {
        format!(
            "{{\"theme\":\"{}\",\"cvd_safe\":{},\"width\":{},\"height\":{},\"display_ops\":{},\"ppm_bytes\":{},\"fnv1a64\":\"0x{:016x}\",\"passed\":{}}}",
            self.theme,
            self.cvd_safe,
            self.width,
            self.height,
            self.display_ops,
            self.ppm_bytes,
            self.fnv1a64,
            self.passed
        )
    }
}

/// Parses a starter theme slug (`dark`, `light`, `hc-dark`, `hc-light`).
pub fn parse_theme(raw: &str) -> Result<SbcThemeId, String> {
    match raw {
        "dark" => Ok(SbcThemeId::SharbhDark),
        "light" => Ok(SbcThemeId::SharbhLight),
        "hc-dark" => Ok(SbcThemeId::HcDark),
        "hc-light" => Ok(SbcThemeId::HcLight),
        other => Err(format!(
            "unknown --theme '{other}' (expected dark, light, hc-dark, or hc-light)"
        )),
    }
}

/// Renders the `320x180` starter frame, encodes binary `P6` PPM, and verifies bit-exact roundtrip.
pub fn render_starter_frame(
    theme: SbcThemeId,
    cvd_safe: bool,
) -> Result<(StarterReport, Vec<u8>), String> {
    let swatches = theme_swatches(theme);
    let mut list = SrxDisplayList::new();

    let lines = vec![
        "fn main() { println!(\"prangri\"); }".to_owned(),
        "नमस्ते prangri".to_owned(),
        "let safe_gate = true;".to_owned(),
    ];
    let editor = CodeEditorWidget::new(1, "Starter Editor", lines.clone(), 92);
    editor
        .paint(Rect::new(8, 8, 304, 92), theme, &mut list)
        .map_err(|e| format!("editor paint failed: {e:?}"))?;

    let capsule = SafetyCapsuleCard::new(
        2,
        "Action Approval",
        "Review command before execute.",
        RiskTier::High,
        cvd_safe,
    );
    capsule
        .paint(Rect::new(8, 108, 304, 64), theme, &mut list)
        .map_err(|e| format!("safety capsule paint failed: {e:?}"))?;

    let display_ops = list.ops().len();
    let mut comp = SoftwareCompositor::new(FRAME_WIDTH, FRAME_HEIGHT, swatches.bg_canvas)
        .map_err(|e| format!("compositor init failed: {e:?}"))?;
    let mut glyph_buf = String::new();
    for (idx, line) in lines.iter().enumerate() {
        glyph_buf.push_str(line);
        if matches!(classify_line(line), LineRenderPath::ShapedComplex) {
            comp.register_shaped_run(((idx as u64) << 16) ^ (line.len() as u64), line);
        }
    }
    comp.set_glyph_buffer(&glyph_buf);
    let zero_damage: [Rect; 0] = [];
    comp.submit_frame(&list, &zero_damage)
        .map_err(|e| format!("frame submit failed: {e:?}"))?;

    let ppm = comp.surface().encode_ppm();
    let decoded = decode_ppm(&ppm).map_err(|e| format!("ppm decode failed: {e:?}"))?;
    let diff = diff_surfaces(
        comp.surface(),
        &decoded,
        PixelDiffConfig {
            max_channel_delta: 0,
            max_diff_ratio_ppm: 0,
        },
    )
    .map_err(|e| format!("surface diff failed: {e:?}"))?;

    let report = StarterReport {
        theme: theme.slug(),
        cvd_safe,
        width: FRAME_WIDTH,
        height: FRAME_HEIGHT,
        display_ops,
        ppm_bytes: ppm.len(),
        fnv1a64: diff.left_fnv1a64,
        passed: diff.passed && diff.diff_pixels == 0 && diff.left_fnv1a64 == diff.right_fnv1a64,
    };
    if !report.passed {
        return Err(format!("PPM roundtrip mismatch: {}", diff.to_json()));
    }
    Ok((report, ppm))
}
