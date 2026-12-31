#[test]
fn m35_web_aria_components_and_sbc_ppm_harden_hostile_inputs() {
    use pn_core::is_unsafe_ui_char;
    use pn_sbc::{PlaneCaps, RiskTier, SbcHost, SbcThemeId, WorkspaceKind};
    use pn_web::{MAX_ARIA_ANNOUNCEMENT_CHARS, NxGauge, NxTone, WebDomBridge, render_gauges};

    let mut dom = WebDomBridge::new();
    let mut hostile = concat!(
        "sk-\x1b[31mm35ffisec123456 ",
        "Bea\x1b[31mrer m35ffitok ",
        "SRX-PQC-\x1b[31mSK1:m35fficanary ",
        "\u{009B}2J ",
    )
    .to_owned();
    hostile.push_str(&"x".repeat(128 * 1024));

    let entry = dom.announce_live(hostile);
    assert!(entry.text.chars().count() <= MAX_ARIA_ANNOUNCEMENT_CHARS);
    assert!(!entry.text.chars().any(is_unsafe_ui_char));
    for forbidden in ["[31m", "2J", "m35ffisec123456", "m35ffitok", "m35fficanary"] {
        assert!(
            !entry.text.contains(forbidden),
            "leaked {forbidden:?} in ARIA announcement: {:?}",
            entry.text
        );
    }

    let mut huge_label = "<script>alert(1)</script>".to_owned();
    huge_label.push_str(&"\u{200B}\u{202E}".repeat(12_000));
    let html = render_gauges(&[NxGauge {
        value: "99%",
        label: &huge_label,
        status: "ok",
        pct: 99,
        tone: NxTone::Ok,
        aria_label: &huge_label,
    }]);
    assert!(!html.contains("<script>"));
    assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
    assert!(!html.contains('\u{200B}'));
    assert!(!html.contains('\u{202E}'));

    let header = "P6\n64 32\n255\n";
    let expected_len = header.len() + 64 * 32 * 3;
    for has_c8 in [true, false] {
        let host = match SbcHost::new(
            64,
            32,
            PlaneCaps::new(has_c8, false),
            SbcThemeId::PrangriDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        ) {
            Ok(h) => h,
            Err(err) => panic!("SbcHost::new(has_c8={has_c8}) failed: {err}"),
        };
        let ppm = host.encode_front_ppm();
        assert!(ppm.starts_with(header.as_bytes()));
        assert_eq!(ppm.len(), expected_len);
    }
}

#[test]
fn m36_csi_hyphen_colon_semicolon_bypasses_and_copyable_chip_raw_cap() {
    use pn_core::{WidgetId, is_unsafe_ui_char, sanitize_bounded_ui_text};
    use pn_web::{MAX_ARIA_ANNOUNCEMENT_CHARS, WebDomBridge};
    use pn_widgets::{CopyableCodeChip, MAX_COPY_LABEL_BYTES, MAX_COPY_VALUE_BYTES};

    let mut dom = WebDomBridge::new();
    for (label, raw, leaks) in [
        ("CSI hyphen sk-ant", "sk\x1b[-ant-secret789", &["secret789"][..]),
        ("CSI hyphen SRX-SECRET", "SRX\x1b[-SECRET:topsecret", &["topsecret"][..]),
        ("CSI colon SRX-SECRET", "SRX-SECRET\x1b[:topsecret", &["topsecret"][..]),
        (
            "CSI before PEM",
            "\x1b[-----BEGIN PRIVATE KEY-----\nMIIE_secret_body\n-----END PRIVATE KEY-----",
            &["MIIE_secret_body", "PRIVATE KEY"][..],
        ),
        ("bare CSI split ghp", "err: gh\x1b[p_barecsi456", &["barecsi456"][..]),
        ("C1 CSI split ghp", "err: gh\u{009B}p_c1split789", &["c1split789"][..]),
        (
            "inner semicolon CSI ghp",
            "err: ghp_abcd\x1b[31;1mdef999",
            &["def999"][..],
        ),
        (
            "inner semicolon CSI SRX-SECRET",
            "err: SRX-SECRET:abc\x1b[31;1mdef999",
            &["def999"][..],
        ),
        (
            "inner semicolon CSI Bearer",
            "err: Bearer \x1b[31;1mtok_xyz888",
            &["tok_xyz888"][..],
        ),
        (
            "unterminated CSI prefix ghp",
            "err: \x1b[31;ghp_csi_tail777",
            &["csi_tail777"][..],
        ),
    ] {
        let core_clean = sanitize_bounded_ui_text(raw, 256);
        let aria_entry = dom.announce_live(raw);
        assert!(aria_entry.text.chars().count() <= MAX_ARIA_ANNOUNCEMENT_CHARS);
        for (surface, text) in [("core", core_clean.as_str()), ("aria", aria_entry.text.as_str())] {
            assert!(
                !text.chars().any(is_unsafe_ui_char),
                "{label} ({surface}): unsafe char in {text:?}"
            );
            for leak in leaks {
                assert!(
                    !text.contains(leak),
                    "{label} ({surface}): leaked {leak:?} in {text:?}"
                );
            }
            assert!(
                text.contains("[REDACTED:secret]"),
                "{label} ({surface}): missing redaction marker in {text:?}"
            );
        }
    }

    let mut huge_label = "sk\x1b[-ant-m36chipsec ".to_owned();
    huge_label.push_str(&"L".repeat(128 * 1024));
    let mut huge_val = "\u{200B}\u{202E}val-".to_owned();
    huge_val.push_str(&"V".repeat(128 * 1024));
    let chip = CopyableCodeChip::new(WidgetId(46), huge_label, huge_val);
    assert!(chip.label().len() <= MAX_COPY_LABEL_BYTES);
    assert!(!chip.label().contains("m36chipsec"));
    assert!(!chip.label().chars().any(is_unsafe_ui_char));
    assert!(chip.raw_value().len() <= MAX_COPY_VALUE_BYTES);
    assert!(!chip.raw_value().chars().any(is_unsafe_ui_char));
}
