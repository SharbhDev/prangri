use super::*;
use crate::security::validate_no_inline_style_attr;

fn assert_clean_html(html: &str) {
    let lower = html.to_ascii_lowercase();
    assert!(!lower.contains("<script"), "forbidden <script in {html}");
    assert!(
        validate_no_inline_style_attr(html),
        "forbidden style= in {html}"
    );
    assert!(!lower.contains("onclick="), "forbidden onclick= in {html}");
    assert!(!lower.contains("javascript:"), "forbidden js url in {html}");
}

#[test]
fn stepper_and_css_are_clean() {
    assert!(NX_COMPONENTS_CSS.contains("--nx-accent"));
    assert!(NX_COMPONENTS_CSS.contains("nx-badge"));
    assert!(NX_COMPONENTS_CSS.contains("@supports (backdrop-filter:blur(1px))"));
    assert!(NX_COMPONENTS_CSS.contains("#morph-auto"));
    assert!(NX_COMPONENTS_CSS.contains("#morph-f5"));
    assert!(NX_COMPONENTS_CSS.contains("#density-compact"));
    assert!(NX_COMPONENTS_CSS.contains("prefers-reduced-motion"));
    assert!(!NX_COMPONENTS_CSS.contains("999px"));
    assert!(NX_INTERACTIVE_CSS.contains("nx-step-enter"));
    assert!(!NX_INTERACTIVE_CSS.contains("backdrop-filter"));
    assert!(!NX_INTERACTIVE_CSS.contains("#morph-"));
    assert!(!NX_INTERACTIVE_CSS.contains("#density-"));
    assert!(!NX_INTERACTIVE_CSS.contains("999px"));
    assert!(!NX_INTERACTIVE_CSS.contains("translateY("));
    let badges = [NxBadge {
        label: "Fail-Closed",
        tone: NxTone::Ok,
    }];
    let steps = [
        NxStep {
            label: "Intent",
            eyebrow: "01",
            title: "User <script>x</script>",
            body: "Parse safely \"quoted\".",
            code: Some("let x = 1;"),
            badges: &badges,
        },
        NxStep {
            label: "Gate",
            eyebrow: "02",
            title: "Policy",
            body: "Check rules.",
            code: None,
            badges: &[],
        },
        NxStep {
            label: "Sandbox",
            eyebrow: "03",
            title: "Contain",
            body: "Isolate writes.",
            code: None,
            badges: &[],
        },
        NxStep {
            label: "Undo",
            eyebrow: "04",
            title: "Restore",
            body: "Revert atomically.",
            code: None,
            badges: &[],
        },
    ];
    let html = render_stepper(&NxStepper {
        id: "test-step\"bad",
        aria_label: "Test stepper",
        steps: &steps,
    });
    assert_clean_html(&html);
    assert!(html.contains("nx-stepper--4"));
    assert!(html.contains("&lt;script&gt;x&lt;/script&gt;"));
    assert!(html.contains("id=\"test-stepbad-1\""));
}

#[test]
fn compare_bento_gauges_accordion_popover_island_are_clean() {
    let rows = [NxCompareRow {
        metric: "Memory",
        baseline_label: "900 MiB",
        baseline_pct: 92,
        native_label: "180 MiB",
        native_pct: 18,
        delta: "5x smaller",
        tone: NxTone::Ok,
    }];
    let cmp = render_compare(&NxCompare {
        id: "cmp-1",
        baseline_name: "Baseline",
        native_name: "Native",
        rows: &rows,
        evidence_summary: Some("Method"),
        evidence_body: Some("Measured vs Target."),
    });
    assert_clean_html(&cmp);
    assert!(cmp.contains("nx-w-90") && cmp.contains("nx-w-20"));

    let bento = render_bento(&[NxBentoCard {
        span: 6,
        eyebrow: "Core",
        title: "Card",
        body: "Body",
        foot: Some("Foot"),
        href: Some("javascript:alert(1)"),
        tone: Some(NxTone::Info),
    }]);
    assert_clean_html(&bento);
    assert!(bento.contains("href=\"#\""));

    let gauges = render_gauges(&[NxGauge {
        value: "100%",
        label: "Gate",
        status: "Measured",
        pct: 100,
        tone: NxTone::Ok,
        aria_label: "100 percent pass",
    }]);
    assert_clean_html(&gauges);
    assert!(gauges.contains("nx-arc-100"));

    let acc = render_accordion(
        "faq",
        &[NxAccordionItem {
            question: "Why?",
            answer: "Safety.",
            open: true,
        }],
    );
    assert_clean_html(&acc);
    assert!(acc.contains("name=\"faq\"") && acc.contains(" open"));

    let pop = render_popover(&NxPopover {
        id: "pop-1",
        trigger_label: "Proof",
        title: "Title",
        body: "Body",
        code: Some("allow()"),
        link_href: Some("/docs/"),
        link_label: Some("Docs"),
    });
    assert_clean_html(&pop);
    assert!(pop.contains("popovertarget=\"pop-1\""));

    let island = render_island_cta(&NxIslandCta {
        eyebrow: "Airlocked Lab",
        title: "Launch",
        body: "Try live.",
        primary_href: "/play/",
        primary_label: "Open",
        secondary_href: Some("/docs/"),
        secondary_label: Some("Docs"),
        badges: &[NxBadge {
            label: "SRI Pinned",
            tone: NxTone::Info,
        }],
    });
    assert_clean_html(&island);
    assert!(island.contains("nx-island-cta"));
}

#[test]
fn flow_diagram_and_safe_href_reject_unsafe_chars() {
    let nodes = [
        NxFlowNode {
            id: "n1\"bad",
            eyebrow: "01",
            title: "Input <x>",
            sub: "sub-1",
            tone: NxTone::Info,
        },
        NxFlowNode {
            id: "n2",
            eyebrow: "02",
            title: "Gate",
            sub: "inv-2",
            tone: NxTone::Danger,
        },
        NxFlowNode {
            id: "n3",
            eyebrow: "03",
            title: "Tier",
            sub: "Tier2",
            tone: NxTone::Warn,
        },
        NxFlowNode {
            id: "n4",
            eyebrow: "04",
            title: "Result",
            sub: "DENY",
            tone: NxTone::Ok,
        },
    ];
    let svg = render_flow(&NxFlow {
        id: "test-flow",
        aria_label: "Pipeline",
        nodes: &nodes,
    });
    assert_clean_html(&svg);
    assert!(svg.contains("id=\"n1bad\" data-state=\"info\""));
    assert!(svg.contains("Input &lt;x&gt;"));
    assert_eq!(svg.matches("nx-flow-edge").count(), 3);

    for bad in [
        "//evil.example/phish",
        "/\\evil.example/phish",
        "https://ok.example/\r\nInjected",
        "/docs/\u{202E}spoof",
        "/docs/\u{206A}fmt",
        "/docs/\u{E0041}tag",
    ] {
        assert_eq!(safe_href(bad), "#", "expected '#' for {bad:?}");
    }
    assert_eq!(safe_href("/docs/"), "/docs/");
    assert_eq!(safe_href("#section"), "#section");
    assert_eq!(safe_href("https://prangri.dev/"), "https://prangri.dev/");
}

#[test]
fn m21_components_strip_unsafe_unicode_guard_empty_ids_and_reject_malformed_hrefs() {
    let evil = "ok\x1b\u{202E}\u{200B}\u{206A}\u{FFF9}\u{FE0E}\u{E0041}⚠\u{FE0F}";
    let escaped = esc(evil);
    for forbidden in [
        '\x1b',
        '\u{202E}',
        '\u{200B}',
        '\u{206A}',
        '\u{FFF9}',
        '\u{FE0E}',
        '\u{E0041}',
    ] {
        assert!(!escaped.contains(forbidden), "esc leaked {forbidden:?}");
    }
    assert!(escaped.contains("ok") && escaped.contains("⚠\u{FE0F}"));

    let code = esc_code("line1\nline2\x1b\u{202E}<tag>");
    assert_eq!(code, "line1\nline2&lt;tag&gt;");

    let empty_id = "\"<> ";
    assert_eq!(safe_id(empty_id), "nx-id");

    let steps = [
        NxStep {
            label: evil,
            eyebrow: "01",
            title: "A",
            body: "B",
            code: Some("a\nb\x1b"),
            badges: &[],
        },
        NxStep {
            label: "2",
            eyebrow: "02",
            title: "C",
            body: "D",
            code: None,
            badges: &[],
        },
        NxStep {
            label: "3",
            eyebrow: "03",
            title: "E",
            body: "F",
            code: None,
            badges: &[],
        },
    ];
    let stepper = render_stepper(&NxStepper {
        id: empty_id,
        aria_label: evil,
        steps: &steps,
    });
    assert_clean_html(&stepper);
    assert!(stepper.contains("id=\"nx-id-1\""));
    assert!(stepper.contains("<code>a\nb</code>"));

    let cmp = render_compare(&NxCompare {
        id: empty_id,
        baseline_name: "A",
        native_name: "B",
        rows: &[],
        evidence_summary: None,
        evidence_body: None,
    });
    assert!(cmp.contains("id=\"nx-id\""));

    let acc = render_accordion(
        empty_id,
        &[NxAccordionItem {
            question: "Q",
            answer: "A",
            open: false,
        }],
    );
    assert!(acc.contains("name=\"nx-id\""));

    let pop = render_popover(&NxPopover {
        id: empty_id,
        trigger_label: "T",
        title: "Title",
        body: "Body",
        code: Some("x\ny\u{202E}"),
        link_href: Some("https:///evil"),
        link_label: Some("Link"),
    });
    assert!(pop.contains("popovertarget=\"nx-id\""));
    assert!(pop.contains("<code>x\ny</code>"));
    assert!(pop.contains("href=\"#\""));

    let flow = render_flow(&NxFlow {
        id: empty_id,
        aria_label: "Flow",
        nodes: &[NxFlowNode {
            id: empty_id,
            eyebrow: "01",
            title: "T",
            sub: "S",
            tone: NxTone::Ok,
        }],
    });
    assert!(flow.contains("id=\"nx-id\""));
    assert!(!flow.contains("id=\"\""));

    let too_long = format!("https://prangri.dev/{}", "a".repeat(MAX_SAFE_HREF_BYTES));
    for bad in [
        "https://",
        "http://",
        "https:///evil",
        "http://\\evil",
        "https://ok.dev/a b",
        "/docs/a\u{00A0}b",
        too_long.as_str(),
    ] {
        assert_eq!(safe_href(bad), "#", "expected '#' for {bad:?}");
    }
    assert_eq!(safe_href("/docs/"), "/docs/");
    assert_eq!(safe_href("#section"), "#section");
    assert_eq!(safe_href("https://prangri.dev/"), "https://prangri.dev/");
    assert_eq!(
        safe_href("http://localhost:8080/play"),
        "http://localhost:8080/play"
    );
}

#[test]
fn safe_href_rejects_userinfo_backslashes_and_invalid_ports_and_safe_id_caps_length() {
    for bad in [
        "https://prangri.dev@evil.example/login",
        "http://user:pass@evil.example/",
        "https://evil.example\\@prangri.dev",
        "https://prangri.dev/docs\\evil",
        "/docs\\evil",
        "https://:443/x",
        "https://prangri.dev:/x",
        "https://prangri.dev:0/x",
        "https://prangri.dev:0443/x",
        "https://prangri.dev:99999/x",
        "https://prangri.dev:abc/x",
        "https://[::1/x",
        "https://[not-ipv6]:443/x",
        "https://../x",
        "https://a..b/x",
        "https://-bad.dev/x",
        "https://bad-.dev/x",
        "https://a]b/x",
        "https://foo!bar/x",
        "https://bad%2fhost/x",
        "https://2852039166/x",
        "https://0x7f000001/x",
    ] {
        assert_eq!(safe_href(bad), "#", "expected '#' for {bad:?}");
    }
    assert_eq!(
        safe_href("https://[::1]:8443/docs"),
        "https://[::1]:8443/docs"
    );
    assert_eq!(
        safe_href("https://198.51.100.1/docs"),
        "https://198.51.100.1/docs"
    );

    let huge_id = "a".repeat(MAX_SAFE_ID_BYTES + 64);
    assert_eq!(safe_id(&huge_id).len(), MAX_SAFE_ID_BYTES);
}

#[test]
fn editorial_morph_v3_helpers_and_css_are_clean() {
    let inputs = render_editorial_state_inputs();
    assert_clean_html(inputs);
    for id in [
        "id=\"theme-light\"",
        "id=\"theme-auto\" checked",
        "id=\"theme-dark\"",
        "id=\"vision\"",
        "id=\"morph-auto\" checked",
        "id=\"morph-f0\"",
        "id=\"morph-f5\"",
        "id=\"density-compact\"",
        "id=\"density-normal\" checked",
        "id=\"density-comfortable\"",
        "id=\"pal-default\" checked",
        "id=\"pal-catppuccin\"",
        "id=\"pal-onedark\"",
    ] {
        assert!(inputs.contains(id), "state inputs missing {id}");
    }
    let hdr = render_editorial_header_controls("https://github.com/Tantrh/prangri", "GitHub");
    assert_clean_html(&hdr);
    assert!(hdr.contains("popovertarget=\"appearance-popover\""));
    assert!(hdr.contains("class=\"mode-switch\""));
    assert!(hdr.contains("https://github.com/Tantrh/prangri"));

    let pop = render_appearance_popover();
    assert_clean_html(&pop);
    assert!(pop.contains("id=\"appearance-popover\""));
    assert!(pop.contains("hw-chip--p3"));
    assert!(pop.contains("hw-chip--slow"));

    let mob = render_mobile_appearance_controls();
    assert_clean_html(&mob);
    assert!(mob.contains("for=\"theme-auto\""));

    let stage = render_ed_stage(
        "Architecture showcase",
        "0 B JS",
        &[
            EdStageTab {
                tab_label: "Capsules",
                title: "Safety Capsules",
                body: "Isolated approval band.",
                code: "$ pn gate --capsules\nOK",
                links: &[("/proofs/", "Proofs")],
            },
            EdStageTab {
                tab_label: "LUT",
                title: "Scrim LUT",
                body: "24 verified themes.",
                code: "$ pn lut --check\nOK",
                links: &[],
            },
        ],
    );
    assert_clean_html(&stage);
    assert!(stage.contains("class=\"ed-stage\""));
    assert!(stage.contains("id=\"ed-st-1\" checked"));
    assert!(stage.contains("id=\"ed-st-2\""));
    assert!(NX_COMPONENTS_CSS.contains("@media (update:slow)"));
    assert!(NX_COMPONENTS_CSS.contains("@media (color-gamut:p3)"));
    assert!(NX_COMPONENTS_CSS.contains("@media (dynamic-range:high)"));
    assert!(NX_COMPONENTS_CSS.contains("@media (prefers-reduced-transparency:reduce)"));
}

#[test]
fn kit_html_is_zero_js_and_escaped() {
    let badge = render_kit_badge("<script>x</script>", "ok");
    let card = render_kit_card("Title", "Body");
    let code = render_kit_code("let x = 1;");
    let side = render_kit_sidebar("App", &["Home", "Inbox"]);
    let field = render_kit_field("email", "Email", "a@b.c");
    let dialog = render_kit_alert_dialog("confirm", "Delete", "Remove file.");
    let quiz = render_kit_questionnaire("Quiz", &["Q1"]);
    for html in [
        badge.as_str(),
        card.as_str(),
        code.as_str(),
        side.as_str(),
        field.as_str(),
        dialog.as_str(),
        quiz.as_str(),
        render_kit_kbd("Cmd+K").as_str(),
        render_kit_spinner("Load").as_str(),
        render_kit_message("Hello").as_str(),
        render_kit_separator().as_str(),
        render_kit_label("Name", true).as_str(),
        render_kit_input_group("$", "9", ".00").as_str(),
        render_kit_native_select("os", &["macOS", "Linux"]).as_str(),
        render_kit_aspect("Hero", 16, 9).as_str(),
        render_kit_type("heading", "Title").as_str(),
        render_kit_direction("rtl", "Copy").as_str(),
        render_kit_dropdown("More", &["A", "B"]).as_str(),
        render_kit_hover_card("User", "Profile").as_str(),
        render_kit_popover("Help", "Hint").as_str(),
        render_kit_menubar(&["File", "Edit"]).as_str(),
        render_kit_nav_menu("Docs", &["API"]).as_str(),
        render_kit_carousel("Slides", &["One", "Two"]).as_str(),
        render_kit_date("due", "Due", "2026-12-31").as_str(),
        render_kit_item("Inbox", "3 unread").as_str(),
        render_kit_bubble("Hi").as_str(),
        render_kit_attachment("notes.txt").as_str(),
        render_kit_marker("Today").as_str(),
        render_kit_scroller("Chat", &["A", "B"]).as_str(),
        render_kit_trace("span").as_str(),
    ] {
        assert_clean_html(html);
    }
    assert!(!badge.contains("<script>"));
    assert!(badge.contains("&lt;script&gt;"));
}

#[test]
fn kit_code_and_trace_preserve_lines_and_escape_content() {
    let input = "// note\r\nrun();\n\n\x1b\u{202E}<tag>&";
    let expected = "// note\nrun();\n\n&lt;tag&gt;&amp;";
    for html in [render_kit_code(input), render_kit_trace(input)] {
        assert!(html.contains(expected), "unexpected output: {html:?}");
        assert_clean_html(&html);
    }
}
