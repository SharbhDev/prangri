use super::scrub_k_inv_12;

#[test]
fn scrubs_case_insensitive_secrets_and_utf8_in_linear_time() {
    let sample = "caf\u{00e9} BEARER tok123, Password=hunter2; API_KEY=xyz sk-abcdef123456 ok";
    let scrubbed = scrub_k_inv_12(sample);
    assert!(!scrubbed.contains("tok123"));
    assert!(!scrubbed.contains("hunter2"));
    assert!(!scrubbed.contains("xyz"));
    assert!(!scrubbed.contains("sk-abcdef123456"));
    assert!(scrubbed.contains("BEARER [REDACTED:secret]"));
    assert!(scrubbed.contains("Password=[REDACTED:secret]"));
    assert!(scrubbed.contains("API_KEY=[REDACTED:secret]"));
    assert!(scrubbed.contains("caf\u{00e9}"));

    let mut large = "a".repeat(65_536);
    large.push_str(" token=secret999 tail");
    let large_scrubbed = scrub_k_inv_12(&large);
    assert!(!large_scrubbed.contains("secret999"));
    assert!(large_scrubbed.ends_with(" token=[REDACTED:secret] tail"));
}

#[test]
fn scrubs_extended_patterns_and_unclosed_pem_to_eof() {
    let extended = concat!(
        r#"{"token":"json_sec_123"} "#,
        "Authorization: Basic dXNlcjpwYXNz\n",
        "gho_12345678 ghs_87654321 glpat-abcdef12 xoxb-99999999 AIzaSyDummyKey ",
        "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.dozjgNryP4J3jVmNHl0w5N_XgL0n3I9PlFUP0THsR8U ",
        "https://alice:s3cr3t@example.com/path ",
        "secret:colonval ",
        "-----BEGIN RSA PRIVATE KEY-----\nMIIE\n-----END RSA PRIVATE KEY----- after"
    );
    let out = scrub_k_inv_12(extended);
    for leak in [
        "json_sec_123",
        "dXNlcjpwYXNz",
        "gho_12345678",
        "ghs_87654321",
        "glpat-abcdef12",
        "xoxb-99999999",
        "AIzaSyDummyKey",
        "eyJhbGciOiJIUzI1NiJ9",
        "s3cr3t",
        "colonval",
        "MIIE",
    ] {
        assert!(!out.contains(leak), "leaked {leak} in: {out}");
    }
    assert!(out.contains(r#""token":"[REDACTED:secret]""#));
    assert!(out.contains("Authorization: [REDACTED:secret]"));
    assert!(out.contains("https://[REDACTED:secret]@example.com/path"));
    assert!(out.ends_with("[REDACTED:secret] after"));

    let unclosed = "before -----BEGIN PRIVATE KEY-----\nUNCLOSED_BODY_DATA_98765";
    let unclosed_out = scrub_k_inv_12(unclosed);
    assert_eq!(unclosed_out, "before [REDACTED:secret]");
}

#[test]
fn scrubs_pem_multibyte_boundary_quoted_kv_spaced_bearer_and_at_in_userinfo() {
    // Multi-byte UTF-8 straddling byte 80 in PEM BEGIN/END lines must not panic.
    let mut pem_begin_utf8 = String::from("-----BEGIN ");
    pem_begin_utf8.push_str(&"a".repeat(68));
    pem_begin_utf8.push('é');
    pem_begin_utf8.push_str("tail");
    assert_eq!(scrub_k_inv_12(&pem_begin_utf8), pem_begin_utf8);

    let mut pem_end_utf8 = String::from("-----BEGIN PRIVATE KEY-----\nSECRET_BODY\n-----END ");
    pem_end_utf8.push_str(&"b".repeat(70));
    pem_end_utf8.push('é');
    pem_end_utf8.push_str("PRIVATE KEY-----");
    let pem_end_out = scrub_k_inv_12(&pem_end_utf8);
    assert!(!pem_end_out.contains("SECRET_BODY"));
    assert_eq!(pem_end_out, "[REDACTED:secret]");

    // Single-quoted, escaped-quote, spaced kv, multi-space/tab Bearer, and '@' in URL pass.
    let tricky = concat!(
        "password='hunter2' ",
        r#"token="abc\"def" "#,
        "api_key = sp_val_1 ",
        "secret= sp_val_2 ",
        "Bearer  multi_space_tok ",
        "Bearer\ttab_tok ",
        "https://alice:p@ss@example.com/v1 ",
        "secret prose stays intact"
    );
    let out = scrub_k_inv_12(tricky);
    for leak in [
        "hunter2",
        "abc",
        "def",
        "sp_val_1",
        "sp_val_2",
        "multi_space_tok",
        "tab_tok",
        "p@ss",
    ] {
        assert!(!out.contains(leak), "leaked {leak} in: {out}");
    }
    assert!(out.contains("password='[REDACTED:secret]'"));
    assert!(out.contains(r#"token="[REDACTED:secret]""#));
    assert!(out.contains("api_key = [REDACTED:secret]"));
    assert!(out.contains("secret= [REDACTED:secret]"));
    assert!(out.contains("Bearer  [REDACTED:secret]"));
    assert!(out.contains("Bearer\t[REDACTED:secret]"));
    assert!(out.contains("https://[REDACTED:secret]@example.com/v1"));
    assert!(out.ends_with("secret prose stays intact"));
}

#[test]
fn ring_reanchors_device_lost_rate_limit_on_clock_regression_and_bounds_startup() {
    use super::{
        DEFAULT_RING_MAX_BYTES, DEVICE_LOST_BURST_LIMIT, DEVICE_LOST_RATE_LIMIT_MS, GpuBackend,
        MAX_TELEMETRY_TEXT_BYTES, RingTelemetrySink, UiTelemetryEvent, UiTelemetrySink,
    };

    let mut sink = RingTelemetrySink::new(DEFAULT_RING_MAX_BYTES);
    let huge_utf8 = "é".repeat(2_000);
    sink.record(UiTelemetryEvent {
        backend: GpuBackend::Metal,
        adapter_name: huge_utf8.clone(),
        is_software_fallback: false,
        device_lost_events: 0,
        web_gpu_fallback_reason: None,
        frame_p99_us: 0,
        untouched_pane_repaints: 0,
        timestamp_ms: 0,
        is_startup: true,
        note: huge_utf8,
        backdrop_cap: None,
        presentation_regime: None,
        graphics_clamp_reason: None,
    });
    let Some(startup) = sink.pinned_startup() else {
        panic!("expected pinned startup event");
    };
    assert!(startup.adapter_name.len() <= MAX_TELEMETRY_TEXT_BYTES);
    assert!(startup.note.len() <= MAX_TELEMETRY_TEXT_BYTES);
    assert_eq!(startup.adapter_name.len() % 2, 0);

    let lost_event = |ts: u64| UiTelemetryEvent {
        backend: GpuBackend::Vulkan,
        adapter_name: "vk".to_owned(),
        is_software_fallback: false,
        device_lost_events: 1,
        web_gpu_fallback_reason: None,
        frame_p99_us: 0,
        untouched_pane_repaints: 0,
        timestamp_ms: ts,
        is_startup: false,
        note: "reset".to_owned(),
        backdrop_cap: None,
        presentation_regime: None,
        graphics_clamp_reason: None,
    };
    for i in 0..DEVICE_LOST_BURST_LIMIT {
        sink.record(lost_event(10_000 + u64::from(i) * 10));
    }
    sink.record(lost_event(10_100));
    assert_eq!(sink.dropped_rate_limited(), 1);

    // Backward clock jump re-anchors the window instead of dropping indefinitely.
    sink.record(lost_event(500));
    assert_eq!(sink.dropped_rate_limited(), 1);
    sink.record(lost_event(600));
    assert_eq!(sink.dropped_rate_limited(), 2);
    sink.record(lost_event(500 + DEVICE_LOST_RATE_LIMIT_MS));
    assert_eq!(sink.dropped_rate_limited(), 2);
}

#[test]
fn ring_bounds_raw_scan_strips_unsafe_ui_chars_and_redacts_split_secrets() {
    use super::{
        DEFAULT_RING_MAX_BYTES, GpuBackend, MAX_TELEMETRY_TEXT_BYTES, RingTelemetrySink,
        UiTelemetryEvent, UiTelemetrySink,
    };
    use crate::sanitize::is_unsafe_ui_char;

    let mut sink = RingTelemetrySink::new(DEFAULT_RING_MAX_BYTES);
    let mut hostile_note =
        "sk-\u{200B}ringsecret999 pass\u{200C}word=ringpass \x1b[31m\u{202E}".to_owned();
    hostile_note.push_str(&"x".repeat(64 * 1024));
    sink.record(UiTelemetryEvent {
        backend: GpuBackend::Metal,
        adapter_name: "Bea\u{202E}rer adap_tok_42".to_owned(),
        is_software_fallback: false,
        device_lost_events: 0,
        web_gpu_fallback_reason: None,
        frame_p99_us: 0,
        untouched_pane_repaints: 0,
        timestamp_ms: 1,
        is_startup: true,
        note: hostile_note,
        backdrop_cap: None,
        presentation_regime: None,
        graphics_clamp_reason: None,
    });
    let Some(startup) = sink.pinned_startup() else {
        panic!("expected pinned startup event");
    };
    assert!(startup.adapter_name.len() <= MAX_TELEMETRY_TEXT_BYTES);
    assert!(startup.note.len() <= MAX_TELEMETRY_TEXT_BYTES);
    assert!(!startup.adapter_name.chars().any(is_unsafe_ui_char));
    assert!(!startup.note.chars().any(is_unsafe_ui_char));
    for leak in ["ringsecret999", "ringpass", "adap_tok_42"] {
        assert!(!startup.adapter_name.contains(leak));
        assert!(!startup.note.contains(leak));
    }
}

#[test]
fn scrubs_lowercase_pem_chained_bearer_and_srx_vendor_prefixes() {
    let sample = concat!(
        "SRX-PQC-SK1:pqc_canary ",
        "SRX-PQC-WRAP1:wrap_canary ",
        "SRX-SECRET:srx_canary ",
        "ASIAIOSFODNN7EXAMPLE ",
        "github_pat_11ABCDEF123456 ",
        "sk_live_stripe999 rk_live_stripe888 ",
        "ghu_user12345 ghr_refresh123 xoxp-slack12345 ",
        "Bearer Bearer chained_bearer_canary ",
        "Bearer -----BeGiN OPENSSH PRIVATE KEY-----\nCHAIN_PEM_CANARY\n-----EnD OPENSSH PRIVATE KEY----- ",
        "Authorization: -----begin private key-----\nAUTH_PEM_CANARY\n-----end private key----- ",
        "-----begin private key-----\nLOWER_PEM_CANARY\n-----end private key----- tail"
    );
    let out = scrub_k_inv_12(sample);
    for leak in [
        "pqc_canary",
        "wrap_canary",
        "srx_canary",
        "ASIAIOSFODNN7EXAMPLE",
        "github_pat_11ABCDEF123456",
        "sk_live_stripe999",
        "rk_live_stripe888",
        "ghu_user12345",
        "ghr_refresh123",
        "xoxp-slack12345",
        "chained_bearer_canary",
        "CHAIN_PEM_CANARY",
        "AUTH_PEM_CANARY",
        "LOWER_PEM_CANARY",
    ] {
        assert!(!out.contains(leak), "leaked {leak} in: {out}");
    }
    assert!(out.ends_with("[REDACTED:secret] tail"));
}

#[test]
fn scrubs_case_insensitive_srx_prefixes_and_pgp_private_key_blocks() {
    let sample = concat!(
        "srx-pqc-sk1:lower_pqc_canary ",
        "Srx-Pqc-Wrap1:mixed_wrap_canary ",
        "srx-secret:lower_srx_canary ",
        "-----BEGIN PGP PRIVATE KEY BLOCK-----\nPGP_SECRET_BODY\n-----END PGP PRIVATE KEY BLOCK----- ok"
    );
    let out = scrub_k_inv_12(sample);
    for leak in [
        "lower_pqc_canary",
        "mixed_wrap_canary",
        "lower_srx_canary",
        "PGP_SECRET_BODY",
    ] {
        assert!(!out.contains(leak), "leaked {leak} in: {out}");
    }
    assert_eq!(
        out,
        "[REDACTED:secret] [REDACTED:secret] [REDACTED:secret] [REDACTED:secret] ok"
    );

    let unclosed_pgp = "pre -----begin pgp private key block-----\nUNCLOSED_PGP_SECRET";
    assert_eq!(scrub_k_inv_12(unclosed_pgp), "pre [REDACTED:secret]");
}
