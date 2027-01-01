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
        (
            "CSI hyphen sk-ant",
            "sk\x1b[-ant-secret789",
            &["secret789"][..],
        ),
        (
            "CSI hyphen SRX-SECRET",
            "SRX\x1b[-SECRET:topsecret",
            &["topsecret"][..],
        ),
        (
            "CSI colon SRX-SECRET",
            "SRX-SECRET\x1b[:topsecret",
            &["topsecret"][..],
        ),
        (
            "CSI before PEM",
            "\x1b[-----BEGIN PRIVATE KEY-----\nMIIE_secret_body\n-----END PRIVATE KEY-----",
            &["MIIE_secret_body", "PRIVATE KEY"][..],
        ),
        (
            "bare CSI split ghp",
            "err: gh\x1b[p_barecsi456",
            &["barecsi456"][..],
        ),
        (
            "C1 CSI split ghp",
            "err: gh\u{009B}p_c1split789",
            &["c1split789"][..],
        ),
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
        for (surface, text) in [
            ("core", core_clean.as_str()),
            ("aria", aria_entry.text.as_str()),
        ] {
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

#[test]
fn m37_replay_schema_error_blocks_csi_bypasses_and_lane_b_caps_prealloc() {
    use pn_core::is_unsafe_ui_char;
    use pn_seam::sanitize_lane_b_text;
    use pn_shell::{ReplayError, parse_replay_fixture};

    for (label, theme_json, leaks) in [
        (
            "bare ESC split ghp",
            r"gh\u001bp_m37ffiesc",
            &["m37ffiesc"][..],
        ),
        (
            "bare CSI split ghp",
            r"gh\u001b[p_m37fficsi",
            &["m37fficsi"][..],
        ),
        ("C1 CSI split ghp", r"gh\u009bp_m37ffic1", &["m37ffic1"][..]),
        (
            "CSI hyphen sk-ant",
            r"sk\u001b[-ant-m37ffiant",
            &["m37ffiant"][..],
        ),
        (
            "CSI colon SRX-SECRET",
            r"SRX-SECRET\u001b[:m37fficol",
            &["m37fficol"][..],
        ),
        (
            "CSI before PEM",
            r"\u001b[-----BEGIN PRIVATE KEY-----\nMIIE_m37ffipem\n-----END PRIVATE KEY-----",
            &["MIIE_m37ffipem", "PRIVATE KEY"][..],
        ),
        (
            "inner semicolon CSI ghp",
            r"ghp_abcd\u001b[31;1mm37ffisemi",
            &["m37ffisemi"][..],
        ),
        (
            "unterminated CSI prefix",
            r"\u001b[31;ghp_m37ffitail",
            &["m37ffitail"][..],
        ),
    ] {
        let fixture = format!(r#"{{"schema_version":1,"theme":"{theme_json}","events":[]}}"#);
        let msg = match parse_replay_fixture(&fixture) {
            Err(ReplayError::Schema(m)) => m,
            other => panic!("{label}: expected Schema error, got {other:?}"),
        };
        assert!(
            !msg.chars().any(|c| c.is_control() || is_unsafe_ui_char(c)),
            "{label}: unsafe char in {msg:?}"
        );
        for leak in leaks {
            assert!(!msg.contains(leak), "{label}: leaked {leak:?} in {msg:?}");
        }
        assert!(
            msg.contains("[REDACTED:secret]"),
            "{label}: missing redaction marker in {msg:?}"
        );
    }

    let mut hostile_lane_b = "\u{200B}\u{202E}".repeat(24_000);
    hostile_lane_b.push_str("ok");
    assert_eq!(sanitize_lane_b_text(&hostile_lane_b), "ok");
}

#[test]
fn m38_inline_widgets_and_a11y_bridge_block_csi_k_inv_12_bypasses() {
    use pn_core::is_unsafe_ui_char;
    use pn_sbc::RiskTier;
    use pn_widgets::{
        ChangeProvenance, DiffFileSection, PlanChecklistWidget, PlanStepItem, PlanStepKind,
        UnifiedDiffWidget, format_ambient_usage_badge,
    };

    #[cfg(feature = "desktop-host")]
    let host = match pn_ffi::desktop_host::DesktopHost::new(64, 64, 0xFF00_0000, "m38-a11y") {
        Ok(h) => h,
        Err(err) => panic!("DesktopHost::new failed: {err}"),
    };

    for (case, raw, leaks) in [
        ("bare CSI ghp", "gh\x1b[p_m38fficsi", &["m38fficsi"][..]),
        ("C1 CSI ghp", "gh\u{009B}p_m38ffic1", &["m38ffic1"][..]),
        (
            "CSI hyphen sk-ant",
            "sk\x1b[-ant-m38ffiant",
            &["m38ffiant"][..],
        ),
        (
            "CSI colon SRX-SECRET",
            "SRX-SECRET\x1b[:m38fficol",
            &["m38fficol"][..],
        ),
        (
            "CSI before PEM",
            "\x1b[-----BEGIN PRIVATE KEY-----\nMIIE_m38ffipem\n-----END PRIVATE KEY-----",
            &["MIIE_m38ffipem", "PRIVATE KEY"][..],
        ),
        (
            "inner semicolon CSI ghp",
            "ghp_abcd\x1b[31;1mm38ffisemi",
            &["m38ffisemi"][..],
        ),
        (
            "unterminated CSI prefix",
            "\x1b[31;ghp_m38ffitail",
            &["m38ffitail"][..],
        ),
    ] {
        let plan = PlanChecklistWidget::new(
            1,
            "plan",
            vec![PlanStepItem {
                id: 1,
                kind: PlanStepKind::Run,
                summary: raw.to_owned(),
                selected: true,
                risk: RiskTier::Low,
            }],
            64,
        );
        let plan_row = plan.format_row(0).unwrap_or_default();

        let diff = UnifiedDiffWidget::from_sections(
            2,
            "diff",
            vec![DiffFileSection::new(raw, vec![])],
            64,
        );
        let diff_header = diff.lines()[0].text.clone();

        let prov = ChangeProvenance {
            change_id: [0xAB; 16],
            turn_id: 38,
            title: raw.to_owned(),
        };
        let chip = prov.chip_label();

        let (badge, _) = format_ambient_usage_badge(10, 5, 100, 1_000, raw);

        #[cfg_attr(not(feature = "desktop-host"), allow(unused_mut))]
        let mut checks = vec![
            ("plan.row0", plan_row.as_str(), false),
            ("diff.header", diff_header.as_str(), false),
            ("prov.chip", chip.as_str(), false),
            ("usage.badge", badge.as_str(), true),
        ];
        #[cfg(feature = "desktop-host")]
        let (a11y_root, a11y_btn) = {
            let tree =
                host.build_accesskit_tree(raw, false, &[(2, pn_core::A11yRole::Button, raw)]);
            (
                tree.nodes[0].1.label().unwrap_or("").to_owned(),
                tree.nodes[1].1.label().unwrap_or("").to_owned(),
            )
        };
        #[cfg(feature = "desktop-host")]
        {
            checks.push(("a11y.root", a11y_root.as_str(), false));
            checks.push(("a11y.btn", a11y_btn.as_str(), false));
        }

        for (surface, text, case_insensitive) in checks {
            assert!(
                !text.chars().any(is_unsafe_ui_char),
                "{case} ({surface}): unsafe char in {text:?}"
            );
            assert!(
                !text.contains("[31m"),
                "{case} ({surface}): leaked [31m in {text:?}"
            );
            for leak in leaks {
                assert!(
                    !text.contains(leak),
                    "{case} ({surface}): leaked {leak:?} in {text:?}"
                );
            }
            let has_marker = if case_insensitive {
                text.to_ascii_lowercase().contains("[redacted:secret]")
            } else {
                text.contains("[REDACTED:secret]")
            };
            assert!(
                has_marker,
                "{case} ({surface}): missing redaction marker in {text:?}"
            );
        }
    }
}

#[test]
fn m39_receipt_and_rollback_errors_block_csi_k_inv_12_bypasses() {
    use pn_core::is_unsafe_ui_char;
    use pn_ffi::rollback::{BackendConfigError, GuiBackend, RuntimeBackend};

    for (case, raw, leaks) in [
        ("bare ESC ghp", "gh\x1bp_m39ffiesc", &["m39ffiesc"][..]),
        ("bare CSI ghp", "gh\x1b[p_m39fficsi", &["m39fficsi"][..]),
        ("C1 CSI ghp", "gh\u{009B}p_m39ffic1", &["m39ffic1"][..]),
        (
            "CSI hyphen sk-ant",
            "sk\x1b[-ant-m39ffiant",
            &["m39ffiant"][..],
        ),
        (
            "CSI colon SRX-SECRET",
            "SRX-SECRET\x1b[:m39fficol",
            &["m39fficol"][..],
        ),
        (
            "CSI PEM",
            "\x1b[-----BEGIN PRIVATE KEY-----\nMIIE_m39ffipem\n-----END PRIVATE KEY-----",
            &["MIIE_m39ffipem", "PRIVATE KEY"][..],
        ),
        (
            "inner semicolon CSI ghp",
            "ghp_abcd\x1b[31;1mm39ffisemi",
            &["m39ffisemi"][..],
        ),
        (
            "unterminated CSI prefix",
            "\x1b[31;ghp_m39ffitail",
            &["m39ffitail"][..],
        ),
        (
            "URL userinfo",
            "https://alice:m39ffipass@example.test/api",
            &["m39ffipass"][..],
        ),
    ] {
        let rt = RuntimeBackend::parse(raw)
            .err()
            .map(|e| e.to_string())
            .unwrap_or_default();
        let gui = GuiBackend::parse(raw)
            .err()
            .map(|e| e.to_string())
            .unwrap_or_default();
        let direct = BackendConfigError::UnknownBackend(raw.to_owned()).to_string();

        #[cfg_attr(not(feature = "desktop-host"), allow(unused_mut))]
        let mut checks = vec![
            ("rollback.rt", rt.as_str()),
            ("rollback.gui", gui.as_str()),
            ("rollback.direct", direct.as_str()),
        ];

        #[cfg(feature = "desktop-host")]
        let receipt_json = pn_desktop::FirstHourReceipt::fail(
            raw,
            pn_desktop::FirstHourArtifact::PnGui,
            pn_desktop::FirstHourInput::None,
            None,
            pn_desktop::FirstHourErrorClass::WindowInit,
            raw,
        )
        .to_json();
        #[cfg(feature = "desktop-host")]
        checks.push(("receipt.json", receipt_json.as_str()));

        for (surface, text) in checks {
            if surface != "receipt.json" {
                assert!(
                    !text.chars().any(is_unsafe_ui_char),
                    "{case} ({surface}): unsafe char in {text:?}"
                );
            }
            assert!(
                !text.contains("[31m"),
                "{case} ({surface}): leaked [31m in {text:?}"
            );
            for leak in leaks {
                assert!(
                    !text.contains(leak),
                    "{case} ({surface}): leaked {leak:?} in {text:?}"
                );
            }
            assert!(
                text.contains("[REDACTED:secret]"),
                "{case} ({surface}): missing redaction marker in {text:?}"
            );
        }
    }
}

#[test]
fn m40_cli_guard_and_bounded_prealloc_block_raw_soft_csi_bypasses() {
    #[allow(dead_code)]
    #[path = "../../src/bin/cli_guard/mod.rs"]
    mod cli_guard;

    use pn_core::{WidgetId, is_unsafe_ui_char};
    use pn_platform::{ClipboardPayload, SanitizedClipboard, quarantine_clipboard};
    use pn_sbc::sanitize_paste_bytes;
    use pn_widgets::{DataTable, SortOrder, TableColumn, TableRow};

    for (case, raw, leaks) in [
        (
            "raw_soft bare ESC split + CSI tail",
            "err: gh\x1bp_m40one \x1b[31;ghp_m40two",
            &["m40one", "m40two"][..],
        ),
        (
            "raw_soft bare CSI + CSI tail",
            "err: gh\x1b[p_m40bare \x1b[31;ghp_m40tail",
            &["m40bare", "m40tail"][..],
        ),
        (
            "raw_soft CSI hyphen + CSI tail",
            "err: sk\x1b[-ant-m40ant \x1b[31;ghp_m40tail2",
            &["m40ant", "m40tail2"][..],
        ),
        (
            "raw_soft CSI colon + CSI tail",
            "err: SRX-SECRET\x1b[:m40col \x1b[31;ghp_m40tail3",
            &["m40col", "m40tail3"][..],
        ),
        (
            "raw_soft inner semicolon CSI + CSI tail",
            "err: ghp_abc\x1b[31;1mm40semi \x1b[31;ghp_m40tail4",
            &["m40semi", "m40tail4"][..],
        ),
        (
            "raw_std ANSI-split URL + CSI tail",
            "err: ht\x1b[31mtps://alice:m40urlpw@host.test/a \x1b[31;ghp_m40tail5",
            &["m40urlpw", "m40tail5"][..],
        ),
        (
            "raw_soft CSI PEM + CSI tail",
            "err: \x1b[-----BEGIN PRIVATE KEY-----\nMIIE_m40pem\n-----END PRIVATE KEY----- \x1b[31;ghp_m40tail6",
            &["MIIE_m40pem", "PRIVATE KEY", "m40tail6"][..],
        ),
    ] {
        let out = cli_guard::sanitize_terminal_text(raw);
        assert!(
            !out.chars().any(is_unsafe_ui_char),
            "{case}: unsafe char in {out:?}"
        );
        assert!(
            !out.contains('\x1b') && !out.contains("[31m"),
            "{case}: escape leaked in {out:?}"
        );
        for leak in leaks {
            assert!(!out.contains(leak), "{case}: leaked {leak:?} in {out:?}");
        }
        assert!(
            out.contains(cli_guard::REDACTED_TAG),
            "{case}: missing redaction marker in {out:?}"
        );
    }

    let mut huge = "\x1b[31;ghp_m40huge ".to_owned();
    huge.push_str(&"é".repeat(48 * 1024));
    let trunc = cli_guard::sanitize_terminal_text(&huge);
    assert!(trunc.ends_with(" ... [truncated]"));
    assert!(trunc.len() <= 8 * 1024 + " ... [truncated]".len());
    assert!(!trunc.contains("m40huge"));

    let mut huge_html = "<script>".to_owned();
    huge_html.push_str(&"x".repeat(64 * 1024));
    huge_html.push_str("</script>ok");
    let html_res = quarantine_clipboard(ClipboardPayload::Html(huge_html.into_bytes()));
    assert_eq!(html_res, Ok(SanitizedClipboard::Text("ok".to_owned())));
    let mut bad_clip = "\x1b".to_owned();
    bad_clip.push_str(&"x".repeat(64 * 1024));
    assert!(quarantine_clipboard(ClipboardPayload::PlainText(bad_clip.into_bytes())).is_err());

    let mut bad_paste = "\u{202E}".to_owned();
    bad_paste.push_str(&"p".repeat(60 * 1024));
    assert!(sanitize_paste_bytes(bad_paste.as_bytes()).is_err());

    let mut table = DataTable::new(
        WidgetId(50),
        "tbl",
        vec![TableColumn::new(1, "Name", 16)],
        vec![
            TableRow::new(1, vec!["ẞeta".to_owned()]),
            TableRow::new(2, vec!["alpha".to_owned()]),
        ],
        16,
        64,
    );
    table.sort_by_column(0, SortOrder::Ascending);
    assert_eq!(table.display_order(), &[1, 0]);
}

#[test]
fn m41_core_rollback_a11y_throttle_and_kms_block_csi_semicolon_k_inv_12_bypasses() {
    use pn_core::{is_unsafe_ui_char, sanitize_bounded_ui_text};
    use pn_ffi::os_leaf::EditableA11yThrottle;
    use pn_ffi::rollback::{BackendConfigError, GuiBackend, RuntimeBackend};

    let combined_cases = [
        (
            "ghp inner semicolon CSI + CSI tail",
            "ghp_abc\x1b[31;1mm41semi \x1b[31;ghp_m41tail",
            &["m41semi", "m41tail"][..],
        ),
        (
            "SRX-SECRET inner semicolon CSI + CSI tail",
            "SRX-SECRET:abc\x1b[31;1mm41srx \x1b[31;ghp_m41tail2",
            &["m41srx", "m41tail2"][..],
        ),
        (
            "Bearer inner semicolon CSI + CSI tail",
            "Bearer abc\x1b[31;1mm41b \x1b[31;ghp_m41tail3",
            &["m41b", "m41tail3"][..],
        ),
        (
            "password= inner semicolon CSI + CSI tail",
            "password=abc\x1b[31;1mm41pw \x1b[31;ghp_m41tail4",
            &["m41pw", "m41tail4"][..],
        ),
        (
            "Authorization inner semicolon CSI + CSI tail",
            "Authorization: tok\x1b[31;1mm41auth \x1b[31;ghp_m41tail5",
            &["m41auth", "m41tail5"][..],
        ),
    ];

    for (case, raw, leaks) in combined_cases {
        let core_clean = sanitize_bounded_ui_text(raw, 256);
        let rt = RuntimeBackend::parse(raw)
            .err()
            .map(|e| e.to_string())
            .unwrap_or_default();
        let gui = GuiBackend::parse(raw)
            .err()
            .map(|e| e.to_string())
            .unwrap_or_default();
        let direct = BackendConfigError::UnknownBackend(raw.to_owned()).to_string();

        for (surface, text) in [
            ("core", core_clean.as_str()),
            ("rollback.rt", rt.as_str()),
            ("rollback.gui", gui.as_str()),
            ("rollback.direct", direct.as_str()),
        ] {
            assert!(
                !text.chars().any(is_unsafe_ui_char),
                "{case} ({surface}): unsafe char in {text:?}"
            );
            assert!(
                !text.contains("[31"),
                "{case} ({surface}): leaked CSI fragment in {text:?}"
            );
            for leak in leaks {
                assert!(
                    !text.contains(leak),
                    "{case} ({surface}): leaked {leak:?} in {text:?}"
                );
            }
            assert!(
                text.contains("[REDACTED:secret]"),
                "{case} ({surface}): missing redaction marker in {text:?}"
            );
        }
    }

    // EditableA11yThrottle: ANSI CSI/OSC, K-INV-12 secrets, combined CSI semicolon+tail, and newline->space.
    let mut nl_throttle = EditableA11yThrottle::new(41, "ok\nnext");
    let nl_snap = nl_throttle.build_snapshot(1_000, true, "hi", 1, false);
    assert_eq!(nl_snap.as_ref().map(|s| s.label.as_str()), Some("ok next"));

    for (case, raw, leaks) in [
        (
            "throttle ANSI CSI + ghp",
            "\x1b[31mghp_m41thr1\x1b[0m",
            &["m41thr1", "[31m"][..],
        ),
        (
            "throttle OSC title + sk-ant",
            "\x1b]0;title\x07sk\x1b[-ant-m41thr2",
            &["title", "m41thr2"][..],
        ),
        ("throttle Bearer", "Bearer m41thr3", &["m41thr3"][..]),
        (
            "throttle PEM",
            "\x1b[-----BEGIN PRIVATE KEY-----\nMIIE_m41thr4\n-----END PRIVATE KEY-----",
            &["MIIE_m41thr4", "PRIVATE KEY"][..],
        ),
        (
            "throttle URL userinfo",
            "https://alice:m41thr5@example.test/api",
            &["m41thr5"][..],
        ),
        (
            "throttle combined CSI semicolon + tail",
            "ghp_abc\x1b[31;1mm41thr6 \x1b[31;ghp_m41thr7",
            &["m41thr6", "m41thr7", "[31"][..],
        ),
    ] {
        let mut throttle = EditableA11yThrottle::new(42, raw);
        let snap = throttle.build_snapshot(1_000, true, "hi", 1, false);
        let label = snap.as_ref().map(|s| s.label.as_str()).unwrap_or("");
        assert!(
            !label.chars().any(is_unsafe_ui_char),
            "{case}: unsafe char in {label:?}"
        );
        assert!(
            !label.contains('\x1b') && !label.contains("[31"),
            "{case}: leaked escape in {label:?}"
        );
        for leak in leaks {
            assert!(
                !label.contains(leak),
                "{case}: leaked {leak:?} in {label:?}"
            );
        }
        assert!(
            label.contains("[REDACTED:secret]"),
            "{case}: missing redaction marker in {label:?}"
        );
    }

    #[cfg(feature = "sbc-kms")]
    {
        use pn_ffi::sbc_kms::{KmsError, validate_drm_device_path};
        use std::path::Path;

        for (case, raw, leaks) in [
            (
                "kms ANSI CSI + ghp",
                "/dev/dri/\x1b[31mghp_m41kms1\x1b[0m",
                &["m41kms1", "[31m"][..],
            ),
            (
                "kms OSC title + SRX-SECRET",
                "/dev/dri/\x1b]0;spoof\x07SRX-SECRET:m41kms2",
                &["spoof", "m41kms2"][..],
            ),
            ("kms Bearer", "/dev/dri/Bearer m41kms3", &["m41kms3"][..]),
            (
                "kms combined CSI semicolon + tail",
                "/dev/dri/ghp_abc\x1b[31;1mm41kms4 \x1b[31;ghp_m41kms5",
                &["m41kms4", "m41kms5", "[31"][..],
            ),
        ] {
            let Err(KmsError::DeviceUnavailable { path, .. }) =
                validate_drm_device_path(Path::new(raw))
            else {
                panic!("{case}: expected DeviceUnavailable error");
            };
            assert!(
                !path.chars().any(is_unsafe_ui_char),
                "{case}: unsafe char in {path:?}"
            );
            assert!(
                !path.contains('\x1b') && !path.contains("[31"),
                "{case}: leaked escape in {path:?}"
            );
            for leak in leaks {
                assert!(!path.contains(leak), "{case}: leaked {leak:?} in {path:?}");
            }
            assert!(
                path.contains("[REDACTED:secret]"),
                "{case}: missing redaction marker in {path:?}"
            );
        }
    }
}
