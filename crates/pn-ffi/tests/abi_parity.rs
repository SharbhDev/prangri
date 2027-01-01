//! Live parity test parsing every `_Static_assert`/`SRX_STATIC_ASSERT` from all ten `wave2/*/abi/*.h` headers.

use core::ffi::c_void;
use core::mem::{offset_of, size_of};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use pn_ffi::*;

const WAVE2_MODULES: &[&str] = &[
    "sbc", "runtime", "layout", "seam", "render", "web", "platform", "widgets", "text", "slab",
];

struct StructLayout {
    size: usize,
    offsets: &'static [(&'static str, usize)],
}

include!("abi_parity/wave2_core_layouts.rs");
include!("abi_parity/wave2_surface_layouts.rs");

fn rust_layouts() -> BTreeMap<&'static str, StructLayout> {
    let mut m = BTreeMap::new();
    wave2_core_layouts(&mut m);
    wave2_surface_layouts(&mut m);
    m
}

fn parse_u_lit(raw: &str) -> Result<usize, String> {
    let trimmed = raw.trim().trim_end_matches('u');
    trimmed
        .parse::<usize>()
        .map_err(|e| format!("invalid integer literal '{raw}': {e}"))
}

#[test]
fn all_wave2_c11_headers_match_rust_mirrors() -> Result<(), String> {
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .map_err(|e| format!("canonicalize repo root: {e}"))?;
    let layouts = rust_layouts();
    let mut size_checks = 0usize;
    let mut offset_checks = 0usize;

    for module in WAVE2_MODULES {
        let header_path = repo_root.join(format!("wave2/{module}/abi/{module}.h"));
        let src = fs::read_to_string(&header_path)
            .map_err(|e| format!("read {}: {e}", header_path.display()))?;
        assert!(
            src.contains(&format!("#define SRX_ABI_VERSION {SRX_ABI_VERSION}u")),
            "{}: missing SRX_ABI_VERSION == {SRX_ABI_VERSION}u",
            header_path.display()
        );

        for line in src.lines() {
            let t = line.trim();
            if let Some(rest) = t
                .strip_prefix("_Static_assert(sizeof(")
                .or_else(|| t.strip_prefix("SRX_STATIC_ASSERT(sizeof("))
            {
                let Some((ty_name, rhs_part)) = rest.split_once(") ==") else {
                    return Err(format!("malformed sizeof assert: {t}"));
                };
                let Some((num_raw, _)) = rhs_part.split_once(',') else {
                    return Err(format!("malformed sizeof assert rhs: {t}"));
                };
                let c_size = parse_u_lit(num_raw)?;
                let Some(rust) = layouts.get(ty_name.trim()) else {
                    return Err(format!("missing Rust mirror for C struct '{ty_name}'"));
                };
                assert_eq!(rust.size, c_size, "{module}: size mismatch for {ty_name}");
                size_checks += 1;
            } else if let Some(rest) = t
                .strip_prefix("_Static_assert(offsetof(")
                .or_else(|| t.strip_prefix("SRX_STATIC_ASSERT(offsetof("))
            {
                let Some((pair, rhs_part)) = rest.split_once(") ==") else {
                    return Err(format!("malformed offsetof assert: {t}"));
                };
                let Some((ty_name, field_name)) = pair.split_once(',') else {
                    return Err(format!("malformed offsetof target: {t}"));
                };
                let Some((num_raw, _)) = rhs_part.split_once(',') else {
                    return Err(format!("malformed offsetof rhs: {t}"));
                };
                let c_off = parse_u_lit(num_raw)?;
                let ty = ty_name.trim();
                let field = field_name.trim();
                let Some(rust) = layouts.get(ty) else {
                    return Err(format!("missing Rust mirror for C struct '{ty}'"));
                };
                let Some((_, r_off)) = rust.offsets.iter().find(|(n, _)| *n == field) else {
                    return Err(format!("missing Rust offset entry for {ty}.{field}"));
                };
                assert_eq!(*r_off, c_off, "{module}: offset mismatch for {ty}.{field}");
                offset_checks += 1;
            }
        }
    }

    assert!(
        size_checks >= layouts.len(),
        "checked {size_checks} sizes, expected >= {}",
        layouts.len()
    );
    assert!(
        offset_checks >= 150,
        "expected >= 150 offset checks, got {offset_checks}"
    );
    Ok(())
}

extern "C" fn ok_cb(_ctx: *mut c_void) -> u32 {
    42
}

extern "C" fn panic_cb(_ctx: *mut c_void) -> u32 {
    guard_ffi_callback(|| -> u32 { panic!("simulated FFI boundary panic") })
}

#[test]
fn catch_unwind_guard_traps_panics_cleanly() {
    assert_eq!(guard_ffi_callback(|| 7), 7);
    assert_eq!(
        guard_ffi_callback(|| -> u32 { panic!("boom") }),
        SRX_FFI_PANIC_STATUS
    );
    // SAFETY: `ok_cb` and `panic_cb` ignore `ctx` and are valid `extern "C"` functions.
    #[allow(unsafe_code)]
    unsafe {
        assert_eq!(invoke_c_callback_guarded(ok_cb, core::ptr::null_mut()), 42);
        assert_eq!(
            invoke_c_callback_guarded(panic_cb, core::ptr::null_mut()),
            SRX_FFI_PANIC_STATUS
        );
    }
}

include!("abi_parity/wave3_core_layouts.rs");
include!("abi_parity/wave3_widget_layouts.rs");
include!("abi_parity/wave3_render_layouts.rs");
include!("abi_parity/wave3_surface_layouts.rs");

fn wave3_rust_layouts() -> BTreeMap<&'static str, StructLayout> {
    let mut m = BTreeMap::new();
    wave3_core_layouts(&mut m);
    wave3_widget_layouts(&mut m);
    wave3_render_layouts(&mut m);
    wave3_surface_layouts(&mut m);
    m
}

#[test]
fn all_wave3_c11_headers_match_rust_mirrors() -> Result<(), String> {
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .map_err(|e| format!("canonicalize repo root: {e}"))?;
    let layouts = wave3_rust_layouts();
    let mut size_checks = 0usize;
    let mut offset_checks = 0usize;

    for pkg in [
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
    ] {
        let header_path = repo_root.join(format!("wave3/{pkg}/abi/{pkg}.h"));
        let src = fs::read_to_string(&header_path)
            .map_err(|e| format!("read {}: {e}", header_path.display()))?;
        assert!(
            src.contains(&format!("#define SRX_ABI_VERSION {SRX_ABI_VERSION}u")),
            "{}: missing SRX_ABI_VERSION == {SRX_ABI_VERSION}u",
            header_path.display()
        );

        for line in src.lines() {
            let t = line.trim();
            if let Some(rest) = t
                .strip_prefix("_Static_assert(sizeof(")
                .or_else(|| t.strip_prefix("SRX_STATIC_ASSERT(sizeof("))
            {
                let Some((ty_name, rhs_part)) = rest.split_once(") ==") else {
                    return Err(format!("malformed sizeof assert: {t}"));
                };
                let Some((num_raw, _)) = rhs_part.split_once(',') else {
                    return Err(format!("malformed sizeof assert rhs: {t}"));
                };
                let c_size = parse_u_lit(num_raw)?;
                let Some(rust) = layouts.get(ty_name.trim()) else {
                    return Err(format!(
                        "missing Rust mirror for Wave 3 C struct '{ty_name}'"
                    ));
                };
                assert_eq!(rust.size, c_size, "{pkg}: size mismatch for {ty_name}");
                size_checks += 1;
            } else if let Some(rest) = t
                .strip_prefix("_Static_assert(offsetof(")
                .or_else(|| t.strip_prefix("SRX_STATIC_ASSERT(offsetof("))
            {
                let Some((pair, rhs_part)) = rest.split_once(") ==") else {
                    return Err(format!("malformed offsetof assert: {t}"));
                };
                let Some((ty_name, field_name)) = pair.split_once(',') else {
                    return Err(format!("malformed offsetof target: {t}"));
                };
                let Some((num_raw, _)) = rhs_part.split_once(',') else {
                    return Err(format!("malformed offsetof rhs: {t}"));
                };
                let c_off = parse_u_lit(num_raw)?;
                let ty = ty_name.trim();
                let field = field_name.trim();
                let Some(rust) = layouts.get(ty) else {
                    return Err(format!("missing Rust mirror for Wave 3 C struct '{ty}'"));
                };
                let Some((_, r_off)) = rust.offsets.iter().find(|(n, _)| *n == field) else {
                    return Err(format!("missing Rust offset entry for {ty}.{field}"));
                };
                assert_eq!(*r_off, c_off, "{pkg}: offset mismatch for {ty}.{field}");
                offset_checks += 1;
            }
        }
    }

    assert!(
        size_checks >= layouts.len(),
        "checked {size_checks} Wave 3 sizes, expected >= {}",
        layouts.len()
    );
    assert!(
        offset_checks >= 270,
        "expected >= 270 Wave 3 offset checks, got {offset_checks}"
    );
    Ok(())
}

#[test]
fn all_abi_headers_and_cpp23_smokes_enforce_polyglot_guards() -> Result<(), String> {
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .map_err(|e| format!("canonicalize repo root: {e}"))?;

    for module in WAVE2_MODULES {
        let path = repo_root.join(format!("wave2/{module}/abi/{module}.h"));
        let src = fs::read_to_string(&path).map_err(|e| format!("read {}: {e}", path.display()))?;
        assert!(
            src.contains("#ifdef __cplusplus"),
            "{}: missing __cplusplus guard",
            path.display()
        );
        assert!(
            src.contains("extern \"C\""),
            "{}: missing extern \"C\" guard",
            path.display()
        );
        assert!(
            src.contains("SRX_STATIC_ASSERT("),
            "{}: missing SRX_STATIC_ASSERT macro usage",
            path.display()
        );
    }

    let wave3_pkgs = [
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
    for pkg in wave3_pkgs {
        let header_path = repo_root.join(format!("wave3/{pkg}/abi/{pkg}.h"));
        let header = fs::read_to_string(&header_path)
            .map_err(|e| format!("read {}: {e}", header_path.display()))?;
        assert!(
            header.contains("#ifdef __cplusplus"),
            "{}: missing __cplusplus guard",
            header_path.display()
        );
        assert!(
            header.contains("extern \"C\""),
            "{}: missing extern \"C\" guard",
            header_path.display()
        );
        assert!(
            header.contains("SRX_STATIC_ASSERT("),
            "{}: missing SRX_STATIC_ASSERT macro usage",
            header_path.display()
        );

        let smoke_path = repo_root.join(format!("wave3/{pkg}/{pkg}_cpp23_smoke.cpp"));
        let smoke = fs::read_to_string(&smoke_path)
            .map_err(|e| format!("read {}: {e}", smoke_path.display()))?;
        assert!(
            smoke.contains(&format!("#include \"{pkg}.h\"")),
            "{}: missing direct include of {pkg}.h",
            smoke_path.display()
        );
        assert!(
            !smoke.contains("#define _Static_assert"),
            "{}: still contains _Static_assert shim",
            smoke_path.display()
        );
        assert!(
            !smoke.contains("extern \"C\""),
            "{}: still contains extern \"C\" shim",
            smoke_path.display()
        );
    }

    let host_h_path = repo_root.join("crates/pn-ffi/abi/pn_host.h");
    let host_h = fs::read_to_string(&host_h_path)
        .map_err(|e| format!("read {}: {e}", host_h_path.display()))?;
    assert!(
        host_h.contains("#ifdef __cplusplus"),
        "pn_host.h: missing __cplusplus guard"
    );
    assert!(
        host_h.contains("extern \"C\""),
        "pn_host.h: missing extern \"C\" guard"
    );
    assert!(
        host_h.contains("PN_STATIC_ASSERT("),
        "pn_host.h: missing PN_STATIC_ASSERT macro"
    );
    let raw_asserts = host_h
        .lines()
        .filter(|line| {
            let t = line.trim();
            t.contains("_Static_assert(") && !t.starts_with("#define PN_STATIC_ASSERT(")
        })
        .count();
    assert_eq!(
        raw_asserts, 0,
        "pn_host.h: found {raw_asserts} unguarded _Static_assert lines"
    );

    let host_cpp_path = repo_root.join("crates/pn-ffi/abi/pn_host_cpp23_check.cpp");
    let host_cpp = fs::read_to_string(&host_cpp_path)
        .map_err(|e| format!("read {}: {e}", host_cpp_path.display()))?;
    assert!(
        host_cpp.contains("#include \"pn_host.h\""),
        "pn_host_cpp23_check.cpp: missing direct include of pn_host.h"
    );
    assert!(
        !host_cpp.contains("#define _Static_assert"),
        "pn_host_cpp23_check.cpp: contains _Static_assert shim"
    );
    assert!(
        !host_cpp.contains("extern \"C\""),
        "pn_host_cpp23_check.cpp: contains extern \"C\" shim"
    );
    Ok(())
}
