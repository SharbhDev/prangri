//! Unit tests for the `SRX_CORE_BACKEND` rollback switch and soak JSON contract.

#![deny(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use pn_ffi::rollback::{
    ENV_CORE_BACKEND, ENV_GUI_BACKEND, GuiBackend, RollbackSoakSummary, RuntimeBackend,
};

#[test]
fn runtime_backend_parses_aliases_and_fails_closed() {
    assert_eq!(
        RuntimeBackend::parse("rust"),
        Ok(RuntimeBackend::RustOracle)
    );
    assert_eq!(
        RuntimeBackend::parse(" ORACLE "),
        Ok(RuntimeBackend::RustOracle)
    );
    assert_eq!(
        RuntimeBackend::parse("shulni"),
        Ok(RuntimeBackend::ShulniWave3)
    );
    assert_eq!(
        RuntimeBackend::parse("Wave3"),
        Ok(RuntimeBackend::ShulniWave3)
    );
    assert_eq!(
        RuntimeBackend::parse("dual"),
        Ok(RuntimeBackend::DualVerify)
    );
    assert_eq!(
        RuntimeBackend::parse("dual-verify"),
        Ok(RuntimeBackend::DualVerify)
    );

    assert_eq!(RuntimeBackend::RustOracle.as_str(), "rust");
    assert_eq!(RuntimeBackend::ShulniWave3.as_str(), "shulni");
    assert_eq!(RuntimeBackend::DualVerify.as_str(), "dual");

    assert_eq!(ENV_CORE_BACKEND, "SRX_CORE_BACKEND");
    assert!(RuntimeBackend::parse("").is_err());
    assert!(RuntimeBackend::parse("   ").is_err());
    let err = RuntimeBackend::parse("unknown");
    assert!(matches!(err, Err(e) if e.to_string().contains("SRX_CORE_BACKEND")));
    assert!(RuntimeBackend::parse("gpui").is_err());
}

#[test]
fn gui_backend_parses_aliases_and_sanitizes_errors() {
    assert_eq!(ENV_GUI_BACKEND, "SRX_GUI_BACKEND");
    assert_eq!(GuiBackend::parse("gpui"), Ok(GuiBackend::Gpui));
    assert_eq!(GuiBackend::parse(" SRX-SBC "), Ok(GuiBackend::SrxSbc));
    assert_eq!(GuiBackend::parse("sbc"), Ok(GuiBackend::SrxSbc));
    assert_eq!(GuiBackend::parse("prangri"), Ok(GuiBackend::Prangri));
    assert_eq!(GuiBackend::parse("PN"), Ok(GuiBackend::Prangri));

    assert_eq!(GuiBackend::Gpui.as_str(), "gpui");
    assert_eq!(GuiBackend::SrxSbc.as_str(), "srx-sbc");
    assert_eq!(GuiBackend::Prangri.as_str(), "prangri");

    assert!(GuiBackend::parse("").is_err());
    let err = GuiBackend::parse("bad\x1b[31m\u{202E}val");
    match err {
        Err(msg) => {
            let text = msg.to_string();
            assert!(text.contains("SRX_GUI_BACKEND"));
            assert!(!text.contains('\x1b'));
            assert!(!text.contains('\u{202E}'));
            assert!(text.contains("'badval'"), "got {text:?}");
            assert!(!text.contains("[31m"), "leaked CSI in {text:?}");
        }
        Ok(val) => panic!("expected error, got {val:?}"),
    }
}

#[test]
fn rollback_soak_summary_emits_expected_json_fields() {
    let summary = RollbackSoakSummary {
        backend: RuntimeBackend::DualVerify,
        iterations: 500,
        seam_ops: 6500,
        core_ops: 9000,
        layout_ops: 7500,
        widget_ops: 11500,
        render_ops: 5500,
        platform_ops: 4500,
        diff_ops: 3500,
        web_ops: 6000,
        sbc_ops: 2500,
        shell_ops: 5500,
        mismatches: 0,
        p99_us: 42,
        budget_us: 8_333,
        passed: true,
    };
    let json = summary.to_json();
    assert!(json.contains("\"backend\":\"dual\""));
    assert!(json.contains("\"iterations\":500"));
    assert!(json.contains("\"seam_ops\":6500"));
    assert!(json.contains("\"core_ops\":9000"));
    assert!(json.contains("\"layout_ops\":7500"));
    assert!(json.contains("\"widget_ops\":11500"));
    assert!(json.contains("\"render_ops\":5500"));
    assert!(json.contains("\"platform_ops\":4500"));
    assert!(json.contains("\"diff_ops\":3500"));
    assert!(json.contains("\"web_ops\":6000"));
    assert!(json.contains("\"sbc_ops\":2500"));
    assert!(json.contains("\"shell_ops\":5500"));
    assert!(json.contains("\"mismatches\":0"));
    assert!(json.contains("\"p99_us\":42"));
    assert!(json.contains("\"budget_us\":8333"));
    assert!(json.contains("\"passed\":true"));
}
