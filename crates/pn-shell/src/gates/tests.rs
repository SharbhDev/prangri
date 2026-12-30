use pn_platform::{ClipboardPayload, SanitizedClipboard, quarantine_clipboard};

use super::platform::inv_gui_02_html_script_stripped;
use super::*;

#[test]
fn gate_suite_report_to_json_escapes_control_chars_per_rfc8259() {
    let report = GateSuiteReport {
        candidate: "prangri-pure-rust",
        version: "0.1.0",
        tier0_pass: true,
        hard_fail_breached: false,
        all_passed: true,
        gates: vec![GateResult {
            id: "G-ctrl",
            passed: true,
            detail: "line1\nline2\r\t\x00\x08\x0c\"quoted\"\\end".to_owned(),
        }],
    };
    let json = report.to_json();
    assert!(!json.contains('\n') && !json.contains('\r') && !json.contains('\t'));
    assert!(!json.contains('\0'));
    assert!(json.contains("line1\\nline2\\r\\t\\u0000\\b\\f\\\"quoted\\\"\\\\end"));
}

fn gate(id: &'static str, passed: bool) -> GateResult {
    GateResult {
        id,
        passed,
        detail: String::new(),
    }
}

#[test]
fn summarize_gates_clears_tier0_when_any_gate_fails_matching_wave3_verdict() {
    let report = summarize_gates(vec![gate("G-ok", true), gate("G-bad", false)]);
    assert!(!report.all_passed);
    assert!(report.hard_fail_breached);
    assert!(!report.tier0_pass);
}

#[test]
fn summarize_gates_sets_tier0_when_all_gates_pass() {
    let report = summarize_gates(vec![gate("G-ok", true)]);
    assert!(report.all_passed);
    assert!(!report.hard_fail_breached);
    assert!(report.tier0_pass);
}

#[test]
fn inv_gui_02_gate_requires_script_body_removed_from_html() {
    let result = gate_inv_gui_02_clipboard();
    assert!(result.passed, "{}", result.detail);
    assert_eq!(
        quarantine_clipboard(ClipboardPayload::Html(b"<script>x</script>ok".to_vec())),
        Ok(SanitizedClipboard::Text("ok".to_owned()))
    );
    assert!(inv_gui_02_html_script_stripped(b"<script>x</script>ok"));
    assert!(!inv_gui_02_html_script_stripped(b"<b>x</b>ok"));
}

#[test]
fn ver_surf_67_detail_names_only_asserted_error_codes() {
    let result = gate_ver_surf_67_web_csp_isolation();
    assert!(result.passed, "{}", result.detail);
    assert!(!result.detail.contains("E01..E05"), "{}", result.detail);
    assert!(result.detail.contains("E05"), "{}", result.detail);
}
