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
