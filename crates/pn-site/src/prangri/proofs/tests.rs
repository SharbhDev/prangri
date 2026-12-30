use super::*;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn unique_temp_dir(tag: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "pn-site-proofs-{tag}-{}-{nanos}-{seq}",
        std::process::id()
    ))
}

#[test]
fn write_regular_atomic_writes_file_cleanly() {
    let dir = unique_temp_dir("ok");
    assert!(ensure_real_dir(&dir).is_ok());
    let p = dir.join("proof.png");
    assert!(write_regular_atomic(&p, b"\x89PNG").is_ok());
    assert_eq!(fs::read(&p).ok().as_deref(), Some(&b"\x89PNG"[..]));
    let _ = fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn write_regular_atomic_rejects_symlink_target() {
    use std::os::unix::fs::symlink;

    let dir = unique_temp_dir("sym");
    let _ = fs::create_dir_all(&dir);
    let outside = dir.join("outside.txt");
    let _ = fs::write(&outside, b"keep");
    let link = dir.join("proof.png");
    let _ = symlink(&outside, &link);
    assert!(write_regular_atomic(&link, b"overwrite").is_err());
    assert_eq!(fs::read(&outside).ok().as_deref(), Some(&b"keep"[..]));

    let real_dir = dir.join("real-dir");
    let _ = fs::create_dir_all(&real_dir);
    let sym_dir = dir.join("sym-dir");
    let _ = symlink(&real_dir, &sym_dir);
    assert!(ensure_real_dir(&sym_dir.join("nested")).is_err());
    assert!(!real_dir.join("nested").exists());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn showcase_proof_pngs_under_100_kib() -> Result<(), SiteError> {
    let dir = unique_temp_dir("showcase");
    ensure_real_dir(&dir)?;
    for (preset, id, file, exp_w, exp_h) in [
        (
            SurfacePreset::Sbc,
            "showcase-sbc",
            "showcase-sbc.png",
            640,
            360,
        ),
        (
            SurfacePreset::Desktop,
            "showcase-desktop",
            "showcase-desktop.png",
            1280,
            720,
        ),
        (
            SurfacePreset::Web,
            "showcase-web",
            "showcase-web.png",
            1280,
            720,
        ),
    ] {
        let art = emit_showcase_surface_proof(&dir, id, file, id, "test", "test", "test", preset)?;
        assert_eq!(art.width, exp_w);
        assert_eq!(art.height, exp_h);
        assert!(
            (art.bytes as u64) <= PROOF_PNG_HARD_CAP,
            "{file} exceeded cap: {} B",
            art.bytes
        );
    }
    let _ = fs::remove_dir_all(&dir);
    Ok(())
}
