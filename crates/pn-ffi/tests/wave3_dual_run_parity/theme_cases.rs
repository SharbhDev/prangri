// Test cases, included so that test names do not change.

#[test]
fn pn_core_theme_lut_dual_run_bit_exact() {
    use pn_core::theme::{PRANGRI_DARK, PRANGRI_LIGHT};
    use pn_core::theme_lut::{
        CvdKind, apca_lc_abs_q16, oklab_delta_e_q16, simulate_machado_oklab_q16,
    };

    assert_eq!(sn_core::theme_lut_verify(), 1);

    let bad = sn_core::theme_simulate_machado_oklab_q16(0xFFFF_FFFF, 99);
    assert_eq!(
        (bad.l, bad.a, bad.b, bad.pad),
        (0, 0, 0, 0),
        "invalid cvd_kind must fail closed"
    );

    let mut samples: Vec<u32> = vec![
        0xFF00_0000,
        0xFF01_0101,
        0xFF10_1010,
        0xFF20_2020,
        0xFF80_8080,
        0xFFFF_FFFF,
    ];
    for t in [&PRANGRI_DARK, &PRANGRI_LIGHT] {
        samples.extend([
            t.bg_canvas,
            t.bg_recessed,
            t.bg_elevated,
            t.bg_overlay,
            t.fg_primary,
            t.fg_secondary,
            t.fg_muted,
            t.fg_disabled,
            t.accent_primary,
            t.accent_on_primary,
            t.cvd_status_pass,
            t.cvd_status_warn,
            t.cvd_status_fail,
            t.cvd_status_info,
        ]);
    }
    for &theme_id in &pn_sbc::ALL_THEMES {
        let sw = pn_sbc::theme_swatches(theme_id);
        samples.extend([
            sw.bg_canvas,
            sw.bg_recessed,
            sw.fg_primary,
            sw.fg_muted,
            sw.accent,
            sw.border,
        ]);
    }

    for &fg in &samples {
        for &bg in &samples {
            assert_eq!(
                sn_core::theme_apca_lc_abs_q16(fg, bg),
                apca_lc_abs_q16(fg, bg),
                "APCA Q16.16 mismatch for fg=0x{fg:08x} bg=0x{bg:08x}"
            );
        }
    }

    for kind in [CvdKind::Protan, CvdKind::Deutan, CvdKind::Tritan] {
        let mut r_labs = Vec::with_capacity(samples.len());
        let mut s_labs = Vec::with_capacity(samples.len());
        for &argb in &samples {
            let r_lab = simulate_machado_oklab_q16(argb, kind);
            let s_lab = sn_core::theme_simulate_machado_oklab_q16(argb, kind as u8);
            assert_eq!(
                (s_lab.l, s_lab.a, s_lab.b, s_lab.pad),
                (r_lab[0], r_lab[1], r_lab[2], 0),
                "Machado OKLab mismatch for {kind:?} argb=0x{argb:08x}"
            );
            r_labs.push(r_lab);
            s_labs.push(s_lab);
        }
        for i in 0..r_labs.len() {
            for j in 0..r_labs.len() {
                assert_eq!(
                    sn_core::theme_oklab_delta_e_q16(s_labs[i], s_labs[j]),
                    oklab_delta_e_q16(r_labs[i], r_labs[j]),
                    "OKLab delta_E mismatch for {kind:?} pair ({i}, {j})"
                );
            }
        }
    }
}

#[test]
fn pn_core_theme_pack_dual_run_bit_exact() {
    use pn_core::theme::{
        PRANGRI_DARK, PRANGRI_LIGHT, PRANGRI_METRICS, ThemeValidationError, composite_srgb_bps,
    };
    use pn_core::theme_pack::{
        THEME_PACK_HEADER_BYTES, THEME_PACK_PAYLOAD_BYTES, ThemePackError, decode_theme_pack_v1,
        encode_theme_pack_v1, parse_theme_pack_header_v1, theme_pack_fnv1a64,
    };

    assert_eq!(sn_core::theme_pack_verify(), 1);

    // 1. composite_srgb_bps across dark/light pairs and alpha_bps extremes.
    let pairs = [
        (PRANGRI_DARK.bg_hover, PRANGRI_DARK.bg_canvas),
        (PRANGRI_DARK.bg_active, PRANGRI_DARK.bg_elevated),
        (PRANGRI_LIGHT.bg_selection, PRANGRI_LIGHT.bg_canvas),
        (0xFFFF_FFFF, 0xFF00_0000),
        (0xFF00_0000, 0xFFFF_FFFF),
    ];
    for &(fg, bg) in &pairs {
        for &bps in &[0u16, 1, 3_500, 4_500, 5_000, 10_000, 15_000, u16::MAX] {
            assert_eq!(
                sn_core::theme_pack_composite_srgb_bps(fg, bg, bps),
                composite_srgb_bps(fg, bg, bps),
                "composite_srgb_bps mismatch for fg={fg:#x} bg={bg:#x} bps={bps}"
            );
        }
    }

    let to_arr = |bytes: &[u8]| -> SrxArrU8_256 {
        let mut arr = SrxArrU8_256 { data: [0u8; 256] };
        let n = bytes.len().min(256);
        arr.data[..n].copy_from_slice(&bytes[..n]);
        arr
    };

    let map_err = |err: ThemePackError| -> u8 {
        match err {
            ThemePackError::CapacityExceeded { .. } => 1,
            ThemePackError::TruncatedHeader => 2,
            ThemePackError::BadMagic => 3,
            ThemePackError::UnsupportedVersion(_) => 4,
            ThemePackError::UnsupportedFlags(_) => 5,
            ThemePackError::TruncatedPayload => 6,
            ThemePackError::ChecksumMismatch => 7,
            ThemePackError::InvalidPolarity(_) => 8,
            ThemePackError::InvalidBool(_) => 9,
            ThemePackError::Validation(ThemeValidationError::AntiSpoofRejected) => 10,
            ThemePackError::Validation(_) => 99,
        }
    };

    // 2. FNV-1a empty and "PNT1".
    let empty_arr = SrxArrU8_256 { data: [0u8; 256] };
    assert_eq!(
        sn_core::theme_pack_fnv1a64(&empty_arr, 0, 0),
        theme_pack_fnv1a64(&[])
    );
    let pnt1_arr = to_arr(b"PNT1");
    assert_eq!(
        sn_core::theme_pack_fnv1a64(&pnt1_arr, 0, 4),
        theme_pack_fnv1a64(b"PNT1")
    );

    // 3. Valid PRANGRI_DARK and PRANGRI_LIGHT round-trip parity.
    for &(tokens, expected_polarity) in &[(&PRANGRI_DARK, 0u8), (&PRANGRI_LIGHT, 1u8)] {
        let mut wire = Vec::new();
        let Ok(hdr) = encode_theme_pack_v1(tokens, &PRANGRI_METRICS, &mut wire) else {
            panic!("encode_theme_pack_v1");
        };
        let arr = to_arr(&wire);
        assert_eq!(
            sn_core::theme_pack_fnv1a64(
                &arr,
                THEME_PACK_HEADER_BYTES as u32,
                THEME_PACK_PAYLOAD_BYTES as u32
            ),
            hdr.fnv1a64
        );
        let parsed = sn_core::theme_pack_parse_header_v1(&arr, wire.len() as u32);
        assert_eq!(parsed.err_code, 0);
        assert_eq!(parsed.fnv1a64, hdr.fnv1a64);
        assert_eq!(parsed.payload_len, hdr.payload_len);
        assert_eq!(parsed.version, hdr.version);
        assert_eq!(parsed.flags, hdr.flags);

        let Ok(r_ds) = decode_theme_pack_v1(&wire) else {
            panic!("decode_theme_pack_v1");
        };
        let admitted = sn_core::theme_pack_admit_untrusted_v1(&arr, wire.len() as u32);
        assert_eq!(admitted.err_code, 0);
        assert_eq!(admitted.polarity, expected_polarity);
        assert_eq!(admitted.polarity, r_ds.tokens.polarity as u8);
    }

    // 4. Error parity across all header, checksum, polarity, bool, and anti-spoof mutations.
    let mut base_wire = Vec::new();
    let Ok(_) = encode_theme_pack_v1(&PRANGRI_DARK, &PRANGRI_METRICS, &mut base_wire) else {
        panic!("encode base");
    };
    let resign = |buf: &mut [u8]| {
        let h = theme_pack_fnv1a64(&buf[THEME_PACK_HEADER_BYTES..]);
        buf[12..20].copy_from_slice(&h.to_le_bytes());
    };

    // CapacityExceeded (4097 bytes)
    let big = vec![0u8; 4_097];
    let Err(r_cap) = parse_theme_pack_header_v1(&big) else {
        panic!("expected capacity err");
    };
    assert_eq!(
        sn_core::theme_pack_parse_header_v1(&empty_arr, 4_097).err_code,
        map_err(r_cap)
    );

    // TruncatedHeader (19 bytes)
    let Err(r_th) = parse_theme_pack_header_v1(&base_wire[..19]) else {
        panic!("expected truncated header");
    };
    assert_eq!(
        sn_core::theme_pack_parse_header_v1(&to_arr(&base_wire[..19]), 19).err_code,
        map_err(r_th)
    );

    // Header/checksum mutation cases
    let mut bad_magic = base_wire.clone();
    bad_magic[0] = b'X';
    let mut bad_ver = base_wire.clone();
    bad_ver[4..6].copy_from_slice(&2u16.to_le_bytes());
    let mut bad_flags = base_wire.clone();
    bad_flags[6..8].copy_from_slice(&1u16.to_le_bytes());
    let mut bad_len = base_wire.clone();
    bad_len[8..12].copy_from_slice(&196u32.to_le_bytes());
    let mut bad_crc = base_wire.clone();
    bad_crc[40] ^= 0xFF;

    for case in [&bad_magic, &bad_ver, &bad_flags, &bad_len, &bad_crc] {
        let Err(r_err) = decode_theme_pack_v1(case) else {
            panic!("expected decode error");
        };
        let s_out = sn_core::theme_pack_admit_untrusted_v1(&to_arr(case), case.len() as u32);
        assert_eq!(s_out.err_code, map_err(r_err));
    }

    // Payload mutations (re-signed so checksum passes and payload checks execute)
    let mut bad_pol = base_wire.clone();
    bad_pol[20] = 2;
    resign(&mut bad_pol);

    let mut bad_bool = base_wire.clone();
    bad_bool[143] = 2;
    resign(&mut bad_bool);

    // Precedence check: BOTH translucent color AND invalid bool -> must return InvalidBool (9)
    let mut bool_and_alpha = base_wire.clone();
    bool_and_alpha[24] = 0x80;
    bool_and_alpha[144] = 7;
    resign(&mut bool_and_alpha);

    let mut bad_alpha = base_wire.clone();
    bad_alpha[24] = 0x7F;
    resign(&mut bad_alpha);

    let mut bad_focus = base_wire.clone();
    bad_focus[81..85].copy_from_slice(&0xFFFF_00FFu32.to_le_bytes());
    resign(&mut bad_focus);

    let mut bad_focus_outer = base_wire.clone();
    bad_focus_outer[85..89].copy_from_slice(&0xFF00_0000u32.to_le_bytes());
    resign(&mut bad_focus_outer);

    let mut bad_reduced = base_wire.clone();
    bad_reduced[143] = 1;
    resign(&mut bad_reduced);

    let mut bad_cvd = base_wire.clone();
    bad_cvd[144] = 1;
    resign(&mut bad_cvd);

    let mut bad_hover_bps = base_wire.clone();
    bad_hover_bps[137..139].copy_from_slice(&10_001u16.to_le_bytes());
    resign(&mut bad_hover_bps);

    let mut bad_lh = base_wire.clone();
    bad_lh[147..149].copy_from_slice(&10u16.to_le_bytes());
    resign(&mut bad_lh);

    let mut bad_body = base_wire.clone();
    bad_body[157..159].copy_from_slice(&11u16.to_le_bytes());
    resign(&mut bad_body);

    let mut bad_focus_px = base_wire.clone();
    bad_focus_px[183..185].copy_from_slice(&1u16.to_le_bytes());
    resign(&mut bad_focus_px);

    let mut bad_spread = base_wire.clone();
    bad_spread[187..189].copy_from_slice(&17u16.to_le_bytes());
    resign(&mut bad_spread);

    let mut bad_blur = base_wire.clone();
    bad_blur[189..191].copy_from_slice(&49u16.to_le_bytes());
    resign(&mut bad_blur);

    let mut bad_elev_bps = base_wire.clone();
    bad_elev_bps[191..193].copy_from_slice(&10_001u16.to_le_bytes());
    resign(&mut bad_elev_bps);

    for case in [
        &bad_pol,
        &bad_bool,
        &bool_and_alpha,
        &bad_alpha,
        &bad_focus,
        &bad_focus_outer,
        &bad_reduced,
        &bad_cvd,
        &bad_hover_bps,
        &bad_lh,
        &bad_body,
        &bad_focus_px,
        &bad_spread,
        &bad_blur,
        &bad_elev_bps,
    ] {
        let Err(r_err) = decode_theme_pack_v1(case) else {
            panic!("expected payload decode/anti-spoof error");
        };
        let s_out = sn_core::theme_pack_admit_untrusted_v1(&to_arr(case), case.len() as u32);
        assert_eq!(s_out.err_code, map_err(r_err));
    }
}
