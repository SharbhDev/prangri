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
    pub require_kms: bool,
}

impl Default for G13SoakConfig {
    fn default() -> Self {
        Self {
            width: 1280,
            height: 720,
            frames: 1_000,
            require_kms: false,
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
    pub kms_device: String,
    pub kms_has_c8: bool,
    pub kms_has_gamma_lut: bool,
    pub physical_kms_drm: &'static str,
    pub passed: bool,
    /// `DRM_EVENT_FLIP_COMPLETE` events of the `C8` KMS soak. `0` without KMS.
    pub c8_flip_complete_events: u64,
    /// Vblanks missed between flip submit and completion in the `C8` KMS soak.
    pub c8_missed_vblanks: u64,
    /// `DRM_EVENT_FLIP_COMPLETE` events of the `RGB565` KMS soak. `0` without KMS.
    pub rgb565_flip_complete_events: u64,
    /// Vblanks missed between flip submit and completion in the `RGB565` KMS soak.
    pub rgb565_missed_vblanks: u64,
    /// Contrast states audited on scanout colors after the LUT. `0` without KMS.
    pub post_lut_states_checked: u64,
    /// `true` when every post-LUT state passes. `false` without KMS.
    pub post_lut_passed: bool,
}

impl G13SoakReport {
    /// Formats the `G13` soak summary as a compact deterministic JSON line.
    #[must_use]
    pub fn to_json(&self) -> String {
        format!(
            "{{\"mode\":\"sbc-g13\",\"width\":{},\"height\":{},\"frames_per_format\":{},\"c8_frames\":{},\"rgb565_frames\":{},\"c8_busy_write_rejects\":{},\"rgb565_busy_write_rejects\":{},\"c8_total_damage_rects\":{},\"rgb565_total_damage_rects\":{},\"wcag_states_checked\":{},\"wcag_passed\":{},\"apca_states_checked\":{},\"apca_passed\":{},\"p50_us\":{},\"p95_us\":{},\"p99_us\":{},\"max_us\":{},\"budget_us\":{},\"kms_device\":\"{}\",\"kms_has_c8\":{},\"kms_has_gamma_lut\":{},\"passed\":{},\"physical_kms_drm\":\"{}\",\"c8_flip_complete_events\":{},\"c8_missed_vblanks\":{},\"rgb565_flip_complete_events\":{},\"rgb565_missed_vblanks\":{},\"post_lut_states_checked\":{},\"post_lut_passed\":{}}}",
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
            json_escape(&self.kms_device),
            self.kms_has_c8,
            self.kms_has_gamma_lut,
            self.passed,
            self.physical_kms_drm,
            self.c8_flip_complete_events,
            self.c8_missed_vblanks,
            self.rgb565_flip_complete_events,
            self.rgb565_missed_vblanks,
            self.post_lut_states_checked,
            self.post_lut_passed,
        )
    }

    /// Copies the KMS fields into the `G13-HW-KMS-SOAK` record results.
    #[cfg(feature = "sbc-kms")]
    #[must_use]
    pub fn evidence_results(&self) -> pn_ffi::sbc_evidence::G13Results {
        pn_ffi::sbc_evidence::G13Results {
            kms_device: self.kms_device.clone(),
            kms_has_c8: self.kms_has_c8,
            kms_has_gamma_lut: self.kms_has_gamma_lut,
            c8_flip_complete_events: self.c8_flip_complete_events,
            c8_missed_vblanks: self.c8_missed_vblanks,
            c8_busy_write_rejects: u64::from(self.c8_busy_write_rejects),
            rgb565_flip_complete_events: self.rgb565_flip_complete_events,
            rgb565_missed_vblanks: self.rgb565_missed_vblanks,
            rgb565_busy_write_rejects: u64::from(self.rgb565_busy_write_rejects),
            post_lut_states_checked: self.post_lut_states_checked,
            post_lut_passed: self.post_lut_passed,
        }
    }
}

fn json_escape(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

fn scanout_front(
    display: &HeadlessDisplay,
    palette: &pn_sbc::C8Palette,
    kms: &mut Option<KmsScanout>,
) -> Result<(), String> {
    let Some(scanout) = kms.as_mut() else {
        return Ok(());
    };
    scanout.present(display, palette)
}

#[cfg(feature = "sbc-kms")]
struct KmsScanout {
    inner: pn_ffi::sbc_kms::KmsDisplay,
    format: SbcFormat,
}

#[cfg(not(feature = "sbc-kms"))]
struct KmsScanout;

#[cfg(feature = "sbc-kms")]
impl KmsScanout {
    fn width(&self) -> u32 {
        self.inner.width()
    }

    fn height(&self) -> u32 {
        self.inner.height()
    }

    fn present(
        &mut self,
        display: &HeadlessDisplay,
        palette: &pn_sbc::C8Palette,
    ) -> Result<(), String> {
        if display.format() != self.format {
            return Ok(());
        }
        let spec = display.spec();
        if spec.width != self.inner.width() || spec.height != self.inner.height() {
            return Err(format!(
                "KMS scanout {}x{} does not match framebuffer {}x{}",
                self.inner.width(),
                self.inner.height(),
                spec.width,
                spec.height
            ));
        }
        self.inner
            .present(
                display.framebuffer().front_bytes(),
                spec.stride_bytes,
                Some(palette),
            )
            .map_err(|e| format!("KMS present failed: {e}"))
    }
}

/// Flip counters and the post-LUT audit of one KMS scanout.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct ScanoutResult {
    flips: u64,
    missed: u64,
    post_lut: Option<(u64, bool)>,
}

#[cfg(feature = "sbc-kms")]
impl KmsScanout {
    /// Presents the initial front buffer with `SETCRTC`, so each soak frame is a page flip.
    fn warm_up(
        &mut self,
        display: &HeadlessDisplay,
        palette: &pn_sbc::C8Palette,
    ) -> Result<(), String> {
        self.present(display, palette)
    }

    /// Reads the flip counters and audits the scanout colors after the LUT.
    ///
    /// `C8` programs each theme into `GAMMA_LUT` and reads the blob back from the
    /// kernel. `RGB565` has no LUT, so it audits the 5-6-5 framebuffer colors.
    fn finish(&mut self) -> Result<ScanoutResult, String> {
        use pn_ffi::sbc_evidence::{post_lut_audit, software_lut};
        let stats = self.inner.flip_stats();
        let post_lut = if self.format == SbcFormat::C8 {
            let inner = &mut self.inner;
            post_lut_audit(|theme| {
                inner
                    .program_palette(&build_theme_palette(theme))
                    .and_then(|()| inner.read_gamma_lut())
                    .map_err(|e| format!("GAMMA_LUT readback failed: {e}"))
            })?
        } else {
            post_lut_audit(|theme| Ok(software_lut(theme, SbcFormat::Rgb565)))?
        };
        Ok(ScanoutResult {
            flips: stats.flip_complete_events,
            missed: stats.missed_vblanks,
            post_lut: Some(post_lut),
        })
    }
}

#[cfg(not(feature = "sbc-kms"))]
impl KmsScanout {
    fn warm_up(
        &mut self,
        _display: &HeadlessDisplay,
        _palette: &pn_sbc::C8Palette,
    ) -> Result<(), String> {
        Ok(())
    }

    fn finish(&mut self) -> Result<ScanoutResult, String> {
        Ok(ScanoutResult::default())
    }
}

#[cfg(not(feature = "sbc-kms"))]
impl KmsScanout {
    fn present(
        &mut self,
        _display: &HeadlessDisplay,
        _palette: &pn_sbc::C8Palette,
    ) -> Result<(), String> {
        Ok(())
    }
}

fn soak_cfg_matching_kms(
    cfg: G13SoakConfig,
    kms: &Option<KmsScanout>,
) -> Result<G13SoakConfig, String> {
    #[cfg(feature = "sbc-kms")]
    {
        let mut cfg = cfg;
        if let Some(scanout) = kms.as_ref() {
            cfg.width = scanout.width();
            cfg.height = scanout.height();
            if cfg.width == 0
                || cfg.height == 0
                || !sbc_blitter_within_1080p_cap(cfg.width, cfg.height)
            {
                return Err(format!(
                    "KMS scanout {}x{} exceeds G13 1080p cap or is zero",
                    cfg.width, cfg.height
                ));
            }
        }
        Ok(cfg)
    }
    #[cfg(not(feature = "sbc-kms"))]
    {
        let _ = kms;
        Ok(cfg)
    }
}

fn open_kms_scanout(
    cfg: G13SoakConfig,
    format: SbcFormat,
) -> Result<(Option<KmsScanout>, String, bool, bool), String> {
    #[cfg(feature = "sbc-kms")]
    {
        let path = pn_ffi::sbc_kms::drm_device_path();
        match pn_ffi::sbc_kms::probe_drm(Some(path.as_path())) {
            Ok(probe) => {
                if format == SbcFormat::C8 && probe.selected_format != SbcFormat::C8 {
                    return Ok((
                        None,
                        probe.device,
                        probe.caps.has_c8 != 0,
                        probe.caps.has_gamma_lut != 0,
                    ));
                }
                let display = pn_ffi::sbc_kms::KmsDisplay::open_with_format(
                    cfg.width,
                    cfg.height,
                    Some(path.as_path()),
                    Some(format),
                )
                .map_err(|e| format!("KMS open failed: {e}"))?;
                Ok((
                    Some(KmsScanout {
                        inner: display,
                        format,
                    }),
                    probe.device,
                    probe.caps.has_c8 != 0,
                    probe.caps.has_gamma_lut != 0,
                ))
            }
            Err(err) => {
                if cfg.require_kms {
                    Err(format!("KMS probe failed: {err}"))
                } else {
                    Ok((None, String::new(), false, false))
                }
            }
        }
    }
    #[cfg(not(feature = "sbc-kms"))]
    {
        let _ = format;
        if cfg.require_kms {
            Err("KMS scanout requires probes/sbc --features sbc-kms".to_owned())
        } else {
            Ok((None, String::new(), false, false))
        }
    }
}

fn run_format_soak(
    cfg: G13SoakConfig,
    caps: PlaneCaps,
    expected_fmt: SbcFormat,
    samples_us: &mut Vec<u64>,
    kms: &mut Option<KmsScanout>,
) -> Result<(u32, u32, usize, ScanoutResult), String> {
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
    if let Some(scanout) = kms.as_mut() {
        scanout.warm_up(&display, &init_palette)?;
    }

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
        scanout_front(&display, &palette, kms)?;
        let us = start.elapsed().as_micros().min(u128::from(u64::MAX)) as u64;
        samples_us.push(us);
    }

    let scanout = match kms.as_mut() {
        Some(scanout) => scanout.finish()?,
        None => ScanoutResult::default(),
    };
    Ok((
        display.presented_frames(),
        display.swap_state().busy_write_rejects,
        display.total_damage_rects(),
        scanout,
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
    let (
        c8_scanout,
        c8_frames,
        c8_busy_write_rejects,
        c8_total_damage_rects,
        c8_device,
        c8_has_c8,
        c8_has_gamma,
        c8_kms_live,
        c8_width,
        c8_height,
    ) = {
        let (mut c8_kms, device, has_c8, has_gamma) = open_kms_scanout(cfg, SbcFormat::C8)?;
        let c8_cfg = soak_cfg_matching_kms(cfg, &c8_kms)?;
        let soak = run_format_soak(
            c8_cfg,
            PlaneCaps::new(true, true),
            SbcFormat::C8,
            &mut samples_us,
            &mut c8_kms,
        )?;
        (
            soak.3,
            soak.0,
            soak.1,
            soak.2,
            device,
            has_c8,
            has_gamma,
            c8_kms.is_some(),
            c8_cfg.width,
            c8_cfg.height,
        )
    };
    let (
        rgb_scanout,
        rgb565_frames,
        rgb565_busy_write_rejects,
        rgb565_total_damage_rects,
        rgb_device,
        rgb_has_c8,
        rgb_has_gamma,
        rgb_kms_live,
        rgb_width,
        rgb_height,
    ) = {
        let (mut rgb_kms, device, has_c8, has_gamma) = open_kms_scanout(cfg, SbcFormat::Rgb565)?;
        let rgb_cfg = soak_cfg_matching_kms(cfg, &rgb_kms)?;
        let soak = run_format_soak(
            rgb_cfg,
            PlaneCaps::new(false, false),
            SbcFormat::Rgb565,
            &mut samples_us,
            &mut rgb_kms,
        )?;
        (
            soak.3,
            soak.0,
            soak.1,
            soak.2,
            device,
            has_c8,
            has_gamma,
            rgb_kms.is_some(),
            rgb_cfg.width,
            rgb_cfg.height,
        )
    };
    let kms_device = if !rgb_device.is_empty() {
        rgb_device
    } else {
        c8_device
    };
    let kms_has_c8 = c8_has_c8 || rgb_has_c8;
    let kms_has_gamma_lut = c8_has_gamma || rgb_has_gamma;
    let physical_kms_drm = if rgb_kms_live { "measured" } else { "pending" };
    // C8 scanout audits the read-back LUT; an RGB565-only device audits 5-6-5 colors.
    let (post_lut_states_checked, post_lut_passed) = c8_scanout
        .post_lut
        .or(rgb_scanout.post_lut)
        .unwrap_or((0, false));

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

    let (width, height) = if rgb_kms_live {
        (rgb_width, rgb_height)
    } else if c8_kms_live {
        (c8_width, c8_height)
    } else {
        (cfg.width, cfg.height)
    };

    Ok(G13SoakReport {
        width,
        height,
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
        kms_device,
        kms_has_c8,
        kms_has_gamma_lut,
        physical_kms_drm,
        passed,
        c8_flip_complete_events: c8_scanout.flips,
        c8_missed_vblanks: c8_scanout.missed,
        rgb565_flip_complete_events: rgb_scanout.flips,
        rgb565_missed_vblanks: rgb_scanout.missed,
        post_lut_states_checked,
        post_lut_passed,
    })
}

/// Builds the `G13-HW-KMS-SOAK` `pn-measured-evidence/1` record for one soak run.
///
/// The command names `pn-sbc-g13-soak --require-kms` with the soak settings. The
/// record tag is `Measured` only on a Pi Zero 2 W host. This function writes no file.
#[cfg(feature = "sbc-kms")]
#[must_use]
pub fn g13_evidence_record(
    report: &G13SoakReport,
    cfg: G13SoakConfig,
    commit: &str,
    host: &pn_ffi::sbc_evidence::HostInfo,
    captured_unix: u64,
) -> String {
    let command = format!(
        "pn-sbc-g13-soak --require-kms --frames {} --width {} --height {}",
        cfg.frames, cfg.width, cfg.height
    );
    pn_ffi::sbc_evidence::evidence_record(
        pn_ffi::sbc_evidence::G13_GATE,
        captured_unix,
        host,
        commit,
        &command,
        &report.evidence_results().to_json(),
    )
}
