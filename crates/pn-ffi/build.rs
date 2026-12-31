//! Zero-dependency build script compiling and linking Wave 2 and Wave 3 Shulni C11 artifacts
//! when the opt-in `link-wave2` or `link-wave3` Cargo features are active.
//!
//! Default builds stay standalone and require neither `srx-sn` nor a C compiler.

use std::env;
use std::fs::{self, OpenOptions};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

const MAX_HEADER_BYTES: u64 = 4 * 1024 * 1024;
const MAX_DIR_ENTRIES: usize = 4096;

#[cfg(unix)]
const fn unix_o_nofollow() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios"
    ))]
    {
        0x0100
    }
    #[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
    {
        0o100000
    }
    #[cfg(all(
        target_os = "linux",
        not(any(target_arch = "aarch64", target_arch = "arm"))
    ))]
    {
        0x2_0000
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios",
        target_os = "linux"
    )))]
    {
        0
    }
}

#[cfg(unix)]
const fn unix_o_nonblock() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios"
    ))]
    {
        0x0004
    }
    #[cfg(target_os = "linux")]
    {
        0x0800
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios",
        target_os = "linux"
    )))]
    {
        0
    }
}

fn is_symlink_or_reparse(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        meta.file_type().is_symlink()
            || (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0
    }
    #[cfg(not(windows))]
    {
        meta.file_type().is_symlink()
    }
}

fn read_regular_bytes_capped(path: &Path, max_bytes: u64) -> Result<Vec<u8>, String> {
    let meta = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if is_symlink_or_reparse(&meta) || !meta.file_type().is_file() {
        return Err(format!(
            "path '{}' must be a regular non-symlink file",
            path.display()
        ));
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(unix_o_nofollow() | unix_o_nonblock());
    }
    let file = opts.open(path).map_err(|e| e.to_string())?;
    let fmeta = file.metadata().map_err(|e| e.to_string())?;
    if !fmeta.file_type().is_file() {
        return Err(format!("path '{}' is not a regular file", path.display()));
    }
    if fmeta.len() > max_bytes {
        return Err(format!(
            "file '{}' exceeds {max_bytes} byte limit",
            path.display()
        ));
    }
    let mut buf = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut buf)
        .map_err(|e| e.to_string())?;
    if (buf.len() as u64) > max_bytes {
        return Err(format!(
            "file '{}' exceeds {max_bytes} byte limit",
            path.display()
        ));
    }
    Ok(buf)
}

const WAVE2_MODULES: &[&str] = &[
    "sbc", "runtime", "layout", "seam", "render", "web", "platform", "widgets", "text", "slab",
];
const WAVE3_PACKAGES: &[&str] = &[
    "pn_seam",
    "pn_core",
    "pn_widgets",
    "pn_layout",
    "pn_render",
    "pn_platform",
    "pn_diff",
    "pn_web",
    "pn_sbc",
    "pn_shell",
];

fn main() {
    if let Err(err) = run() {
        eprintln!("pn-ffi build.rs error: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    println!("cargo:rerun-if-env-changed=SRX_SN_BIN");
    println!("cargo:rerun-if-env-changed=CC");

    let link_w2 = env::var_os("CARGO_FEATURE_LINK_WAVE2").is_some();
    let link_w3 = env::var_os("CARGO_FEATURE_LINK_WAVE3").is_some();
    if !link_w2 && !link_w3 {
        return Ok(());
    }

    let sn_bin_os = env::var_os("SRX_SN_BIN").ok_or_else(|| {
        "features `link-wave2`/`link-wave3` require SRX_SN_BIN pointing to the `srx-sn` binary"
            .to_string()
    })?;
    let sn_bin = PathBuf::from(sn_bin_os);
    if !sn_bin.is_file() {
        return Err(format!(
            "SRX_SN_BIN does not point to an existing file: {}",
            sn_bin.display()
        ));
    }

    let manifest_dir = env::var_os("CARGO_MANIFEST_DIR")
        .map(PathBuf::from)
        .ok_or_else(|| "CARGO_MANIFEST_DIR is not set".to_string())?;
    let repo_root = manifest_dir
        .parent()
        .and_then(Path::parent)
        .ok_or_else(|| {
            format!(
                "cannot resolve repository root from {}",
                manifest_dir.display()
            )
        })?;
    let out_dir = env::var_os("OUT_DIR")
        .map(PathBuf::from)
        .ok_or_else(|| "OUT_DIR is not set".to_string())?;
    let cc = env::var_os("CC").unwrap_or_else(|| "clang".into());

    if link_w2 {
        build_wave2(&sn_bin, &cc, repo_root, &out_dir)?;
    }
    if link_w3 {
        build_wave3(&sn_bin, &cc, repo_root, &out_dir)?;
    }
    Ok(())
}

fn build_wave2(
    sn_bin: &Path,
    cc: &std::ffi::OsStr,
    repo_root: &Path,
    out_dir: &Path,
) -> Result<(), String> {
    let mut objects = Vec::with_capacity(WAVE2_MODULES.len());
    for module in WAVE2_MODULES {
        let src = repo_root
            .join("wave2")
            .join(module)
            .join(format!("{module}.sn"));
        let tracked_hdr = repo_root
            .join("wave2")
            .join(module)
            .join("abi")
            .join(format!("{module}.h"));
        println!("cargo:rerun-if-changed={}", src.display());
        println!("cargo:rerun-if-changed={}", tracked_hdr.display());

        let mod_dir = out_dir.join("wave2").join(module);
        let c_out_dir = mod_dir.join("out");
        let abi_out_dir = mod_dir.join("abi");
        fs::create_dir_all(&c_out_dir)
            .map_err(|e| format!("create dir {}: {e}", c_out_dir.display()))?;
        fs::create_dir_all(&abi_out_dir)
            .map_err(|e| format!("create dir {}: {e}", abi_out_dir.display()))?;

        let status = Command::new(sn_bin)
            .arg("emit-c11")
            .arg("--out-dir")
            .arg(&c_out_dir)
            .arg("--abi-dir")
            .arg(&abi_out_dir)
            .arg(&src)
            .status()
            .map_err(|e| format!("run {} for {module}: {e}", sn_bin.display()))?;
        if !status.success() {
            return Err(format!("srx-sn emit-c11 failed for {module}: {status}"));
        }

        verify_header_and_compile(
            cc,
            module,
            &format!("wave2/{module}/abi/{module}.h"),
            &tracked_hdr,
            &abi_out_dir,
            &c_out_dir.join(format!("{module}.c")),
            &mod_dir.join(format!("{module}.o")),
        )?;
        objects.push(mod_dir.join(format!("{module}.o")));
    }

    archive_objects(out_dir, "prangri_wave2", &objects)
}

fn build_wave3(
    sn_bin: &Path,
    cc: &std::ffi::OsStr,
    repo_root: &Path,
    out_dir: &Path,
) -> Result<(), String> {
    let mut objects = Vec::with_capacity(WAVE3_PACKAGES.len());
    for pkg in WAVE3_PACKAGES {
        let pkg_root = repo_root.join("wave3").join(pkg);
        let manifest = pkg_root.join("sn.toml");
        let lockfile = pkg_root.join("sn.lock");
        let tracked_hdr = pkg_root.join("abi").join(format!("{pkg}.h"));
        println!("cargo:rerun-if-changed={}", manifest.display());
        println!("cargo:rerun-if-changed={}", lockfile.display());
        println!("cargo:rerun-if-changed={}", tracked_hdr.display());

        let src_dir = pkg_root.join("src");
        if fs::symlink_metadata(&src_dir)
            .is_ok_and(|m| !is_symlink_or_reparse(&m) && m.file_type().is_dir())
        {
            let mut entries = Vec::new();
            for entry in fs::read_dir(&src_dir)
                .map_err(|e| format!("read dir {}: {e}", src_dir.display()))?
            {
                if entries.len() >= MAX_DIR_ENTRIES {
                    return Err(format!(
                        "dir {} exceeds {MAX_DIR_ENTRIES} entry limit",
                        src_dir.display()
                    ));
                }
                entries.push(entry.map_err(|e| format!("iterate dir {}: {e}", src_dir.display()))?);
            }
            entries.sort_by_key(|e| e.file_name());
            for entry in entries {
                let p = entry.path();
                if fs::symlink_metadata(&p)
                    .is_ok_and(|m| !is_symlink_or_reparse(&m) && m.file_type().is_file())
                    && p.extension().and_then(|e| e.to_str()) == Some("sn")
                {
                    println!("cargo:rerun-if-changed={}", p.display());
                }
            }
        }

        let pkg_out = out_dir.join("wave3").join(pkg);
        let c_out_dir = pkg_out.join("out");
        let abi_out_dir = pkg_out.join("abi");
        fs::create_dir_all(&c_out_dir)
            .map_err(|e| format!("create dir {}: {e}", c_out_dir.display()))?;
        fs::create_dir_all(&abi_out_dir)
            .map_err(|e| format!("create dir {}: {e}", abi_out_dir.display()))?;

        let status = Command::new(sn_bin)
            .arg("pkg-emit-c11")
            .arg("--out-dir")
            .arg(&c_out_dir)
            .arg("--abi-dir")
            .arg(&abi_out_dir)
            .arg(&manifest)
            .status()
            .map_err(|e| format!("run {} pkg-emit-c11 for {pkg}: {e}", sn_bin.display()))?;
        if !status.success() {
            return Err(format!("srx-sn pkg-emit-c11 failed for {pkg}: {status}"));
        }

        let obj_file = pkg_out.join(format!("{pkg}.o"));
        verify_header_and_compile(
            cc,
            pkg,
            &format!("wave3/{pkg}/abi/{pkg}.h"),
            &tracked_hdr,
            &abi_out_dir,
            &c_out_dir.join(format!("{pkg}.c")),
            &obj_file,
        )?;
        objects.push(obj_file);
    }

    archive_objects(out_dir, "prangri_wave3", &objects)
}

fn verify_header_and_compile(
    cc: &std::ffi::OsStr,
    label: &str,
    rel_hdr: &str,
    tracked_hdr: &Path,
    abi_out_dir: &Path,
    c_file: &Path,
    obj_file: &Path,
) -> Result<(), String> {
    let emitted_hdr_path = abi_out_dir.join(format!("{label}.h"));
    let emitted_hdr = read_regular_bytes_capped(&emitted_hdr_path, MAX_HEADER_BYTES)
        .map_err(|e| format!("read {}: {e}", emitted_hdr_path.display()))?;
    let tracked_hdr_bytes = read_regular_bytes_capped(tracked_hdr, MAX_HEADER_BYTES)
        .map_err(|e| format!("read {}: {e}", tracked_hdr.display()))?;
    if emitted_hdr != tracked_hdr_bytes {
        return Err(format!(
            "ABI header drift detected for {rel_hdr}; regenerate and commit header"
        ));
    }

    let cc_status = Command::new(cc)
        .args([
            "-std=c23",
            "-pedantic-errors",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-ffp-contract=off",
            "-O2",
            "-I",
        ])
        .arg(abi_out_dir)
        .arg("-c")
        .arg(c_file)
        .arg("-o")
        .arg(obj_file)
        .status()
        .map_err(|e| format!("run C compiler for {label}: {e}"))?;
    if !cc_status.success() {
        return Err(format!("C compilation failed for {label}: {cc_status}"));
    }
    Ok(())
}

fn archive_objects(out_dir: &Path, lib_name: &str, objects: &[PathBuf]) -> Result<(), String> {
    let archive = out_dir.join(format!("lib{lib_name}.a"));
    if let Ok(meta) = fs::symlink_metadata(&archive) {
        if is_symlink_or_reparse(&meta) || !meta.file_type().is_file() {
            return Err(format!(
                "archive path '{}' must be a regular non-symlink file",
                archive.display()
            ));
        }
        fs::remove_file(&archive).map_err(|e| format!("remove {}: {e}", archive.display()))?;
    }

    let mut ar_cmd = Command::new("ar");
    ar_cmd.arg("rcs").arg(&archive);
    for obj in objects {
        ar_cmd.arg(obj);
    }
    let ar_status = ar_cmd
        .status()
        .map_err(|e| format!("run ar for {}: {e}", archive.display()))?;
    if !ar_status.success() {
        return Err(format!("ar failed for {}: {ar_status}", archive.display()));
    }

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static={lib_name}");
    Ok(())
}
