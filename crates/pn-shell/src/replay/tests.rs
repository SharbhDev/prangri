use crate::snapshot::SnapshotCaps;

use super::*;

#[test]
fn replay_runs_deterministically_protects_safety_modal_and_maps_exit_codes() {
    let fixture = r#"{
        "schema_version": 1,
        "width": 640,
        "height": 360,
        "theme": "prangri-dark",
        "workspace": "ide_full",
        "cvd_safe": true,
        "events": [
            {"kind": "open_lane_b_quarantine", "bundle_id": "b-1", "diff": "+safe", "now_ms": 10},
            {"kind": "key_chord", "key": "escape", "now_ms": 20},
            {"kind": "key_chord", "key": "char", "ch": "a", "alt": true, "now_ms": 30},
            {"kind": "reopen_minimized_safety_modal"},
            {"kind": "resolve_safety_modal", "decision": "allow"},
            {"kind": "clipboard_text", "text": "hello", "now_ms": 40},
            {"kind": "step_frame", "now_us": 50000}
        ]
    }"#;

    let r1 = run_replay_json(fixture, None, SnapshotCaps::default())
        .unwrap_or_else(|e| panic!("replay 1 failed: {e}"));
    let r2 = run_replay_json(fixture, Some(r1.fnv1a64), SnapshotCaps::default())
        .unwrap_or_else(|e| panic!("replay 2 failed: {e}"));
    assert_eq!(r1.snapshot_json, r2.snapshot_json);
    assert_eq!(r1.events_applied, 7);
    assert!(r1.snapshot_json.contains("\"safety_modal_present\":false"));

    let mismatch = run_replay_json(fixture, Some(r1.fnv1a64 ^ 1), SnapshotCaps::default());
    assert_eq!(mismatch.err().map(|e| e.exit_code()), Some(4));

    let bad_schema = r#"{"schema_version":99,"events":[]}"#;
    assert_eq!(
        run_replay_json(bad_schema, None, SnapshotCaps::default())
            .err()
            .map(|e| e.exit_code()),
        Some(2)
    );
}

#[test]
fn parse_replay_fixture_rejects_duplicate_keys_and_trailing_commas() {
    for bad in [
        r#"{"schema_version":2,"schema_version":1,"events":[]}"#,
        r#"{"schema_version":1,"events":[],"events":[]}"#,
        r#"{"schema_version":1,"events":[],}"#,
        r#"{"schema_version":1,"events":[{"kind":"step_frame","kind":"step_frame"}]}"#,
        r#"{"schema_version":1,"events":[{"kind":"pointer_click","x":1,"x":2,"y":3}]}"#,
        r#"{"schema_version":1,"events":[{"kind":"pointer_click","x":1,"y":2,}]}"#,
        r#"{}"#,
    ] {
        let err = parse_replay_fixture(bad).err();
        assert!(
            matches!(err, Some(ReplayError::Schema(_))),
            "expected schema error for {bad}, got {err:?}"
        );
        assert_eq!(err.map(|e| e.exit_code()), Some(2));
    }
}

#[test]
fn replay_pointer_click_focuses_panes_absorbs_safety_scrim_and_handles_negative_coords() {
    let focus_fixture = r#"{
        "schema_version": 1,
        "width": 640,
        "height": 360,
        "theme": "prangri-dark",
        "workspace": "ide_full",
        "events": [
            {"kind": "pointer_click", "x": 320, "y": 300},
            {"kind": "step_frame", "now_us": 16667}
        ]
    }"#;
    let focused_out = run_replay_json(focus_fixture, None, SnapshotCaps::default())
        .unwrap_or_else(|e| panic!("focus pointer_click replay failed: {e}"));
    assert!(
        focused_out
            .snapshot_json
            .contains("\"focused\":\"terminal\"")
    );

    let fixture = r#"{
        "schema_version": 1,
        "width": 640,
        "height": 360,
        "theme": "prangri-dark",
        "workspace": "ide_full",
        "events": [
            {"kind": "pointer_click", "x": 320, "y": 300},
            {"kind": "open_lane_b_quarantine", "bundle_id": "b-click", "diff": "+ok", "now_ms": 10},
            {"kind": "pointer_click", "x": 320, "y": 300},
            {"kind": "pointer_click", "x": -5, "y": -5},
            {"kind": "pointer_click", "x": -2147483648, "y": 2147483647},
            {"kind": "step_frame", "now_us": 16667}
        ]
    }"#;
    let out = run_replay_json(fixture, None, SnapshotCaps::default())
        .unwrap_or_else(|e| panic!("pointer_click replay failed: {e}"));
    assert_eq!(out.events_applied, 6);
    assert!(out.snapshot_json.contains("\"focused\":\"diff\""));
    assert!(out.snapshot_json.contains("\"safety_modal_present\":true"));

    let out2 = run_replay_json(fixture, Some(out.fnv1a64), SnapshotCaps::default())
        .unwrap_or_else(|e| panic!("pointer_click replay 2 failed: {e}"));
    assert_eq!(out.snapshot_json, out2.snapshot_json);
}

#[test]
fn parse_replay_fixture_rejects_cross_kind_fields_and_invalid_dimensions() {
    for bad in [
        r#"{"schema_version":1,"events":[{"kind":"step_frame","x":1}]}"#,
        r#"{"schema_version":1,"events":[{"kind":"key_chord","key":"escape","ch":"a"}]}"#,
        r#"{"schema_version":1,"events":[{"kind":"pointer_click","x":1,"y":2,"now_ms":5}]}"#,
        r#"{"schema_version":1,"events":[{"kind":"reopen_minimized_safety_modal","text":"x"}]}"#,
        r#"{"schema_version":1,"width":0,"height":360,"events":[]}"#,
        r#"{"schema_version":1,"width":640,"height":99999,"events":[]}"#,
    ] {
        let err = run_replay_json(bad, None, SnapshotCaps::default()).err();
        assert!(
            matches!(err, Some(ReplayError::Schema(_))),
            "expected schema error for {bad}, got {err:?}"
        );
        assert_eq!(err.map(|e| e.exit_code()), Some(2));
    }
}

#[test]
fn parse_replay_fixture_sanitizes_and_bounds_schema_error_tokens() {
    let oversized = "x".repeat(8_192);
    let hostile_cases = [
        r#"{"schema_version":1,"bad\u001b[31m\u202e\u061c\u200b\ufe00\ufff9\udb40\udc41key":1,"events":[]}"#
            .to_owned(),
        r#"{"schema_version":1,"theme":"dark\u001b[31m\u202e\u200b\ufe00\ufff9","events":[]}"#
            .to_owned(),
        r#"{"schema_version":1,"events":[{"kind":"set_pane_text","pane":"ed\u001b\u202e\u206a","text":"ok"}]}"#
            .to_owned(),
        r#"{"schema_version":1,"events":[{"kind":"ev\u001b[32m\u202e\u034f\u180b"}]}"#
            .to_owned(),
        format!(r#"{{"schema_version":1,"{oversized}":1,"events":[]}}"#),
        format!(r#"{{"schema_version":1,"theme":"{oversized}","events":[]}}"#),
        format!(
            r#"{{"schema_version":1,"events":[{{"kind":"set_pane_text","pane":"{oversized}","text":"ok"}}]}}"#
        ),
        format!(r#"{{"schema_version":1,"events":[{{"kind":"{oversized}"}}]}}"#),
    ];
    for bad in &hostile_cases {
        let Err(ReplayError::Schema(msg)) = parse_replay_fixture(bad) else {
            panic!("expected ReplayError::Schema for hostile replay fixture");
        };
        assert!(
            msg.len() < 160,
            "unbounded schema error ({} bytes): {msg}",
            msg.len()
        );
        assert!(
            !msg.chars()
                .any(|c| c.is_control() || pn_core::is_unsafe_ui_char(c)),
            "unsafe char leaked into schema error: {msg:?}"
        );
    }
}

#[test]
fn parse_replay_fixture_strips_ansi_payloads_scrubs_secrets_and_rejects_unsafe_key_chords()
-> Result<(), String> {
    let ansi_theme =
        r#"{"schema_version":1,"theme":"dark\u001b[31m\u001b]0;title\u0007tail","events":[]}"#;
    let msg = match parse_replay_fixture(ansi_theme) {
        Err(ReplayError::Schema(m)) => m,
        other => {
            return Err(format!(
                "expected schema error for ansi theme, got {other:?}"
            ));
        }
    };
    assert_eq!(msg, "unknown theme 'darktail'");

    for sample in [
        r#"{"schema_version":1,"theme":"ghp_replay_canary_1234567890","events":[]}"#,
        r#"{"schema_version":1,"theme":"ghp_\u001b[31mreplay_ansi_canary_99","events":[]}"#,
        r#"{"schema_version":1,"workspace":"Bearer replay_jwt_canary_42","events":[]}"#,
    ] {
        let err_msg = match parse_replay_fixture(sample) {
            Err(ReplayError::Schema(m)) => m,
            other => {
                return Err(format!(
                    "expected schema error for secret sample, got {other:?}"
                ));
            }
        };
        assert!(
            !err_msg.contains("canary"),
            "leaked secret in schema error: {err_msg}"
        );
    }

    for bad_ch in [
        r#"{"schema_version":1,"events":[{"kind":"key_chord","key":"char","ch":"\u0000"}]}"#,
        r#"{"schema_version":1,"events":[{"kind":"key_chord","key":"char","ch":"\u001b"}]}"#,
        r#"{"schema_version":1,"events":[{"kind":"key_chord","key":"char","ch":"\u202e"}]}"#,
        r#"{"schema_version":1,"events":[{"kind":"key_chord","key":"char","ch":"\udb40\udc01"}]}"#,
    ] {
        let err = parse_replay_fixture(bad_ch).err();
        assert!(
            matches!(err, Some(ReplayError::Schema(_))),
            "expected schema error for unsafe key_chord {bad_ch}, got {err:?}"
        );
        assert_eq!(err.map(|e| e.exit_code()), Some(2));
    }
    Ok(())
}

#[test]
fn m37_parse_replay_fixture_blocks_bare_csi_hyphen_colon_semicolon_and_pem_bypasses()
-> Result<(), String> {
    for (label, theme_json, leaks) in [
        (
            "bare ESC split ghp",
            r"gh\u001bp_m37esc123",
            &["m37esc123"][..],
        ),
        (
            "bare CSI split ghp",
            r"gh\u001b[p_m37csi456",
            &["m37csi456"][..],
        ),
        ("C1 CSI split ghp", r"gh\u009bp_m37c1789", &["m37c1789"][..]),
        (
            "CSI hyphen sk-ant",
            r"sk\u001b[-ant-m37ant01",
            &["m37ant01"][..],
        ),
        (
            "C1 CSI hyphen sk-ant",
            r"sk\u009b-ant-m37c1ant",
            &["m37c1ant"][..],
        ),
        (
            "CSI hyphen SRX-SECRET",
            r"SRX\u001b[-SECRET:m37srx01",
            &["m37srx01"][..],
        ),
        (
            "CSI colon SRX-SECRET",
            r"SRX-SECRET\u001b[:m37col01",
            &["m37col01"][..],
        ),
        (
            "CSI before PEM",
            r"\u001b[-----BEGIN PRIVATE KEY-----\nMIIE_m37pem\n-----END PRIVATE KEY-----",
            &["MIIE_m37pem", "PRIVATE KEY"][..],
        ),
        (
            "inner semicolon CSI ghp",
            r"ghp_abcd\u001b[31;1mm37semi1",
            &["m37semi1"][..],
        ),
        (
            "inner semicolon CSI Bearer",
            r"Bearer \u001b[31;1mm37semi2",
            &["m37semi2"][..],
        ),
        (
            "unterminated CSI prefix",
            r"\u001b[31;ghp_m37tail1",
            &["m37tail1"][..],
        ),
    ] {
        let fixture = format!(r#"{{"schema_version":1,"theme":"{theme_json}","events":[]}}"#);
        let msg = match parse_replay_fixture(&fixture) {
            Err(ReplayError::Schema(m)) => m,
            other => return Err(format!("{label}: expected Schema error, got {other:?}")),
        };
        assert!(
            !msg.chars()
                .any(|c| c.is_control() || pn_core::is_unsafe_ui_char(c)),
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
    Ok(())
}
