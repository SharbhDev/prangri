//! Archive entry validation and the smoke command.

use super::*;

pub(super) fn validate_archive_entry_path(entry: &str) -> Result<(), String> {
    if entry.is_empty() || entry.chars().any(|c| c.is_control() || is_bidi_control(c)) {
        return Err(format!("Unsafe archive entry path: '{entry}'"));
    }
    if entry.starts_with('/') || entry.starts_with('\\') {
        return Err(format!("Unsafe absolute archive path: '{entry}'"));
    }
    let bytes = entry.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return Err(format!("Unsafe drive-prefixed archive path: '{entry}'"));
    }
    if entry.split(['/', '\\']).any(|seg| seg == "..") {
        return Err(format!("Unsafe parent traversal in archive: '{entry}'"));
    }
    Ok(())
}

pub(super) fn validate_tar_entries(archive: &Path) -> Result<(), String> {
    let out = Command::new("tar")
        .arg("-tzf")
        .arg(archive)
        .output()
        .map_err(|e| format!("Failed to list tar archive: {e}"))?;
    if !out.status.success() {
        return Err(format!("tar -tzf failed for {}", archive.display()));
    }
    let listing = String::from_utf8_lossy(&out.stdout);
    let mut entry_count = 0usize;
    for raw in listing.lines() {
        let entry = raw.trim();
        if entry.is_empty() {
            continue;
        }
        entry_count += 1;
        if entry_count > MAX_DIR_ENTRIES {
            return Err(format!(
                "Archive {} exceeds {MAX_DIR_ENTRIES} entry limit",
                archive.display()
            ));
        }
        validate_archive_entry_path(entry)?;
    }

    let verbose = Command::new("tar")
        .arg("-tvzf")
        .arg(archive)
        .output()
        .map_err(|e| format!("Failed to inspect tar archive entries: {e}"))?;
    if !verbose.status.success() {
        return Err(format!("tar -tvzf failed for {}", archive.display()));
    }
    let details = String::from_utf8_lossy(&verbose.stdout);
    for raw in details.lines() {
        if raw.trim().is_empty() {
            continue;
        }
        match raw.as_bytes().first() {
            Some(b'-' | b'd') => {}
            _ => {
                return Err(format!(
                    "Unsafe non-regular entry in tar archive '{}': '{raw}'",
                    archive.display()
                ));
            }
        }
    }
    Ok(())
}

pub(super) fn read_le_u16(bytes: &[u8], offset: usize) -> Option<u16> {
    let end = offset.checked_add(2)?;
    let slice = bytes.get(offset..end)?;
    Some(u16::from_le_bytes([slice[0], slice[1]]))
}

pub(super) fn read_le_u32(bytes: &[u8], offset: usize) -> Option<u32> {
    let end = offset.checked_add(4)?;
    let slice = bytes.get(offset..end)?;
    Some(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

pub(super) fn validate_zip_central_directory(
    cd: &[u8],
    expected_entries: usize,
) -> Result<(), String> {
    if expected_entries > MAX_DIR_ENTRIES {
        return Err(format!("ZIP archive exceeds {MAX_DIR_ENTRIES} entry limit"));
    }
    let mut cursor = 0usize;
    for idx in 0..expected_entries {
        let header_end = cursor
            .checked_add(46)
            .ok_or_else(|| "ZIP central directory offset overflow.".to_owned())?;
        let sig = cd
            .get(cursor..cursor.saturating_add(4))
            .ok_or_else(|| format!("Truncated ZIP central directory entry {}.", idx + 1))?;
        if sig != [0x50, 0x4b, 0x01, 0x02] || header_end > cd.len() {
            return Err(format!(
                "Invalid ZIP central directory signature at entry {}.",
                idx + 1
            ));
        }
        let version_made_by =
            read_le_u16(cd, cursor + 4).ok_or_else(|| "Truncated ZIP entry header.".to_owned())?;
        let name_len = usize::from(
            read_le_u16(cd, cursor + 28).ok_or_else(|| "Truncated ZIP entry header.".to_owned())?,
        );
        let extra_len = usize::from(
            read_le_u16(cd, cursor + 30).ok_or_else(|| "Truncated ZIP entry header.".to_owned())?,
        );
        let comment_len = usize::from(
            read_le_u16(cd, cursor + 32).ok_or_else(|| "Truncated ZIP entry header.".to_owned())?,
        );
        let ext_attrs =
            read_le_u32(cd, cursor + 38).ok_or_else(|| "Truncated ZIP entry header.".to_owned())?;

        let name_end = header_end
            .checked_add(name_len)
            .ok_or_else(|| "ZIP entry name length overflow.".to_owned())?;
        let next = name_end
            .checked_add(extra_len)
            .and_then(|v| v.checked_add(comment_len))
            .ok_or_else(|| "ZIP entry size overflow.".to_owned())?;
        let name_bytes = cd
            .get(header_end..name_end)
            .ok_or_else(|| format!("Truncated ZIP entry name at entry {}.", idx + 1))?;
        if next > cd.len() {
            return Err(format!("Truncated ZIP entry payload at entry {}.", idx + 1));
        }
        let name = std::str::from_utf8(name_bytes)
            .map_err(|e| format!("Invalid UTF-8 in ZIP entry name: {e}"))?;
        validate_archive_entry_path(name)?;

        let made_by_os = (version_made_by >> 8) as u8;
        if made_by_os == 3 {
            let file_type = (ext_attrs >> 16) & 0o170000;
            if file_type != 0 && file_type != 0o100000 && file_type != 0o040000 {
                return Err(format!(
                    "Unsafe non-regular Unix entry in ZIP archive: '{name}'"
                ));
            }
        }
        cursor = next;
    }
    Ok(())
}

pub(super) fn validate_zip_entries(archive: &Path) -> Result<(), String> {
    let mut file = open_regular_nofollow(archive)
        .map_err(|e| format!("Cannot open ZIP archive {}: {e}", archive.display()))?;
    let file_len = file
        .metadata()
        .map_err(|e| format!("Cannot stat ZIP archive {}: {e}", archive.display()))?
        .len();
    if file_len < 22 {
        return Err(format!("ZIP archive {} is too short.", archive.display()));
    }
    let tail_u64 = file_len.min(65_557);
    let tail_len =
        usize::try_from(tail_u64).map_err(|_| "ZIP tail buffer size overflow.".to_owned())?;
    file.seek(SeekFrom::Start(file_len - tail_u64))
        .map_err(|e| format!("Cannot seek ZIP archive {}: {e}", archive.display()))?;
    let mut tail = vec![0u8; tail_len];
    file.read_exact(&mut tail)
        .map_err(|e| format!("Cannot read ZIP tail {}: {e}", archive.display()))?;

    let mut eocd_pos: Option<usize> = None;
    let mut pos = tail.len().saturating_sub(22);
    loop {
        if tail.get(pos..pos.saturating_add(4)) == Some(&[0x50, 0x4b, 0x05, 0x06])
            && let Some(comment_len) = read_le_u16(&tail, pos + 20)
            && pos
                .checked_add(22)
                .and_then(|v| v.checked_add(usize::from(comment_len)))
                == Some(tail.len())
        {
            eocd_pos = Some(pos);
            break;
        }
        if pos == 0 {
            break;
        }
        pos -= 1;
    }
    let eocd = eocd_pos.ok_or_else(|| {
        format!(
            "ZIP archive {} missing end-of-central-directory record.",
            archive.display()
        )
    })?;
    let total_entries =
        read_le_u16(&tail, eocd + 10).ok_or_else(|| "Truncated ZIP EOCD record.".to_owned())?;
    let cd_size =
        read_le_u32(&tail, eocd + 12).ok_or_else(|| "Truncated ZIP EOCD record.".to_owned())?;
    let cd_offset =
        read_le_u32(&tail, eocd + 16).ok_or_else(|| "Truncated ZIP EOCD record.".to_owned())?;
    if total_entries == u16::MAX || cd_size == u32::MAX || cd_offset == u32::MAX {
        return Err("ZIP64 archives are not supported by release smoke validation.".to_owned());
    }
    let cd_size_u64 = u64::from(cd_size);
    let cd_offset_u64 = u64::from(cd_offset);
    if cd_size_u64 > MAX_RELEASE_META_BYTES {
        return Err(format!(
            "ZIP central directory exceeds {MAX_RELEASE_META_BYTES} byte limit."
        ));
    }
    let cd_end = cd_offset_u64
        .checked_add(cd_size_u64)
        .ok_or_else(|| "ZIP central directory range overflow.".to_owned())?;
    if cd_end > file_len {
        return Err("ZIP central directory extends past end of file.".to_owned());
    }
    let cd_len = usize::try_from(cd_size_u64)
        .map_err(|_| "ZIP central directory size overflow.".to_owned())?;
    file.seek(SeekFrom::Start(cd_offset_u64))
        .map_err(|e| format!("Cannot seek ZIP central directory: {e}"))?;
    let mut cd = vec![0u8; cd_len];
    file.read_exact(&mut cd)
        .map_err(|e| format!("Cannot read ZIP central directory: {e}"))?;
    validate_zip_central_directory(&cd, usize::from(total_entries))
}

pub(super) fn cmd_smoke(args: &[String]) -> Result<(), String> {
    let mut archive: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--archive" => {
                archive = Some(resolve_abs(Path::new(next_val(
                    args,
                    &mut i,
                    "--archive",
                )?))?);
            }
            other => return Err(format!("Unknown release smoke argument '{other}'.")),
        }
        i += 1;
    }
    let archive_path =
        archive.ok_or_else(|| "Usage: cargo xtask release smoke --archive <path>".to_owned())?;
    if let Some(parent) = archive_path.parent().filter(|p| !p.as_os_str().is_empty()) {
        crate::reject_symlink_ancestors(parent)?;
    }
    let meta = fs::symlink_metadata(&archive_path)
        .map_err(|e| format!("Cannot stat {}: {e}", archive_path.display()))?;
    if crate::is_symlink_or_reparse(&meta) || !meta.file_type().is_file() {
        return Err("Smoke archive must be a regular non-symlink file.".to_owned());
    }

    let pid = std::process::id();
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp = env::temp_dir().join(format!("prangri-smoke-{pid}-{stamp}"));
    let extract = tmp.join("extract");
    ensure_safe_dir_nofollow(&extract)?;

    let res = (|| -> Result<(), String> {
        let is_zip = archive_path
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("zip"));
        if is_zip {
            validate_zip_entries(&archive_path)?;
            if cfg!(windows) {
                let mut cmd = Command::new("pwsh");
                cmd.env("SRX_ZIP_SRC", &archive_path)
                    .env("SRX_ZIP_DST", &extract)
                    .args([
                        "-NoProfile",
                        "-Command",
                        "Expand-Archive -Path $env:SRX_ZIP_SRC -DestinationPath $env:SRX_ZIP_DST -Force",
                    ]);
                run_cmd(cmd, "pwsh Expand-Archive")?;
            } else {
                let mut cmd = Command::new("unzip");
                cmd.args(["-q"]).arg(&archive_path).arg("-d").arg(&extract);
                run_cmd(cmd, "unzip")?;
            }
        } else {
            validate_tar_entries(&archive_path)?;
            let mut cmd = Command::new("tar");
            cmd.arg("-xzf").arg(&archive_path).arg("-C").arg(&extract);
            run_cmd(cmd, "tar")?;
        }

        let bin_path = |name: &str| -> PathBuf {
            if is_zip {
                extract.join(format!("{name}.exe"))
            } else {
                extract.join("bin").join(name)
            }
        };
        let is_musl = archive_path
            .file_name()
            .and_then(|s| s.to_str())
            .is_some_and(|n| n.contains("-linux-musl"));
        for bin in RELEASE_BINS {
            let p = bin_path(bin);
            if !is_real_file(&p) {
                return Err(format!("Smoke archive missing binary '{}'.", p.display()));
            }
        }
        if !is_musl {
            let p = bin_path(DESKTOP_RELEASE_BIN);
            if !is_real_file(&p) {
                return Err(format!("Smoke archive missing binary '{}'.", p.display()));
            }
        }
        check_shipped_headers(&extract).map_err(|e| format!("Smoke archive: {e}"))?;
        check_bundle_toolchain_record(&extract).map_err(|e| format!("Smoke archive: {e}"))?;

        run_cmd(
            {
                let mut c = Command::new(bin_path("srx-sbc"));
                c.arg("--version");
                c
            },
            "srx-sbc --version",
        )?;
        run_cmd(
            {
                let mut c = Command::new(bin_path("srx-gui"));
                c.arg("--version");
                c
            },
            "srx-gui --version",
        )?;
        if !is_musl {
            let receipt_path = tmp.join("pn-gui-smoke.json");
            run_cmd(
                {
                    let mut c = Command::new(bin_path(DESKTOP_RELEASE_BIN));
                    c.arg("--version");
                    c
                },
                "pn-gui --version",
            )?;
            run_cmd(
                {
                    let mut c = Command::new(bin_path(DESKTOP_RELEASE_BIN));
                    c.arg("--headless-smoke")
                        .arg("--receipt")
                        .arg(&receipt_path);
                    c
                },
                "pn-gui --headless-smoke",
            )?;
            if !is_real_file(&receipt_path) {
                return Err(format!(
                    "pn-gui --headless-smoke did not write receipt '{}'.",
                    receipt_path.display()
                ));
            }
        }
        run_cmd(
            {
                let mut c = Command::new(bin_path("srx-sbc"));
                c.arg("audit-themes");
                c
            },
            "srx-sbc audit-themes",
        )?;
        Ok(())
    })();

    let _ = fs::remove_dir_all(&tmp);
    res?;
    println!("OK: release smoke passed for {}", archive_path.display());
    Ok(())
}
