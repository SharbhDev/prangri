//! Live Linux KMS/DRM host for the `srx-sbc` scene (`pn-ffi --features sbc-kms`).

#![deny(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use std::env;
use std::process::ExitCode;

use pn_ffi::sbc_kms::{KmsDisplay, drm_device_path, probe_drm};
use pn_sbc::{
    Cell, DisplaySurface, HeadlessDisplay, PaneId, PixelColor, PlaneCaps, RiskTier,
    SLOT_FG_PRIMARY, SbcFormat, SbcScene, SbcThemeId, WorkspaceKind, argb_to_rgb,
    build_theme_palette, pack_rgb565, sbc_blitter_within_1080p_cap,
};

enum ParsedCli {
    Help,
    Run(CliArgs),
}

struct CliArgs {
    width: u32,
    height: u32,
    frames: u32,
    probe_only: bool,
}

fn parse_args() -> Result<ParsedCli, String> {
    let mut args = CliArgs {
        width: 1280,
        height: 720,
        frames: 1,
        probe_only: false,
    };
    let mut raw = env::args().skip(1);
    while let Some(arg) = raw.next() {
        match arg.as_str() {
            "--help" | "-h" => return Ok(ParsedCli::Help),
            "--probe" => args.probe_only = true,
            "--frames" => {
                let value = raw
                    .next()
                    .ok_or_else(|| "missing integer value for --frames".to_owned())?;
                args.frames = value
                    .parse::<u32>()
                    .map_err(|e| format!("invalid --frames '{value}': {e}"))?;
            }
            "--width" => {
                let value = raw
                    .next()
                    .ok_or_else(|| "missing integer value for --width".to_owned())?;
                args.width = value
                    .parse::<u32>()
                    .map_err(|e| format!("invalid --width '{value}': {e}"))?;
            }
            "--height" => {
                let value = raw
                    .next()
                    .ok_or_else(|| "missing integer value for --height".to_owned())?;
                args.height = value
                    .parse::<u32>()
                    .map_err(|e| format!("invalid --height '{value}': {e}"))?;
            }
            other => {
                return Err(format!(
                    "unknown argument '{other}' (expected --probe --frames N --width W --height H)"
                ));
            }
        }
    }
    Ok(ParsedCli::Run(args))
}

fn print_help() {
    println!(
        "srx-sbc-kms: live Linux KMS/DRM host for the Prangri SBC scene\n\
         \n\
         USAGE:\n\
         \tsrx-sbc-kms [--probe] [--frames N] [--width W] [--height H]"
    );
}

fn scene_colors(
    format: SbcFormat,
    palette: &pn_sbc::C8Palette,
) -> Result<(PixelColor, PixelColor), String> {
    match format {
        SbcFormat::C8 => Ok((PixelColor::Indexed(SLOT_FG_PRIMARY), PixelColor::Indexed(0))),
        SbcFormat::Rgb565 => {
            let (fr, fg, fb) = argb_to_rgb(palette.get(SLOT_FG_PRIMARY).unwrap_or(0x00FF_FFFF));
            let (br, bg, bb) = argb_to_rgb(palette.get(0).unwrap_or(0));
            Ok((
                PixelColor::Rgb565(pack_rgb565(fr, fg, fb)),
                PixelColor::Rgb565(pack_rgb565(br, bg, bb)),
            ))
        }
        SbcFormat::Unknown => Err("unsupported scanout format".to_owned()),
    }
}

fn run_host(args: CliArgs) -> Result<(), String> {
    let path = drm_device_path();
    let probe = probe_drm(Some(path.as_path())).map_err(|e| format!("KMS probe failed: {e}"))?;
    if args.probe_only {
        println!(
            "{{\"device\":\"{}\",\"has_c8\":{},\"has_gamma_lut\":{},\"format\":\"{:?}\",\"connector_width\":{},\"connector_height\":{}}}",
            probe.device,
            probe.caps.has_c8 != 0,
            probe.caps.has_gamma_lut != 0,
            probe.selected_format,
            probe.connector_width,
            probe.connector_height
        );
        return Ok(());
    }
    if args.frames == 0 || args.frames > 100_000 {
        return Err(format!("frames must be in 1..=100000, got {}", args.frames));
    }
    if args.width == 0 || args.height == 0 {
        return Err("width and height must be non-zero".to_owned());
    }

    let mut kms = KmsDisplay::open(args.width, args.height, Some(path.as_path()))
        .map_err(|e| format!("KMS open failed: {e}"))?;
    let width = kms.width();
    let height = kms.height();
    if !sbc_blitter_within_1080p_cap(width, height) {
        return Err(format!("KMS mode {width}x{height} exceeds the 1080p cap"));
    }
    let caps = PlaneCaps::new(kms.format() == SbcFormat::C8, kms.caps().has_gamma_lut != 0);
    let palette = build_theme_palette(SbcThemeId::PrangriDark);
    let (fg, bg) = scene_colors(kms.format(), &palette)?;
    let mut display = HeadlessDisplay::new(width, height, caps)
        .map_err(|e| format!("HeadlessDisplay::new failed: {e}"))?;
    if display.format() != kms.format() {
        return Err(format!(
            "software format {:?} does not match KMS format {:?}",
            display.format(),
            kms.format()
        ));
    }
    let mut scene = SbcScene::new(
        width,
        height,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
        fg,
        bg,
    )
    .map_err(|e| format!("SbcScene::new failed: {e}"))?;

    for frame in 0..args.frames {
        if let Some(editor) = scene.pane_mut(PaneId::Editor) {
            let cols = editor.cols().max(1);
            let col = frame % cols;
            let ch = if frame % 2 == 0 { 'A' } else { 'B' };
            let _ = editor
                .set_cell(col, 0, Cell::new(ch, fg, bg))
                .map_err(|e| format!("editor set_cell failed: {e}"))?;
        }
        let _ = display
            .render_and_present(&mut scene, &palette)
            .map_err(|e| format!("render frame {frame} failed: {e}"))?;
        let spec = display.spec();
        kms.present(
            display.framebuffer().front_bytes(),
            spec.stride_bytes,
            Some(&palette),
        )
        .map_err(|e| format!("KMS present failed: {e}"))?;
    }

    println!(
        "{{\"binary\":\"srx-sbc-kms\",\"device\":\"{}\",\"width\":{},\"height\":{},\"format\":\"{:?}\",\"frames\":{},\"busy_write_rejects\":{},\"idle_timers\":0}}",
        probe.device,
        width,
        height,
        kms.format(),
        display.presented_frames(),
        display.swap_state().busy_write_rejects
    );
    Ok(())
}

fn main() -> ExitCode {
    match parse_args() {
        Ok(ParsedCli::Help) => {
            print_help();
            ExitCode::SUCCESS
        }
        Ok(ParsedCli::Run(args)) => match run_host(args) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("srx-sbc-kms error: {err}");
                ExitCode::FAILURE
            }
        },
        Err(err) => {
            eprintln!("srx-sbc-kms error: {err}");
            ExitCode::FAILURE
        }
    }
}
