//! CLI entry point for the standalone pure-Rust Prangri starter.

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf};

use pn_example_rust::{parse_theme, render_starter_frame};
use pn_sbc::SbcThemeId;

fn write_ppm_atomic_nofollow(path: &Path, data: &[u8]) -> Result<(), String> {
    if let Ok(meta) = fs::symlink_metadata(path) {
        if meta.file_type().is_symlink() {
            return Err(format!("refusing to overwrite symlink {}", path.display()));
        }
        if !meta.file_type().is_file() {
            return Err(format!(
                "refusing to overwrite non-regular file {}",
                path.display()
            ));
        }
    }
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent).map_err(|err| format!("create dir failed: {err}"))?;
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| format!("invalid output path {}", path.display()))?;
    let tmp_path = parent.join(format!(".{file_name}.tmp-{}", std::process::id()));
    let _ = fs::remove_file(&tmp_path);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp_path)
        .map_err(|err| format!("create temp ppm failed: {err}"))?;
    if let Err(err) = file.write_all(data).and_then(|()| file.sync_all()) {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("write ppm failed: {err}"));
    }
    drop(file);
    if let Err(err) = fs::rename(&tmp_path, path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("rename ppm failed: {err}"));
    }
    Ok(())
}

struct CliArgs {
    theme: SbcThemeId,
    cvd_safe: bool,
    out: Option<PathBuf>,
}

fn parse_args() -> Result<CliArgs, String> {
    let mut theme = SbcThemeId::SharbhDark;
    let mut cvd_safe = false;
    let mut out = None;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--theme" => {
                let raw = args
                    .next()
                    .ok_or_else(|| "missing value for --theme".to_owned())?;
                theme = parse_theme(&raw)?;
            }
            "--cvd-safe" => {
                cvd_safe = true;
            }
            "--out" => {
                let raw = args
                    .next()
                    .ok_or_else(|| "missing path for --out".to_owned())?;
                out = Some(PathBuf::from(raw));
            }
            other => {
                return Err(format!(
                    "unknown argument '{other}' (expected --theme <slug>, --cvd-safe, or --out <path>)"
                ));
            }
        }
    }
    Ok(CliArgs {
        theme,
        cvd_safe,
        out,
    })
}

fn main() {
    let cli = match parse_args() {
        Ok(args) => args,
        Err(err) => {
            eprintln!("pn-example-rust error: {err}");
            std::process::exit(1);
        }
    };
    let (report, ppm) = match render_starter_frame(cli.theme, cli.cvd_safe) {
        Ok(res) => res,
        Err(err) => {
            eprintln!("pn-example-rust error: {err}");
            std::process::exit(1);
        }
    };
    if let Some(path) = cli.out
        && let Err(err) = write_ppm_atomic_nofollow(&path, &ppm)
    {
        eprintln!("pn-example-rust error: {err}");
        std::process::exit(1);
    }
    println!("{}", report.to_json());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_ppm_atomic_nofollow_writes_cleanly_and_rejects_symlinks() {
        let dir = std::env::temp_dir().join(format!("pn-example-rust-test-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let target = dir.join("out.ppm");
        assert!(write_ppm_atomic_nofollow(&target, b"P6\n").is_ok());
        assert_eq!(fs::read(&target).ok(), Some(b"P6\n".to_vec()));

        #[cfg(unix)]
        {
            let link = dir.join("link.ppm");
            let _ = fs::remove_file(&link);
            let sym = std::os::unix::fs::symlink(&target, &link);
            assert!(sym.is_ok());
            assert!(write_ppm_atomic_nofollow(&link, b"P6\n").is_err());
            let _ = fs::remove_file(&link);
        }
        let _ = fs::remove_file(&target);
        let _ = fs::remove_dir(&dir);
    }
}
