use super::*;

#[test]
fn announce_live_strips_controls_bidi_invisibles_and_caps_length() {
    let mut dom = WebDomBridge::new();
    let entry = dom.announce_live("Saved\x1b[31m\u{202E} file\u{200B}!");
    assert_eq!(entry.seq, 1);
    assert_eq!(entry.text, "Saved file!");

    let long = "x".repeat(MAX_ARIA_ANNOUNCEMENT_CHARS + 128);
    let capped = dom.announce_live(long);
    assert_eq!(capped.seq, 2);
    assert_eq!(capped.text.chars().count(), MAX_ARIA_ANNOUNCEMENT_CHARS);
}

#[test]
fn m35_announce_live_blocks_ansi_csi_and_c1_split_secrets() {
    use pn_core::is_unsafe_ui_char;

    let mut dom = WebDomBridge::new();
    let mut hostile = concat!(
        "sk-\x1b[31mm35websec123456 ",
        "Bea\x1b[31mrer m35webtok ",
        "SRX-PQC-\x1b[31mSK1:m35webcanary ",
        "\u{009B}2J ",
    )
    .to_owned();
    hostile.push_str(&"x".repeat(128 * 1024));

    let entry = dom.announce_live(hostile);
    assert!(entry.text.chars().count() <= MAX_ARIA_ANNOUNCEMENT_CHARS);
    assert!(!entry.text.chars().any(is_unsafe_ui_char));
    for forbidden in ["[31m", "2J", "m35websec123456", "m35webtok", "m35webcanary"] {
        assert!(
            !entry.text.contains(forbidden),
            "leaked {forbidden:?} in ARIA live announcement: {:?}",
            entry.text
        );
    }
}

#[test]
fn virtualized_find_tracks_incremental_utf16_offsets_across_surrogates() {
    let line = "😀a中😀a";
    let hits = virtualized_find(&[line], "a", 10);
    assert_eq!(hits.len(), 2);
    // First 'a': after 4-byte emoji (2 UTF-16 code units).
    assert_eq!(hits[0].byte_start, ByteOffset(4));
    assert_eq!(hits[0].utf16_start, Utf16UnitOffset(2));
    assert_eq!(hits[0].utf16_end, Utf16UnitOffset(3));
    // Second 'a': after emoji(2) + 'a'(1) + '中'(1) + emoji(2) = 6 UTF-16 units.
    assert_eq!(hits[1].byte_start, ByteOffset(12));
    assert_eq!(hits[1].utf16_start, Utf16UnitOffset(6));
    assert_eq!(hits[1].utf16_end, Utf16UnitOffset(7));
}

#[test]
fn virtualized_find_clamps_usize_max_to_max_matches_cap() {
    let dense = "a".repeat(MAX_VIRTUALIZED_FIND_MATCHES + 128);
    let hits = virtualized_find(&[dense.as_str()], "a", usize::MAX);
    assert_eq!(hits.len(), MAX_VIRTUALIZED_FIND_MATCHES);
}

#[test]
fn sync_aria_mirror_deduplicates_bounds_converges_under_patch_cap_and_renders_flags() {
    use pn_core::{AriaMirrorNode, MAX_ARIA_NODES, Rect};

    let make_node = |id: u64, label: &str, flags: A11yStateFlags| AriaMirrorNode {
        id,
        parent_id: None,
        role: A11yRole::Button,
        bounds: Rect::new(0, 0, 10, 10),
        flags,
        live: A11yLivePoliteness::Off,
        label: label.to_owned(),
        value_text: String::new(),
        description: String::new(),
        mount_generation: 0,
    };

    let mut dom = WebDomBridge::new();
    let overlays = OverlayDispatcher::new();
    let flags = A11yStateFlags::default()
        .with(A11yStateFlags::EXPANDED)
        .with(A11yStateFlags::PRESSED)
        .with(A11yStateFlags::REQUIRED);
    let dup_snap = AriaMirrorSnapshot {
        focus_node_id: Some(0),
        safety_modal_active: false,
        nodes: vec![
            make_node(1, "Old", A11yStateFlags::default()),
            make_node(1, "New", flags),
        ],
        dropped_nodes: 0,
    };
    let _ = dom.sync_aria_mirror(&dup_snap, &overlays);
    assert_eq!(dom.mirror_nodes().len(), 1);
    assert_eq!(dom.mirror_nodes()[0].label, "New");
    assert_eq!(dom.mirror_focus_id(), None);
    let html = dom.render_aria_mirror_html();
    assert!(html.contains("aria-expanded=\"true\""));
    assert!(html.contains("aria-pressed=\"true\""));
    assert!(html.contains("aria-required=\"true\""));

    // Over-cap snapshot (> MAX_ARIA_PATCH_OPS) converges across two syncs without dropping focus.
    let total = MAX_ARIA_NODES + 64;
    let big_snap = AriaMirrorSnapshot {
        focus_node_id: Some(42),
        safety_modal_active: false,
        nodes: (1..=total as u64)
            .map(|id| make_node(id, "Item", A11yStateFlags::default()))
            .collect(),
        dropped_nodes: 0,
    };
    let p1 = dom.sync_aria_mirror(&big_snap, &overlays);
    assert_eq!(p1.len(), MAX_ARIA_PATCH_OPS);
    assert_eq!(dom.mirror_focus_id(), Some(42));
    assert!(dom.mirror_nodes().len() < MAX_ARIA_NODES);

    let p2 = dom.sync_aria_mirror(&big_snap, &overlays);
    assert!(!p2.is_empty());
    assert_eq!(dom.mirror_nodes().len(), MAX_ARIA_NODES);
    assert!(dom.sync_aria_mirror(&big_snap, &overlays).is_empty());
}

#[test]
fn m22_sync_aria_mirror_strips_focused_on_inert_and_disabled_nodes_and_omits_data_focused() {
    use pn_core::{AriaMirrorNode, OverlayEntry, OverlayLayer, Rect, SafetyModalMeta};

    let make_node = |id: u64, role: A11yRole, flags: A11yStateFlags| AriaMirrorNode {
        id,
        parent_id: None,
        role,
        bounds: Rect::new(0, 0, 40, 20),
        flags,
        live: A11yLivePoliteness::Off,
        label: "Item".to_owned(),
        value_text: String::new(),
        description: String::new(),
        mount_generation: 0,
    };

    let mut dom = WebDomBridge::new();
    let mut overlays = OverlayDispatcher::new();
    let dis_snap = AriaMirrorSnapshot {
        focus_node_id: Some(1),
        safety_modal_active: false,
        nodes: vec![make_node(
            1,
            A11yRole::Button,
            A11yStateFlags::default()
                .with(A11yStateFlags::DISABLED)
                .with(A11yStateFlags::FOCUSED),
        )],
        dropped_nodes: 0,
    };
    let _ = dom.sync_aria_mirror(&dis_snap, &overlays);
    assert_eq!(dom.mirror_focus_id(), None);
    assert!(
        !dom.mirror_nodes()[0]
            .flags
            .contains(A11yStateFlags::FOCUSED)
    );
    let dis_html = dom.render_aria_mirror_html();
    assert!(dis_html.contains("aria-disabled=\"true\""));
    assert!(!dis_html.contains("data-focused=\"true\""));

    assert!(
        overlays
            .push_safety_modal(
                OverlayEntry {
                    id: 90,
                    layer: OverlayLayer::SafetyModal,
                    title: "Approve".to_owned(),
                    bounds: Rect::new(0, 0, 120, 80),
                    traps_focus: true,
                },
                SafetyModalMeta {
                    summary: "Confirm".to_owned(),
                    risk_tier_code: 2,
                    cvd_safe: false,
                },
            )
            .is_ok()
    );
    let modal_snap = AriaMirrorSnapshot {
        focus_node_id: Some(3),
        safety_modal_active: true,
        nodes: vec![
            make_node(
                2,
                A11yRole::TextInput,
                A11yStateFlags::default().with(A11yStateFlags::FOCUSED),
            ),
            make_node(
                3,
                A11yRole::ModalDialog,
                A11yStateFlags::default()
                    .with(A11yStateFlags::MODAL)
                    .with(A11yStateFlags::FOCUSED),
            ),
        ],
        dropped_nodes: 0,
    };
    let _ = dom.sync_aria_mirror(&modal_snap, &overlays);
    assert!(dom.mirror_nodes()[0].inert);
    assert!(
        !dom.mirror_nodes()[0]
            .flags
            .contains(A11yStateFlags::FOCUSED)
    );
    assert!(!dom.mirror_nodes()[1].inert);
    assert!(
        dom.mirror_nodes()[1]
            .flags
            .contains(A11yStateFlags::FOCUSED)
    );
    let modal_html = dom.render_aria_mirror_html();
    assert!(modal_html.contains("id=\"pn-a11y-2\" role=\"textbox\" aria-label=\"Item\" inert>"));
    assert!(modal_html.contains("id=\"pn-a11y-3\" role=\"alertdialog\" aria-label=\"Item\" aria-modal=\"true\" data-focused=\"true\""));
}

#[test]
fn m28_sync_aria_mirror_blocks_inert_focus_and_bounds_raw_scan() {
    use pn_core::{AriaMirrorNode, OverlayEntry, OverlayLayer, Rect, SafetyModalMeta};

    let make_node = |id: u64, role: A11yRole, flags: A11yStateFlags| AriaMirrorNode {
        id,
        parent_id: None,
        role,
        bounds: Rect::new(0, 0, 40, 20),
        flags,
        live: A11yLivePoliteness::Off,
        label: "Item".to_owned(),
        value_text: String::new(),
        description: String::new(),
        mount_generation: 0,
    };

    let mut dom = WebDomBridge::new();
    let mut overlays = OverlayDispatcher::new();

    // Explicit INERT flag must block focus target even without SafetyModal.
    let inert_snap = AriaMirrorSnapshot {
        focus_node_id: Some(7),
        safety_modal_active: false,
        nodes: vec![make_node(
            7,
            A11yRole::Button,
            A11yStateFlags::default()
                .with(A11yStateFlags::INERT)
                .with(A11yStateFlags::FOCUSED),
        )],
        dropped_nodes: 0,
    };
    let patches = dom.sync_aria_mirror(&inert_snap, &overlays);
    assert_eq!(dom.mirror_focus_id(), None);
    assert!(
        !patches
            .iter()
            .any(|p| matches!(p, AriaShadowPatch::SetFocus { id: Some(7) }))
    );

    // Under active unminimized SafetyModal, non-safety focus is blocked while ModalDialog works.
    assert!(
        overlays
            .push_safety_modal(
                OverlayEntry {
                    id: 91,
                    layer: OverlayLayer::SafetyModal,
                    title: "Confirm".to_owned(),
                    bounds: Rect::new(0, 0, 120, 80),
                    traps_focus: true,
                },
                SafetyModalMeta {
                    summary: "Review".to_owned(),
                    risk_tier_code: 2,
                    cvd_safe: false,
                },
            )
            .is_ok()
    );
    let non_safety_focus = AriaMirrorSnapshot {
        focus_node_id: Some(2),
        safety_modal_active: true,
        nodes: vec![
            make_node(2, A11yRole::TextInput, A11yStateFlags::default()),
            make_node(
                3,
                A11yRole::ModalDialog,
                A11yStateFlags::default().with(A11yStateFlags::MODAL),
            ),
        ],
        dropped_nodes: 0,
    };
    let modal_patches = dom.sync_aria_mirror(&non_safety_focus, &overlays);
    assert_eq!(dom.mirror_focus_id(), None);
    assert!(
        !modal_patches
            .iter()
            .any(|p| matches!(p, AriaShadowPatch::SetFocus { id: Some(2) }))
    );

    let safety_focus = AriaMirrorSnapshot {
        focus_node_id: Some(3),
        ..non_safety_focus
    };
    let _ = dom.sync_aria_mirror(&safety_focus, &overlays);
    assert_eq!(dom.mirror_focus_id(), Some(3));

    // 128 KiB invisible-prefix payload truncates at MAX_ARIA_RAW_SCAN_BYTES -> "".
    let flooded = format!("{}ok", "\u{200B}".repeat(45_000));
    assert_eq!(dom.announce_live(flooded).text, "");

    let mixed = format!(
        "hi\u{202E}\u{0600} token=sk-supersecret123456 {}",
        "a".repeat(1_000)
    );
    let cleaned = dom.announce_live(mixed).text;
    assert!(cleaned.chars().count() <= MAX_ARIA_ANNOUNCEMENT_CHARS);
    assert!(!cleaned.contains('\u{202E}'));
    assert!(!cleaned.contains('\u{0600}'));
    assert!(!cleaned.contains("sk-supersecret123456"));
    assert!(cleaned.contains("[REDACTED:secret]"));
}

#[test]
fn sync_aria_mirror_never_leaves_dangling_focus_under_patch_cap_swap() {
    use pn_core::{AriaMirrorNode, Rect};

    let make_node = |id: u64| AriaMirrorNode {
        id,
        parent_id: None,
        role: A11yRole::Button,
        bounds: Rect::new(0, 0, 10, 10),
        flags: A11yStateFlags::default(),
        live: A11yLivePoliteness::Off,
        label: "Item".to_owned(),
        value_text: String::new(),
        description: String::new(),
        mount_generation: 0,
    };

    let mut dom = WebDomBridge::new();
    let overlays = OverlayDispatcher::new();
    let count = MAX_ARIA_MIRROR_NODES as u64;

    // Populate MAX_ARIA_MIRROR_NODES nodes focused on id=1 across two syncs.
    let snap_a = AriaMirrorSnapshot {
        focus_node_id: Some(1),
        safety_modal_active: false,
        nodes: (1..=count).map(make_node).collect(),
        dropped_nodes: 0,
    };
    let _ = dom.sync_aria_mirror(&snap_a, &overlays);
    let _ = dom.sync_aria_mirror(&snap_a, &overlays);
    assert_eq!(dom.mirror_nodes().len(), MAX_ARIA_MIRROR_NODES);
    assert_eq!(dom.mirror_focus_id(), Some(1));

    // Swap to disjoint nodes focused on id=10_001; first sync exhausts patch cap on removals.
    let snap_b = AriaMirrorSnapshot {
        focus_node_id: Some(10_001),
        safety_modal_active: false,
        nodes: (10_001..=10_000 + count).map(make_node).collect(),
        dropped_nodes: 0,
    };
    let p1 = dom.sync_aria_mirror(&snap_b, &overlays);
    assert_eq!(p1.len(), MAX_ARIA_PATCH_OPS);
    assert_eq!(dom.mirror_focus_id(), None);
    assert!(
        dom.mirror_focus_id()
            .is_none_or(|fid| dom.mirror_nodes().iter().any(|n| n.id == fid))
    );

    let p2 = dom.sync_aria_mirror(&snap_b, &overlays);
    assert!(!p2.is_empty());
    assert_eq!(dom.mirror_focus_id(), Some(10_001));
    assert!(dom.mirror_nodes().iter().any(|n| n.id == 10_001));

    let _ = dom.sync_aria_mirror(&snap_b, &overlays);
    assert!(dom.sync_aria_mirror(&snap_b, &overlays).is_empty());
    assert_eq!(dom.mirror_nodes().len(), MAX_ARIA_MIRROR_NODES);
    assert_eq!(dom.mirror_focus_id(), Some(10_001));
}

#[test]
fn m33_dom_aria_blocks_split_secrets_and_preserves_char_cap() {
    let mut dom = WebDomBridge::new();
    let mut payload = concat!(
        "sk-\u{200B}m33leak12345 ",
        "pass\u{200C}word=m33hunter2 ",
        "Bea\u{202E}rer m33tok9876 ",
        "sk-\nm33nlsecret ",
        "\x1b[31m\u{0600}\u{1BCA0}\u{1D173}\u{E0041}"
    )
    .to_owned();
    payload.push_str(&"x".repeat(128 * 1024));

    let entry = dom.announce_live(payload);
    assert!(entry.text.chars().count() <= MAX_ARIA_ANNOUNCEMENT_CHARS);
    assert!(!entry.text.chars().any(pn_core::is_unsafe_ui_char));
    for leak in ["m33leak12345", "m33hunter2", "m33tok9876", "m33nlsecret"] {
        assert!(
            !entry.text.contains(leak),
            "leaked {leak} in: {}",
            entry.text
        );
    }

    let ml = dom.announce_live("Authorization: topsecret99\nnext_safe_word");
    assert_eq!(ml.text, "Authorization: [REDACTED:secret]");
}
