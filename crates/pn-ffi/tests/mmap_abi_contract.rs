//! Source contract for the `mmap` ABI in `pn-ffi`.
//!
//! Every `mmap` call in `pn-ffi` passes an `i64` offset. 32-bit glibc `mmap` takes a
//! 32-bit `off_t`, so the declaration must link `mmap64` on glibc targets. Host CI
//! has no 32-bit target, so this test checks the source text.

#![deny(unsafe_code)]

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const LINK_MMAP64: &str =
    r#"#[cfg_attr(all(target_os = "linux", target_env = "gnu"), link_name = "mmap64")]"#;

fn rust_sources(dir: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            rust_sources(&path, out)?;
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
    Ok(())
}

#[test]
fn the_only_mmap_declaration_links_mmap64_on_glibc() -> io::Result<()> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_sources(&src, &mut files)?;

    let mut declarations = Vec::new();
    for file in files {
        let text = fs::read_to_string(&file)?;
        let lines: Vec<&str> = text.lines().map(str::trim).collect();
        for (i, line) in lines.iter().enumerate() {
            if line.contains("fn mmap(") {
                let linked = i > 0 && lines[i - 1] == LINK_MMAP64;
                declarations.push((file.strip_prefix(&src).map(Path::to_owned), linked));
            }
        }
    }

    assert_eq!(declarations, vec![(Ok(PathBuf::from("sys_mmap.rs")), true)]);
    Ok(())
}
