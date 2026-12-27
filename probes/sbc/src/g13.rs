//! Headless `G13` `C8`/`RGB565` tear-free soak and `48`-state contrast harness (`G13-HW-KMS-SOAK`).

use std::time::Instant;

use pn_sbc::{
    ALL_THEMES, Cell, DisplaySurface, HeadlessDisplay, PaneId, PixelColor, PlaneCaps, RiskTier,
    SLOT_FG_PRIMARY, SbcFormat, SbcScene, THEME_COUNT, WorkspaceKind, argb_to_rgb,
    audit_all_quantized_themes, audit_all_quantized_themes_apca, build_theme_palette, pack_rgb565,
    sbc_blitter_within_1080p_cap,
};

use crate::percentile_us;

/// Maximum permitted per-format frame count for `pn-sbc-g13-soak`.
pub const MAX_G13_SOAK_FRAMES: u32 = 100_000;

/// Frame-time ceiling matching `30 Hz` SBC target (`33,333 us`).
pub const SBC_BUDGET_30HZ_US: u64 = 33_333;

/// Expected `24` themes x `2` `cvd_safe` modes audit count.
const EXPECTED_CONTRAST_STATES: usize = THEME_COUNT * 2;

/// Configuration for [`run_g13_soak`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct G13SoakConfig {
    pub width: u32,
    pub height: u32,
    pub frames: u32,
}

impl Default for G13SoakConfig {
    fn default() -> Self {
        Self {
            width: 1280,
            height: 720,
            frames: 1_000,
        }
    }
}

/// Deterministic summary emitted by [`run_g13_soak`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct G13SoakReport {
    pub width: u32,
    pub height: u32,
    pub frames_per_format: u32,
    pub c8_frames: u32,
    pub rgb565_frames: u32,
    pub c8_busy_write_rejects: u32,
    pub rgb565_busy_write_rejects: u32,
    pub c8_total_damage_rects: usize,
    pub rgb565_total_damage_rects: usize,
    pub wcag_states_checked: usize,
    pub wcag_passed: bool,
    pub apca_states_checked: usize,
    pub apca_passed: bool,
    pub p50_us: u64,
    pub p95_us: u64,
    pub p99_us: u64,
    pub max_us: u64,
    pub budget_us: u64,
    pub passed: bool,
}

impl G13SoakReport {
    /// Formats the `G13` soak summary as a compact deterministic JSON line.
    #[must_use]
    pub fn to_json(&self) -> String {
        format!(
            "{{\"mode\":\"headless-sbc-g13\",\"width\":{},\"height\":{},\"frames_per_format\":{},\"c8_frames\":{},\"rgb565_frames\":{},\"c8_busy_write_rejects\":{},\"rgb565_busy_write_rejects\":{},\"c8_total_damage_rects\":{},\"rgb565_total_damage_rects\":{},\"wcag_states_checked\":{},\"wcag_passed\":{},\"apca_states_checked\":{},\"apca_passed\":{},\"p50_us\":{},\"p95_us\":{},\"p99_us\":{},\"max_us\":{},\"budget_us\":{},\"passed\":{},\"physical_kms_drm\":\"pending\"}}",
            self.width,
            self.height,
            self.frames_per_format,
            self.c8_frames,
            self.rgb565_frames,
            self.c8_busy_write_rejects,
            self.rgb565_busy_write_rejects,
            self.c8_total_damage_rects,
            self.rgb565_total_damage_rects,
            self.wcag_states_checked,
            self.wcag_passed,
            self.apca_states_checked,
            self.apca_passed,
            self.p50_us,
            self.p95_us,
            self.p99_us,
            self.max_us,
            self.budget_us,
            self.passed,
        )
    }
}

fn run_format_soak(
    cfg: G13SoakConfig,
    caps: PlaneCaps,
    expected_fmt: SbcFormat,
    samples_us: &mut Vec<u64>,
) -> Result<(u32, u32, usize), String> {
    let mut display = HeadlessDisplay::new(cfg.width, cfg.height, caps)
        .map_err(|e| format!("HeadlessDisplay::new failed: {e}"))?;
    if display.format() != expected_fmt {
        return Err(format!(
            "expected format {expected_fmt:?}, got {:?}",
            display.format()
        ));
    }

    let init_palette = build_theme_palette(ALL_THEMES[0]);
    let (fg, bg) = match expected_fmt {
        SbcFormat::C8 => (PixelColor::Indexed(SLOT_FG_PRIMARY), PixelColor::Indexed(0)),
        SbcFormat::Rgb565 => {
            let (fr, fg_c, fb) = argb_to_rgb(init_palette.get(SLOT_FG_PRIMARY).unwrap_or(0xFFFFFF));
            let (br, bg_c, bb) = argb_to_rgb(init_palette.get(0).unwrap_or(0x000000));
            (
                PixelColor::Rgb565(pack_rgb565(fr, fg_c, fb)),
                PixelColor::Rgb565(pack_rgb565(br, bg_c, bb)),
            )
        }
        SbcFormat::Unknown => return Err("unsupported SbcFormat::Unknown".to_owned()),
    };
    let mut scene = SbcScene::new(
        cfg.width,
        cfg.height,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
        fg,
        bg,
    )
    .map_err(|e| format!("SbcScene::new failed: {e}"))?;

    for frame in 0..cfg.frames {
        let theme_idx = ((frame / 50) as usize) % ALL_THEMES.len();
        let palette = build_theme_palette(ALL_THEMES[theme_idx]);
        let ch = if frame % 2 == 0 { 'A' } else { 'B' };
        if let Some(editor) = scene.pane_mut(PaneId::Editor) {
            let cols = editor.cols().max(1);
            let rows = editor.rows().max(1);
            let col = frame % cols;
            let row = (frame / cols) % rows;
            let _ = editor
                .set_cell(col, row, Cell::new(ch, fg, bg))
                .map_err(|e| format!("editor set_cell failed: {e}"))?;
        }
        if let Some(term) = scene.pane_mut(PaneId::Terminal) {
            let rows = term.rows().max(1);
            let row = frame % rows;
            let _ = term
                .set_cell(0, row, Cell::new(ch, fg, bg))
                .map_err(|e| format!("terminal set_cell failed: {e}"))?;
        }
        let start = Instant::now();
        let _ = display
            .render_and_present(&mut scene, &palette)
            .map_err(|e| format!("{expected_fmt:?} frame {frame} failed: {e}"))?;
        let us = start.elapsed().as_micros().min(u128::from(u64::MAX)) as u64;
        samples_us.push(us);
    }

    Ok((
        display.presented_frames(),
        display.swap_state().busy_write_rejects,
        display.total_damage_rects(),
    ))
}

/// Runs `C8` and automatic `RGB565` fallback soaks plus `48`-state `WCAG 2.1` and `APCA-W3` audits.
pub fn run_g13_soak(cfg: G13SoakConfig) -> Result<G13SoakReport, String> {
    if cfg.frames == 0 || cfg.frames > MAX_G13_SOAK_FRAMES {
        return Err(format!(
            "frames must be in 1..={MAX_G13_SOAK_FRAMES}, got {}",
            cfg.frames
        ));
    }
    if cfg.width == 0 || cfg.height == 0 || !sbc_blitter_within_1080p_cap(cfg.width, cfg.height) {
        return Err(format!(
            "dimensions {}x{} exceed G13 1080p cap or are zero",
            cfg.width, cfg.height
        ));
    }

    let mut samples_us = Vec::with_capacity((cfg.frames as usize).saturating_mul(2));
    let (c8_frames, c8_busy_write_rejects, c8_total_damage_rects) = run_format_soak(
        cfg,
        PlaneCaps::new(true, true),
        SbcFormat::C8,
        &mut samples_us,
    )?;
    let (rgb565_frames, rgb565_busy_write_rejects, rgb565_total_damage_rects) = run_format_soak(
        cfg,
        PlaneCaps::new(false, false),
        SbcFormat::Rgb565,
        &mut samples_us,
    )?;

    let wcag = audit_all_quantized_themes();
    let apca = audit_all_quantized_themes_apca();

    samples_us.sort_unstable();
    let p50_us = percentile_us(&samples_us, 50);
    let p95_us = percentile_us(&samples_us, 95);
    let p99_us = percentile_us(&samples_us, 99);
    let max_us = samples_us.last().copied().unwrap_or(0);

    let passed = c8_frames == cfg.frames
        && rgb565_frames == cfg.frames
        && c8_busy_write_rejects == 0
        && rgb565_busy_write_rejects == 0
        && wcag.states_checked == EXPECTED_CONTRAST_STATES
        && apca.states_checked == EXPECTED_CONTRAST_STATES
        && wcag.passed
        && apca.passed
        && p99_us <= SBC_BUDGET_30HZ_US;

    Ok(G13SoakReport {
        width: cfg.width,
        height: cfg.height,
        frames_per_format: cfg.frames,
        c8_frames,
        rgb565_frames,
        c8_busy_write_rejects,
        rgb565_busy_write_rejects,
        c8_total_damage_rects,
        rgb565_total_damage_rects,
        wcag_states_checked: wcag.states_checked,
        wcag_passed: wcag.passed,
        apca_states_checked: apca.states_checked,
        apca_passed: apca.passed,
        p50_us,
        p95_us,
        p99_us,
        max_us,
        budget_us: SBC_BUDGET_30HZ_US,
        passed,
    })
}
