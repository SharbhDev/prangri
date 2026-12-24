//! Emits the `pn-island` ES module loader (`boot.js`) with zero tracked `.js` files.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() != 2 || args[0] != "--out" {
        eprintln!("Usage: pn-island-boot --out <path>");
        return ExitCode::from(2);
    }
    let out = PathBuf::from(&args[1]);
    if let Some(parent) = out.parent()
        && !parent.as_os_str().is_empty()
        && let Err(err) = fs::create_dir_all(parent)
    {
        eprintln!("Failed to create '{}': {err}", parent.display());
        return ExitCode::FAILURE;
    }
    if let Err(err) = fs::write(&out, pn_island::boot::STUDIO_BOOT_JS) {
        eprintln!("Failed to write '{}': {err}", out.display());
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
