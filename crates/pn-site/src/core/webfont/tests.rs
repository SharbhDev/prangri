use super::*;
use flate2::read::ZlibDecoder;
use std::io::Read;

fn minimal_sfnt() -> Vec<u8> {
    let mut head = vec![0u8; 54];
    head[0..4].copy_from_slice(&0x0001_0000u32.to_be_bytes());
    let mut name = b"Apache-2.0 clean-room test table padding data repeated ".repeat(8);
    while !name.len().is_multiple_of(4) {
        name.push(0);
    }
    let head_off = 12 + 2 * 16;
    let name_off = head_off + 56;
    let mut out = Vec::new();
    out.extend_from_slice(&0x0001_0000u32.to_be_bytes());
    out.extend_from_slice(&2u16.to_be_bytes());
    out.extend_from_slice(&32u16.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(b"head");
    out.extend_from_slice(&0x1234_5678u32.to_be_bytes());
    out.extend_from_slice(&(head_off as u32).to_be_bytes());
    out.extend_from_slice(&(head.len() as u32).to_be_bytes());
    out.extend_from_slice(b"name");
    out.extend_from_slice(&0x8765_4321u32.to_be_bytes());
    out.extend_from_slice(&(name_off as u32).to_be_bytes());
    out.extend_from_slice(&(name.len() as u32).to_be_bytes());
    out.extend_from_slice(&head);
    out.extend_from_slice(&[0u8; 2]);
    out.extend_from_slice(&name);
    out
}

#[test]
fn woff1_round_trips_tables_and_rejects_malformed_sfnt() {
    let sfnt = minimal_sfnt();
    let woff = encode_ttf_to_woff1(&sfnt).unwrap_or_else(|e| panic!("encode failed: {e}"));
    assert_eq!(&woff[0..4], b"wOFF");
    assert_eq!(
        read_u32_be(&woff, 8).unwrap_or(0) as usize,
        woff.len(),
        "WOFF length header mismatch"
    );
    assert_eq!(read_u16_be(&woff, 12).unwrap_or(0), 2);
    let entry = WOFF_HEADER_LEN + WOFF_DIR_ENTRY_LEN;
    assert_eq!(&woff[entry..entry + 4], b"name");
    let off = read_u32_be(&woff, entry + 4).unwrap_or(0) as usize;
    let comp_len = read_u32_be(&woff, entry + 8).unwrap_or(0) as usize;
    let orig_len = read_u32_be(&woff, entry + 12).unwrap_or(0) as usize;
    assert!(comp_len < orig_len, "expected zlib compression on name");
    let mut dec = ZlibDecoder::new(&woff[off..off + comp_len]);
    let mut inflated = Vec::new();
    dec.read_to_end(&mut inflated)
        .unwrap_or_else(|e| panic!("zlib inflate failed: {e}"));
    assert_eq!(inflated.len(), orig_len);
    assert!(encode_ttf_to_woff1(b"short").is_err());
    assert!(encode_ttf_to_woff1(&[0u8; 16]).is_err());
    assert!(validate_single_subset_filename("../evil.ttf").is_err());
    assert!(parse_web_manifest("license = \"OFL-1.1\"\n[[subset]]\n").is_err());
}

#[test]
fn manifest_blocks_css_injection_and_duplicate_sfnt_tags() {
    assert!(validate_single_subset_filename("evil');background:url(x).ttf").is_err());
    assert!(validate_single_subset_filename(".hidden.ttf").is_err());
    assert!(validate_single_subset_filename("sharbh-mono_400.ttf").is_ok());

    assert!(validate_css_font_family("Sharbh Mono").is_ok());
    assert!(validate_css_font_family("Sharbh\"; } body { color: red; } /*").is_err());
    assert!(validate_css_unicode_range("U+0020-007F, U+2500-257F").is_ok());
    assert!(validate_css_unicode_range("U+00??, U+2500").is_ok());
    assert!(validate_css_unicode_range("U+0020; } * { display:none }").is_err());
    assert!(validate_css_unicode_range("U+007F-0020").is_err());

    let sha = "a".repeat(64);
    for bad_manifest in [
        format!(
            "[[subset]]\nfilename = \"a.ttf\"\nfamily = \"Test\"\nweight = 0\nstyle = \"normal\"\nunicode_range = \"U+0020-007F\"\nsha256 = \"{sha}\"\n"
        ),
        format!(
            "[[subset]]\nfilename = \"a.ttf\"\nfamily = \"Test\"\nweight = 400\nstyle = \"normal\"\nunicode_range = \"U+0020-007F\"\nsha256 = \"{sha}\"\nsha256 = \"{}\"\n",
            "b".repeat(64)
        ),
        format!(
            "[[subset]]\nfamily = \"Test\"\nweight = 400\nstyle = \"normal\"\nunicode_range = \"U+0020-007F\"\nsha256 = \"{sha}\"\n"
        ),
        format!(
            "filename = \"a.ttf\"\n[[subset]]\nfilename = \"b.ttf\"\nfamily = \"Test\"\nweight = 400\nstyle = \"normal\"\nunicode_range = \"U+0020-007F\"\nsha256 = \"{sha}\"\n"
        ),
        format!(
            "[[subset]]\nfilename = \"a.ttf\"\nfamily = \"Test\"\nweight = 400\nstyle = \"normal\"\nunicode_range = \"U+0020-007F\"\nsha256 = \"{}\"\n",
            "0".repeat(64)
        ),
        format!(
            "[[subset]]\nfilename = \"a.ttf\"\nfamily = \"Test\"\nweight = 400\nstyle = \"normal\"\nunicode_range = \"U+0020-007F\"\nsha256 = \"{sha}\"\n[[subset]]\nfilename = \"a.ttf\"\nfamily = \"Test\"\nweight = 700\nstyle = \"normal\"\nunicode_range = \"U+0020-007F\"\nsha256 = \"{sha}\"\n"
        ),
    ] {
        assert!(
            parse_web_manifest(&bad_manifest).is_err(),
            "expected reject for manifest: {bad_manifest}"
        );
    }

    let dup_manifest = concat!(
        "[[subset]]\n",
        "filename = \"a.ttf\"\n",
        "family = \"Bad\"; } * { color:red }\"\n",
        "weight = 400\n",
        "style = \"normal\"\n",
        "unicode_range = \"U+0020-007F\"\n",
        "sha256 = \"0000000000000000000000000000000000000000000000000000000000000000\"\n"
    );
    assert!(parse_web_manifest(dup_manifest).is_err());

    let mut dup_sfnt = minimal_sfnt();
    // Overwrite second table tag (`name`) with `head` to create duplicate tag.
    dup_sfnt[28..32].copy_from_slice(b"head");
    assert!(encode_ttf_to_woff1(&dup_sfnt).is_err());
}

#[cfg(unix)]
#[test]
fn webfont_io_rejects_symlinks() {
    use std::os::unix::fs::symlink;
    use std::time::{SystemTime, UNIX_EPOCH};

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "pn-site-webfont-sym-{}-{nanos}",
        std::process::id()
    ));
    assert!(ensure_real_dir(&dir).is_ok());
    let target = dir.join("outside.bin");
    assert!(write_regular_atomic(&target, b"keep").is_ok());
    let link = dir.join("link.woff");
    assert!(symlink(&target, &link).is_ok());
    assert!(read_regular_bytes_capped(&link, 1024).is_err());
    assert!(write_regular_atomic(&link, b"overwrite").is_err());
    assert_eq!(fs::read(&target).ok().as_deref(), Some(&b"keep"[..]));

    let outside_dir = dir.join("outside-dir");
    assert!(fs::create_dir_all(&outside_dir).is_ok());
    let sym_dir = dir.join("sym-dir");
    assert!(symlink(&outside_dir, &sym_dir).is_ok());
    assert!(ensure_real_dir(&sym_dir.join("nested")).is_err());
    assert!(!outside_dir.join("nested").exists());

    let _ = fs::remove_dir_all(&dir);
}
