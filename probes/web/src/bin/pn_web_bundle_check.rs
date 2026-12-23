//! Pure-Rust W5 bundle budget verifier for `pn_web_wasm.wasm`.

#![forbid(unsafe_code)]

use std::env;
use std::fs;
use std::process::ExitCode;

use pn_web::{MAX_WEB_BUNDLE_GZIP_BYTES, WebBundleMetrics, check_w5_bundle_budget};

const WASM_MAGIC: [u8; 8] = [0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00];
const FONT_MAGICS: [&[u8]; 4] = [b"TTCF", b"OTTO", b"wOFF", b"wOF2"];

fn contains_ascii_ci(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() || haystack.len() < needle.len() {
        return false;
    }
    haystack
        .windows(needle.len())
        .any(|w| w.eq_ignore_ascii_case(needle))
}

fn contains_bytes(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() || haystack.len() < needle.len() {
        return false;
    }
    haystack.windows(needle.len()).any(|w| w == needle)
}

fn json_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c => out.push(c),
        }
    }
    out
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut wasm_path: Option<String> = None;
    let mut gzip_bytes: Option<usize> = None;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--wasm" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    eprintln!("ERR missing value for --wasm");
                    return ExitCode::FAILURE;
                };
                wasm_path = Some(val.clone());
            }
            "--gzip-bytes" => {
                i += 1;
                let Some(raw) = args.get(i) else {
                    eprintln!("ERR missing value for --gzip-bytes");
                    return ExitCode::FAILURE;
                };
                let Ok(val) = raw.parse::<usize>() else {
                    eprintln!("ERR invalid integer for --gzip-bytes: {raw}");
                    return ExitCode::FAILURE;
                };
                gzip_bytes = Some(val);
            }
            other => {
                eprintln!("ERR unknown argument: {other}");
                return ExitCode::FAILURE;
            }
        }
        i += 1;
    }

    let (Some(path), Some(gz)) = (wasm_path, gzip_bytes) else {
        eprintln!("USAGE: pn-web-bundle-check --wasm PATH --gzip-bytes N");
        return ExitCode::FAILURE;
    };
    let bytes = match fs::read(&path) {
        Ok(b) => b,
        Err(err) => {
            eprintln!("ERR failed reading {path}: {err}");
            return ExitCode::FAILURE;
        }
    };
    if !bytes.starts_with(&WASM_MAGIC) {
        eprintln!("ERR invalid WASM magic header in {path}");
        return ExitCode::FAILURE;
    }

    let contains_wgpu = contains_ascii_ci(&bytes, b"wgpu");
    let contains_naga = contains_ascii_ci(&bytes, b"naga");
    let contains_font_binaries = FONT_MAGICS
        .iter()
        .any(|magic| contains_bytes(&bytes, magic));
    let metrics = WebBundleMetrics {
        gzip_bytes: gz,
        contains_wgpu,
        contains_naga,
        contains_font_binaries,
    };
    let passed = check_w5_bundle_budget(&metrics);

    println!(
        "{{\"wasm_path\":\"{}\",\"raw_bytes\":{},\"gzip_bytes\":{},\"limit_bytes\":{},\"contains_wgpu\":{},\"contains_naga\":{},\"contains_font_binaries\":{},\"passed\":{}}}",
        json_escape(&path),
        bytes.len(),
        gz,
        MAX_WEB_BUNDLE_GZIP_BYTES,
        contains_wgpu,
        contains_naga,
        contains_font_binaries,
        passed
    );

    if passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
