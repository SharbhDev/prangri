use super::*;

#[test]
fn psi_parser_requires_exact_avg10_token_and_fractional_digits() {
    assert_eq!(
        parse_linux_psi_some_avg10_bps("some fakeavg10=99.00\n"),
        None
    );
    assert_eq!(
        parse_linux_psi_some_avg10_bps("some fakeavg10=99.00 avg10=12.50\n"),
        Some(1_250)
    );
    assert_eq!(parse_linux_psi_some_avg10_bps("some avg10=12.\n"), None);
    assert_eq!(
        parse_linux_psi_some_avg10_bps("some avg10=12.34\n"),
        Some(1_234)
    );

    let mut huge = " ".repeat(MAX_PROBE_READ_BYTES);
    huge.push_str("some avg10=50.00\n");
    assert_eq!(parse_linux_psi_some_avg10_bps(&huge), None);
}

#[test]
fn macos_pmset_parsers_reject_ambiguous_power_and_out_of_range_thermal() {
    assert_eq!(parse_macos_pmset_power("AC Power and Battery Power"), None);
    assert_eq!(
        parse_macos_pmset_power("Now drawing from 'AC Power'"),
        Some(true)
    );
    assert_eq!(
        parse_macos_pmset_power("Now drawing from 'Battery Power'"),
        Some(false)
    );
    assert_eq!(parse_macos_pmset_thermal("CPU_Speed_Limit = 101"), None);
    assert_eq!(parse_macos_pmset_thermal("CPU_Speed_Limit = 999"), None);
    assert_eq!(parse_macos_pmset_thermal("CPU_Speed_Limit = 100"), Some(0));
    assert_eq!(parse_macos_pmset_thermal("CPU_Speed_Limit = 0"), Some(3));
}

#[test]
fn linux_sysfs_and_macos_ioreg_vram_parsers_handle_discrete_and_unified() {
    assert_eq!(parse_linux_sysfs_u64("12884901888\n"), Some(12_884_901_888));
    assert_eq!(parse_linux_sysfs_u64(""), None);
    assert_eq!(parse_linux_sysfs_u64("-1"), None);
    assert_eq!(parse_linux_sysfs_u64("123abc"), None);

    // Discrete GPU sample
    let discrete = r#"  |   "PerformanceStatistics" = {"vramFreeBytes"=4294967296,"vramUsedBytes"=12884901888}"#;
    assert_eq!(
        parse_macos_ioreg_vram(discrete, None),
        Some((17_179_869_184, 12_884_901_888))
    );

    // Apple Silicon unified sample must ignore "In use system memory (driver)"=0
    let unified = r#"  |   "PerformanceStatistics" = {"In use system memory (driver)"=0,"Alloc system memory"=8935047168,"In use system memory"=6200344576}"#;
    assert_eq!(
        parse_macos_ioreg_vram(unified, Some(38_654_705_664)),
        Some((28_991_029_248, 6_200_344_576))
    );
    assert_eq!(parse_macos_ioreg_vram(unified, None), None);
    assert_eq!(parse_macos_ioreg_vram("unrelated line", Some(16_000)), None);

    let gib = 1_024 * 1_024 * 1_024u64;
    let elev = build_os_fidelity_probe_report(
        &OsFidelityProbeInput {
            vram_budget_bytes: Some(10 * gib),
            vram_usage_bytes: Some(8 * gib),
            ..OsFidelityProbeInput::default()
        },
        "vram-elevated",
    );
    assert_eq!(elev.vram_health, OsProbeHealth::Live);
    assert_eq!(elev.vram_pressure_level, 1);
    assert_eq!(elev.vram.has_budget, 1);
    assert_eq!(elev.vram.has_usage, 1);
    assert!(elev.to_json().contains("\"vram_pressure_level\":1"));
    assert!(elev.to_json().contains("\"vram_health\":\"live\""));

    let crit = build_os_fidelity_probe_report(
        &OsFidelityProbeInput {
            vram_budget_bytes: Some(10 * gib),
            vram_usage_bytes: Some(9 * gib),
            ..OsFidelityProbeInput::default()
        },
        "vram-critical",
    );
    assert_eq!(crit.vram_health, OsProbeHealth::Live);
    assert_eq!(crit.vram_pressure_level, 2);
    assert!(crit.to_json().contains("\"vram_pressure_level\":2"));

    let missing = build_os_fidelity_probe_report(&OsFidelityProbeInput::default(), "vram-none");
    assert_eq!(missing.vram_health, OsProbeHealth::Unsupported);
    assert_eq!(missing.vram_pressure_level, 0);
    assert_eq!(missing.vram.has_budget, 0);
    assert_eq!(missing.vram.has_usage, 0);
}

#[test]
fn push_json_escaped_escapes_controls_and_strips_bidi_invisibles() {
    let mut out = String::new();
    push_json_escaped(
        &mut out,
        "ok\0\x1b\x7f\u{009b}\u{202E}\u{200B}\u{0600}\u{1BCA0}\u{E0041}end",
    );
    assert_eq!(out, "ok\\u0000\\u001b\\u007f\\u009bend");
}
