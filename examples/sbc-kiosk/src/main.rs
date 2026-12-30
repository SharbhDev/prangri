//! `sbc-kiosk` entry point.

#![forbid(unsafe_code)]

use std::process::ExitCode;

use pn_example_sbc_kiosk::{Command, HELP, KioskApp, KioskArgs, parse_args, render_ppm};
use pn_ffi::sbc_kiosk::{KioskOptions, run_kiosk};
use pn_ffi::sbc_kms::drm_device_path;
use pn_sbc::SbcDeviceConfig;

fn run(args: KioskArgs) -> Result<(), String> {
    let config = match &args.config {
        Some(path) => SbcDeviceConfig::load(path).map_err(|e| e.to_string())?,
        None => SbcDeviceConfig::default(),
    };
    if let Some(path) = &args.render_ppm {
        return render_ppm(&config, path);
    }
    let (width, height) = config.resolution.requested_mode();
    let options = KioskOptions {
        name: "sbc-kiosk",
        drm_device: drm_device_path(),
        width,
        height,
        format: config.format,
        inputs: args.inputs,
        require_vt: !args.allow_no_vt,
    };
    let stats = run_kiosk(&options, |surface| KioskApp::new(surface, &config))
        .map_err(|e| e.to_string())?;
    println!(
        "sbc-kiosk: wakeups={} repaints={} modesets={} flips={} keys={}",
        stats.wakeups, stats.repaints, stats.modesets, stats.flips, stats.keys
    );
    Ok(())
}

fn main() -> ExitCode {
    let result = match parse_args(std::env::args_os().skip(1).map(|arg| {
        // A non-UTF-8 argument matches no flag and no device path.
        arg.into_string().unwrap_or_default()
    })) {
        Ok(Command::Help) => {
            println!("{HELP}");
            Ok(())
        }
        Ok(Command::Run(args)) => run(args),
        Err(err) => Err(err),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("sbc-kiosk error: {err}");
            ExitCode::FAILURE
        }
    }
}
