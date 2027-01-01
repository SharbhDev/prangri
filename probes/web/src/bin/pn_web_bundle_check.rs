//! Pure-Rust W5 bundle budget verifier for `pn_web_wasm.wasm`.

#![forbid(unsafe_code)]

use std::env;
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{ErrorKind, Read};
use std::path::Path;
use std::process::ExitCode;

use pn_core::sanitize_bounded_ui_text;
use pn_web::{MAX_WEB_BUNDLE_GZIP_BYTES, WebBundleMetrics, check_w5_bundle_budget};

const WASM_MAGIC: [u8; 8] = [0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00];
const FONT_MAGICS: [&[u8]; 4] = [b"TTCF", b"OTTO", b"wOFF", b"wOF2"];
const MAX_WASM_READ_BYTES: u64 = 32 * 1024 * 1024;
const MAX_CLI_ARGS: usize = 32;
const MAX_CLI_ARG_BYTES: usize = 4_096;
const MAX_CLI_TOKEN_BYTES: usize = 96;
const MAX_CLI_OUTPUT_BYTES: usize = 256;

enum CliAction {
    Help,
    Run {
        wasm_path: String,
        gzip_bytes: usize,
    },
}

fn sanitize_cli_token(raw: &str) -> String {
    sanitize_bounded_ui_text(raw, MAX_CLI_TOKEN_BYTES)
}

fn sanitize_cli_output(raw: &str) -> String {
    sanitize_bounded_ui_text(raw, MAX_CLI_OUTPUT_BYTES)
}

fn collect_bounded_cli_args<I, S>(iter: I) -> Result<Vec<String>, String>
where
    I: IntoIterator<Item = S>,
    S: Into<OsString>,
{
    let mut out = Vec::new();
    for raw in iter {
        if out.len() >= MAX_CLI_ARGS {
            return Err(format!("too many arguments (max {MAX_CLI_ARGS})"));
        }
        let os = raw.into();
        let text = os
            .into_string()
            .map_err(|_| "CLI argument must be valid UTF-8".to_owned())?;
        if text.len() > MAX_CLI_ARG_BYTES {
            return Err(format!("CLI argument exceeds {MAX_CLI_ARG_BYTES} bytes"));
        }
        if text.contains('\0') {
            return Err("CLI argument must not contain NUL byte".to_owned());
        }
        out.push(text);
    }
    Ok(out)
}

fn print_help() {
    println!("Usage: pn-web-bundle-check [OPTIONS]");
    println!("Options:");
    println!("  --help, -h         Show this help text and exit.");
    println!("  --wasm <PATH>      Path to the compiled wasm32 binary.");
    println!("  --gzip-bytes <N>   Gzipped byte size of the wasm32 binary.");
}

fn parse_args<I, S>(iter: I) -> Result<CliAction, String>
where
    I: IntoIterator<Item = S>,
    S: Into<OsString>,
{
    let args = collect_bounded_cli_args(iter)?;
    if args.len() == 1 && matches!(args[0].as_str(), "--help" | "-h") {
        return Ok(CliAction::Help);
    }

    let mut wasm_path: Option<String> = None;
    let mut gzip_bytes: Option<usize> = None;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--help" | "-h" => {
                return Err("--help does not accept extra arguments".to_owned());
            }
            "--wasm" => {
                if wasm_path.is_some() {
                    return Err("duplicate --wasm argument".to_owned());
                }
                i += 1;
                let Some(val) = args.get(i) else {
                    return Err("missing value for --wasm".to_owned());
                };
                if val.is_empty() {
                    return Err("--wasm path must not be empty".to_owned());
                }
                wasm_path = Some(val.clone());
            }
            "--gzip-bytes" => {
                if gzip_bytes.is_some() {
                    return Err("duplicate --gzip-bytes argument".to_owned());
                }
                i += 1;
                let Some(raw) = args.get(i) else {
                    return Err("missing value for --gzip-bytes".to_owned());
                };
                let Ok(val) = raw.parse::<usize>() else {
                    return Err(format!(
                        "invalid integer for --gzip-bytes: {}",
                        sanitize_cli_token(raw)
                    ));
                };
                gzip_bytes = Some(val);
            }
            other => {
                return Err(format!("unknown argument: {}", sanitize_cli_token(other)));
            }
        }
        i += 1;
    }

    let (Some(wasm_path), Some(gzip_bytes)) = (wasm_path, gzip_bytes) else {
        return Err("missing required --wasm and --gzip-bytes arguments".to_owned());
    };
    Ok(CliAction::Run {
        wasm_path,
        gzip_bytes,
    })
}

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
    let mut out = String::with_capacity(input.len().min(MAX_CLI_ARG_BYTES));
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20
                || matches!(c, '\u{007F}'..='\u{009F}' | '\u{2028}' | '\u{2029}') =>
            {
                use std::fmt::Write as _;
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out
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

fn reject_symlink_ancestors(path: &Path) -> Result<(), String> {
    for ancestor in path.ancestors() {
        if ancestor.as_os_str().is_empty() || is_system_root_symlink(ancestor) {
            continue;
        }
        match fs::symlink_metadata(ancestor) {
            Ok(meta) if meta.file_type().is_symlink() => {
                return Err(format!(
                    "refusing to traverse symlink {}",
                    ancestor.display()
                ));
            }
            Ok(_) => {}
            Err(err) if err.kind() == ErrorKind::NotFound => {}
            Err(err) => {
                return Err(format!("failed statting {}: {err}", ancestor.display()));
            }
        }
    }
    Ok(())
}

fn read_regular_file_capped(path: &Path, max_bytes: u64) -> Result<Vec<u8>, String> {
    reject_symlink_ancestors(path)?;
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
    reject_symlink_ancestors(path)?;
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
    let (path, gz) = match parse_args(env::args_os().skip(1)) {
        Ok(CliAction::Help) => {
            print_help();
            return ExitCode::SUCCESS;
        }
        Ok(CliAction::Run {
            wasm_path,
            gzip_bytes,
        }) => (wasm_path, gzip_bytes),
        Err(err) => {
            eprintln!("ERR {}", sanitize_cli_output(&err));
            return ExitCode::FAILURE;
        }
    };
    let bytes = match read_regular_file_capped(Path::new(&path), MAX_WASM_READ_BYTES) {
        Ok(b) => b,
        Err(err) => {
            eprintln!("ERR {}", sanitize_cli_output(&err));
            return ExitCode::FAILURE;
        }
    };
    if !bytes.starts_with(&WASM_MAGIC) {
        eprintln!(
            "ERR {}",
            sanitize_cli_output(&format!("invalid WASM magic header in {path}"))
        );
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
        let escaped = json_escape("a\"b\\c\nd\re\tf\u{00}\u{1f}\u{7f}\u{85}\u{2028}\u{2029}");
        assert_eq!(
            escaped,
            "a\\\"b\\\\c\\nd\\re\\tf\\u0000\\u001f\\u007f\\u0085\\u2028\\u2029"
        );
    }

    #[test]
    fn collect_bounded_cli_args_enforces_limits_and_utf8() {
        let too_many: Vec<OsString> = (0..=MAX_CLI_ARGS)
            .map(|i| OsString::from(i.to_string()))
            .collect();
        assert!(collect_bounded_cli_args(too_many).is_err());

        let too_long = vec![OsString::from("a".repeat(MAX_CLI_ARG_BYTES + 1))];
        assert!(collect_bounded_cli_args(too_long).is_err());

        assert!(collect_bounded_cli_args(vec![OsString::from("bad\0arg")]).is_err());

        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStringExt as _;
            let invalid = vec![OsString::from_vec(vec![0xFF, 0xFE])];
            assert!(collect_bounded_cli_args(invalid).is_err());
        }
    }

    #[test]
    fn read_regular_file_capped_enforces_size_limit_and_rejects_symlinks() {
        let dir = env::temp_dir().join(format!("pn-web-bundle-check-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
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
            let link_res = std::os::unix::fs::symlink(&ok_path, &link_path);
            assert!(link_res.is_ok());
            assert!(read_regular_file_capped(&link_path, 64).is_err());

            let real_sub = dir.join("real-sub");
            let sub_res = fs::create_dir_all(&real_sub);
            assert!(sub_res.is_ok());
            let sub_wasm = real_sub.join("mod.wasm");
            assert!(fs::write(&sub_wasm, WASM_MAGIC).is_ok());
            let link_dir = dir.join("link-dir");
            assert!(std::os::unix::fs::symlink(&real_sub, &link_dir).is_ok());
            assert!(read_regular_file_capped(&link_dir.join("mod.wasm"), 64).is_err());
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn sanitize_cli_strips_ansi_and_blocks_split_k_inv_12_bypasses() {
        use pn_core::is_unsafe_ui_char;

        for (label, raw, leaks) in [
            (
                "ANSI CSI + OSC + C1",
                "\x1b[31merr\x1b[0m \x1b]0;title\x07 \u{009B}2J ok",
                &["[31m", "]0;", "2J"][..],
            ),
            ("bare ESC split ghp", "gh\x1bp_w42esc", &["w42esc"][..]),
            ("bare CSI split ghp", "gh\x1b[p_w42b", &["w42b"][..]),
            ("CSI hyphen sk-ant", "sk\x1b[-ant-w42a", &["w42a"][..]),
            (
                "CSI colon SRX-SECRET",
                "SRX-SECRET\x1b[:w42c",
                &["w42c"][..],
            ),
            (
                "inner semicolon CSI + tail",
                "ghp_abc\x1b[31;1mw42s \x1b[31;ghp_w42t",
                &["w42s", "w42t", "[31"][..],
            ),
            ("Bearer", "Bearer w42tok", &["w42tok"][..]),
            (
                "URL userinfo",
                "https://alice:w42pw@host.test/a",
                &["w42pw"][..],
            ),
            (
                "PEM block",
                "\x1b[-----BEGIN PRIVATE KEY-----\nMIIE_w42pem\n-----END PRIVATE KEY-----",
                &["MIIE_w42pem", "PRIVATE KEY"][..],
            ),
        ] {
            let tok = sanitize_cli_token(raw);
            let out = sanitize_cli_output(raw);
            assert!(tok.len() <= MAX_CLI_TOKEN_BYTES, "{label}: token too long");
            assert!(out.len() <= MAX_CLI_OUTPUT_BYTES, "{label}: out too long");
            for (kind, s) in [("token", &tok), ("output", &out)] {
                assert!(
                    !s.chars().any(is_unsafe_ui_char),
                    "{label} ({kind}): unsafe char in {s:?}"
                );
                for leak in leaks {
                    assert!(
                        !s.contains(leak),
                        "{label} ({kind}): leaked {leak} in {s:?}"
                    );
                }
                if label != "ANSI CSI + OSC + C1" {
                    assert!(
                        s.contains("[REDACTED:secret]"),
                        "{label} ({kind}): missing redaction marker in {s:?}"
                    );
                }
            }
        }
    }
}
