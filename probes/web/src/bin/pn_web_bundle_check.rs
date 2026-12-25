//! Pure-Rust W5 bundle budget verifier for `pn_web_wasm.wasm`.

#![forbid(unsafe_code)]

use std::env;
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;
use std::process::ExitCode;

use pn_web::{MAX_WEB_BUNDLE_GZIP_BYTES, WebBundleMetrics, check_w5_bundle_budget};

const WASM_MAGIC: [u8; 8] = [0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00];
const FONT_MAGICS: [&[u8]; 4] = [b"TTCF", b"OTTO", b"wOFF", b"wOF2"];
const MAX_WASM_READ_BYTES: u64 = 32 * 1024 * 1024;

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
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                use std::fmt::Write as _;
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out
}

fn read_regular_file_capped(path: &Path, max_bytes: u64) -> Result<Vec<u8>, String> {
    let lmeta = fs::symlink_metadata(path)
        .map_err(|err| format!("failed statting {}: {err}", path.display()))?;
    if lmeta.file_type().is_symlink() {
        return Err(format!("refusing to follow symlink {}", path.display()));
    }
    if !lmeta.file_type().is_file() {
        return Err(format!("refusing non-regular file {}", path.display()));
    }
    if lmeta.len() > max_bytes {
        return Err(format!(
            "file {} exceeds cap of {max_bytes} bytes",
            path.display()
        ));
    }
    let file =
        File::open(path).map_err(|err| format!("failed reading {}: {err}", path.display()))?;
    let fmeta = file
        .metadata()
        .map_err(|err| format!("failed fstatting {}: {err}", path.display()))?;
    if !fmeta.file_type().is_file() {
        return Err(format!("refusing non-regular file {}", path.display()));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        if lmeta.dev() != fmeta.dev() || lmeta.ino() != fmeta.ino() {
            return Err(format!(
                "file identity changed while opening {}",
                path.display()
            ));
        }
    }
    let cap = max_bytes.saturating_add(1);
    let mut bytes = Vec::with_capacity(usize::try_from(fmeta.len().min(max_bytes)).unwrap_or(0));
    file.take(cap)
        .read_to_end(&mut bytes)
        .map_err(|err| format!("failed reading {}: {err}", path.display()))?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > max_bytes {
        return Err(format!(
            "file {} exceeds cap of {max_bytes} bytes",
            path.display()
        ));
    }
    Ok(bytes)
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
    let bytes = match read_regular_file_capped(Path::new(&path), MAX_WASM_READ_BYTES) {
        Ok(b) => b,
        Err(err) => {
            eprintln!("ERR {err}");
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_escape_encodes_control_chars_and_quotes() {
        let escaped = json_escape("a\"b\\c\nd\re\tf\u{00}\u{1f}");
        assert_eq!(escaped, "a\\\"b\\\\c\\nd\\re\\tf\\u0000\\u001f");
    }

    #[test]
    fn read_regular_file_capped_enforces_size_limit_and_rejects_symlinks() {
        let dir = env::temp_dir().join(format!("pn-web-bundle-check-test-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let ok_path = dir.join("small.wasm");
        let write_ok = fs::write(&ok_path, WASM_MAGIC);
        assert!(write_ok.is_ok());

        let read_ok = read_regular_file_capped(&ok_path, 8);
        assert_eq!(read_ok.ok(), Some(WASM_MAGIC.to_vec()));

        let read_over = read_regular_file_capped(&ok_path, 7);
        assert!(read_over.is_err());

        #[cfg(unix)]
        {
            let link_path = dir.join("link.wasm");
            let _ = fs::remove_file(&link_path);
            let link_res = std::os::unix::fs::symlink(&ok_path, &link_path);
            assert!(link_res.is_ok());
            assert!(read_regular_file_capped(&link_path, 64).is_err());
            let _ = fs::remove_file(&link_path);
        }
        let _ = fs::remove_file(&ok_path);
        let _ = fs::remove_dir(&dir);
    }
}
