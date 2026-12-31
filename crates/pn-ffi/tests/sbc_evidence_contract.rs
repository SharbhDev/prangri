//! Contract tests for the `pn-measured-evidence/1` emitter in `pn_ffi::sbc_evidence`.
//!
//! Every value in this file is a test input. No value comes from a device, and no test
//! writes into `.srx/evidence/`.

use pn_ffi::sbc_evidence::{
    G13Results, G14Results, HostInfo, ProcSample, SCHEMA, clean_device_tree_model, cpu_millipct,
    evidence_record, format_utc, host_model, is_full_commit_id, parse_meminfo_total_bytes,
    parse_os_release_pretty_name, parse_stat_cpu_ticks, parse_status, record_tag,
};

const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

fn pi_host() -> HostInfo {
    HostInfo {
        model: "Raspberry Pi Zero 2 W Rev 1.0".to_owned(),
        mem_total_bytes: 436_207_616,
        os_name: "Raspberry Pi OS Lite (64-bit)".to_owned(),
        kernel: "6.6.51+rpt-rpi-v8".to_owned(),
    }
}

fn g14_ok() -> G14Results {
    G14Results {
        idle_secs: 60,
        idle_rss_bytes: 20_971_520,
        dormant_cpu_millipct: 0,
        idle_voluntary_ctxt_switches: 0,
        flood_hz: 30,
        flood_secs: 10,
        flood_cpu_millipct: 3_100,
    }
}

fn g13_ok() -> G13Results {
    G13Results {
        kms_device: "/dev/dri/card0".to_owned(),
        kms_has_c8: true,
        kms_has_gamma_lut: true,
        c8_flip_complete_events: 1_000,
        c8_missed_vblanks: 0,
        c8_busy_write_rejects: 0,
        rgb565_flip_complete_events: 1_000,
        rgb565_missed_vblanks: 0,
        rgb565_busy_write_rejects: 0,
        post_lut_states_checked: 48,
        post_lut_passed: true,
    }
}

#[test]
fn proc_status_parser_reads_rss_and_voluntary_switches() {
    let status = "Name:\tsrx-sbc-kms\nVmRSS:\t   20480 kB\nvoluntary_ctxt_switches:\t17\nnonvoluntary_ctxt_switches:\t3\n";
    assert_eq!(
        parse_status(status),
        Some((20_480 * 1024, 17)),
        "VmRSS in bytes and voluntary switches"
    );
    // A task status file has no VmRSS line for threads in some kernels: rss is 0.
    assert_eq!(parse_status("voluntary_ctxt_switches:\t4\n"), Some((0, 4)));
    assert_eq!(
        parse_status("VmRSS:\t12 kB\n"),
        None,
        "switch count is required"
    );
    assert_eq!(parse_status("voluntary_ctxt_switches:\tx\n"), None);
}

#[test]
fn proc_stat_parser_sums_utime_and_stime_past_a_hostile_comm() {
    // comm holds spaces and a ')' so the parser must split at the last ')'.
    let stat = "4242 (srx ) x) S 1 4242 4242 0 -1 4194560 100 0 0 0 7 5 0 0 20 0 1 0 900 1000 200";
    assert_eq!(parse_stat_cpu_ticks(stat), Some(12));
    assert_eq!(parse_stat_cpu_ticks("4242 (srx) S 1"), None);
    assert_eq!(parse_stat_cpu_ticks("no paren"), None);
}

#[test]
fn cpu_millipct_rounds_up_and_rejects_zero_windows() {
    // 1 tick at 100 Hz over 60 s = 1/6000 = 0.0167 % = 16.7 millipct, rounded up.
    assert_eq!(cpu_millipct(1, 100, 60_000), Some(17));
    assert_eq!(cpu_millipct(0, 100, 60_000), Some(0));
    // 30 ticks over 10 s at 100 Hz = 3 %.
    assert_eq!(cpu_millipct(30, 100, 10_000), Some(3_000));
    assert_eq!(cpu_millipct(1, 0, 1_000), None);
    assert_eq!(cpu_millipct(1, 100, 0), None);
}

#[test]
fn proc_sample_delta_sums_threads_and_saturates() {
    let a = ProcSample {
        rss_bytes: 1024,
        cpu_ticks: 10,
        voluntary_ctxt_switches: 5,
    };
    let b = ProcSample {
        rss_bytes: 2048,
        cpu_ticks: 13,
        voluntary_ctxt_switches: 5,
    };
    assert_eq!(b.cpu_ticks_since(&a), 3);
    assert_eq!(b.voluntary_switches_since(&a), 0);
    assert_eq!(a.cpu_ticks_since(&b), 0, "a counter reset saturates at 0");
}

#[test]
fn host_parsers_read_meminfo_os_release_and_model() {
    assert_eq!(
        parse_meminfo_total_bytes("MemTotal:         425984 kB\nMemFree: 1 kB\n"),
        Some(425_984 * 1024)
    );
    assert_eq!(parse_meminfo_total_bytes("MemFree: 1 kB\n"), None);
    assert_eq!(
        parse_os_release_pretty_name("ID=debian\nPRETTY_NAME=\"Debian GNU/Linux 12 (bookworm)\"\n"),
        Some("Debian GNU/Linux 12 (bookworm)".to_owned())
    );
    assert_eq!(parse_os_release_pretty_name("PRETTY_NAME=\"\"\n"), None);
    assert_eq!(
        clean_device_tree_model(b"Raspberry Pi Zero 2 W Rev 1.0\0"),
        Some("Raspberry Pi Zero 2 W Rev 1.0".to_owned())
    );
    assert_eq!(clean_device_tree_model(b"\0\0"), None);
}

#[test]
fn host_model_falls_back_to_dmi_and_never_becomes_measured() {
    let files = |table: &'static [(&'static str, &'static str)]| {
        move |path: &str| {
            table
                .iter()
                .find(|(p, _)| *p == path)
                .map(|(_, text)| text.as_bytes().to_vec())
        }
    };
    assert_eq!(
        host_model(files(&[
            ("/proc/device-tree/model", "Raspberry Pi Zero 2 W Rev 1.0\0"),
            ("/sys/class/dmi/id/product_name", "Other\n"),
        ])),
        Some("Raspberry Pi Zero 2 W Rev 1.0".to_owned()),
        "the device tree wins"
    );
    assert_eq!(
        host_model(files(&[
            ("/sys/class/dmi/id/sys_vendor", "Microsoft Corporation\n"),
            ("/sys/class/dmi/id/product_name", "Virtual Machine\n"),
        ])),
        Some("DMI: Microsoft Corporation Virtual Machine".to_owned()),
        "a PC or cloud host has no device tree"
    );
    // DMI strings are free text; they must not be able to claim the Pi.
    let Some(spoof) = host_model(files(&[(
        "/sys/class/dmi/id/product_name",
        "Raspberry Pi Zero 2 W",
    )])) else {
        panic!("product name alone is enough");
    };
    let host = HostInfo {
        model: spoof,
        ..pi_host()
    };
    assert_eq!(record_tag(&host), "Target");
    assert_eq!(host_model(files(&[])), None);
}

#[test]
fn utc_formatter_and_commit_validator() {
    assert_eq!(format_utc(0), "1970-01-01T00:00:00Z");
    assert_eq!(format_utc(1_798_761_600), "2027-01-01T00:00:00Z");
    assert_eq!(format_utc(951_825_599), "2000-02-29T11:59:59Z");
    assert!(is_full_commit_id(COMMIT));
    assert!(!is_full_commit_id(&COMMIT.to_uppercase()));
    assert!(!is_full_commit_id(&COMMIT[..39]));
    assert!(!is_full_commit_id(
        "g123456789abcdef0123456789abcdef01234567"
    ));
}

#[test]
fn only_a_pi_zero_2_w_gets_the_measured_tag() {
    assert_eq!(record_tag(&pi_host()), "Measured");
    for model in [
        "Raspberry Pi 4 Model B Rev 1.4",
        "",
        "QEMU Raspberry Pi Zero 2 W",
    ] {
        let host = HostInfo {
            model: model.to_owned(),
            ..pi_host()
        };
        assert_eq!(record_tag(&host), "Target", "model {model:?}");
    }
}

#[test]
fn g14_record_has_exactly_the_spec_fields() {
    let json = evidence_record(
        "G14-HW-PI-ZERO",
        1_798_761_600,
        &pi_host(),
        COMMIT,
        "srx-sbc-kms --run --input /dev/input/event3",
        &g14_ok().to_json(),
    );
    assert_eq!(
        json,
        format!(
            "{{\"schema\":\"{SCHEMA}\",\"gate_id\":\"G14-HW-PI-ZERO\",\"tag\":\"Measured\",\
             \"captured_utc\":\"2027-01-01T00:00:00Z\",\
             \"hardware\":{{\"model\":\"Raspberry Pi Zero 2 W Rev 1.0\",\"mem_total_bytes\":436207616}},\
             \"os\":{{\"name\":\"Raspberry Pi OS Lite (64-bit)\",\"kernel\":\"6.6.51+rpt-rpi-v8\"}},\
             \"commit\":\"{COMMIT}\",\"command\":\"srx-sbc-kms --run --input /dev/input/event3\",\
             \"results\":{{\"passed\":true,\"idle_secs\":60,\"idle_rss_bytes\":20971520,\
             \"dormant_cpu_millipct\":0,\"idle_voluntary_ctxt_switches\":0,\"flood_source\":\"uinput\",\
             \"flood_hz\":30,\"flood_secs\":10,\"flood_cpu_millipct\":3100}}}}"
        )
    );
}

#[test]
fn g14_verdict_follows_the_spec_limits() {
    assert!(g14_ok().passed());
    let fails = [
        G14Results {
            idle_secs: 59,
            ..g14_ok()
        },
        G14Results {
            idle_rss_bytes: 0,
            ..g14_ok()
        },
        G14Results {
            idle_rss_bytes: 32 * 1024 * 1024 + 1024,
            ..g14_ok()
        },
        G14Results {
            idle_rss_bytes: 1000,
            ..g14_ok()
        },
        G14Results {
            dormant_cpu_millipct: 501,
            ..g14_ok()
        },
        G14Results {
            idle_voluntary_ctxt_switches: 1,
            ..g14_ok()
        },
        G14Results {
            flood_hz: 29,
            ..g14_ok()
        },
        G14Results {
            flood_secs: 9,
            ..g14_ok()
        },
        G14Results {
            flood_cpu_millipct: 5_001,
            ..g14_ok()
        },
    ];
    for (idx, r) in fails.iter().enumerate() {
        assert!(!r.passed(), "case {idx} must fail");
        assert!(r.to_json().starts_with("{\"passed\":false,"));
    }
}

#[test]
fn g13_results_follow_the_spec_fields_and_limits() {
    assert_eq!(
        g13_ok().to_json(),
        "{\"passed\":true,\"kms_device\":\"/dev/dri/card0\",\"kms_has_c8\":true,\
         \"kms_has_gamma_lut\":true,\"c8_flip_complete_events\":1000,\"c8_missed_vblanks\":0,\
         \"c8_busy_write_rejects\":0,\"rgb565_flip_complete_events\":1000,\
         \"rgb565_missed_vblanks\":0,\"rgb565_busy_write_rejects\":0,\
         \"post_lut_states_checked\":48,\"post_lut_passed\":true}"
    );
    // No C8 scanout: the C8 flip count must be 0.
    let fallback = G13Results {
        kms_has_c8: false,
        c8_flip_complete_events: 0,
        ..g13_ok()
    };
    assert!(fallback.passed());
    let fails = [
        G13Results {
            kms_device: "/dev/fb0".to_owned(),
            ..g13_ok()
        },
        G13Results {
            kms_device: "/dev/dri/card".to_owned(),
            ..g13_ok()
        },
        G13Results {
            kms_device: "/dev/dri/cardfoo".to_owned(),
            ..g13_ok()
        },
        G13Results {
            kms_device: "/dev/dri/card0/../evil".to_owned(),
            ..g13_ok()
        },
        G13Results {
            kms_device: "/dev/dri/card12345".to_owned(),
            ..g13_ok()
        },
        G13Results {
            c8_flip_complete_events: 999,
            ..g13_ok()
        },
        G13Results {
            c8_flip_complete_events: 1_000,
            ..fallback.clone()
        },
        G13Results {
            rgb565_flip_complete_events: 999,
            ..g13_ok()
        },
        G13Results {
            c8_missed_vblanks: 1,
            ..g13_ok()
        },
        G13Results {
            rgb565_missed_vblanks: 1,
            ..g13_ok()
        },
        G13Results {
            c8_busy_write_rejects: 1,
            ..g13_ok()
        },
        G13Results {
            rgb565_busy_write_rejects: 1,
            ..g13_ok()
        },
        G13Results {
            post_lut_states_checked: 47,
            ..g13_ok()
        },
        G13Results {
            post_lut_passed: false,
            ..g13_ok()
        },
    ];
    for (idx, r) in fails.iter().enumerate() {
        assert!(!r.passed(), "case {idx} must fail");
    }
}

#[test]
fn record_strings_drop_control_characters_and_escape_quotes() {
    let host = HostInfo {
        os_name: "Pi \"OS\"\u{7}\n".to_owned(),
        ..pi_host()
    };
    let json = evidence_record("G13-HW-KMS-SOAK", 0, &host, COMMIT, "a\\b", "{}");
    assert!(json.contains("\"name\":\"Pi \\\"OS\\\"\""));
    assert!(json.contains("\"command\":\"a\\\\b\""));
    assert!(!json.chars().any(char::is_control));
}

#[test]
fn proc_sample_sums_voluntary_switches_over_every_task() {
    let status = "VmRSS:\t20480 kB\nvoluntary_ctxt_switches:\t9\n";
    let stat = "77 (srx-sbc-kms) S 1 77 77 0 -1 0 0 0 0 0 40 2 0 0 20 0 2 0 9 1 1";
    let tasks = [
        "voluntary_ctxt_switches:\t9\n".to_owned(),
        "voluntary_ctxt_switches:\t4\n".to_owned(),
    ];
    assert_eq!(
        ProcSample::from_texts(status, stat, &tasks),
        Some(ProcSample {
            rss_bytes: 20_480 * 1024,
            cpu_ticks: 42,
            voluntary_ctxt_switches: 13,
        })
    );
    assert_eq!(
        ProcSample::from_texts(status, stat, &[]),
        None,
        "no task files"
    );
    let bad = ["voluntary_ctxt_switches:\tx\n".to_owned()];
    assert_eq!(ProcSample::from_texts(status, stat, &bad), None);
    assert_eq!(
        ProcSample::from_texts("", stat, &tasks),
        None,
        "rss is required"
    );
}

#[test]
fn post_lut_audit_checks_48_states_from_the_scanout_colors() {
    use pn_ffi::sbc_evidence::{post_lut_audit, software_lut};
    use pn_sbc::SbcFormat;

    for format in [SbcFormat::C8, SbcFormat::Rgb565] {
        let Ok((states, passed)) = post_lut_audit(|theme| Ok(software_lut(theme, format))) else {
            panic!("audit {format:?}");
        };
        assert_eq!(states, 48);
        assert!(passed, "{format:?} themes pass after the LUT");
    }
    // A LUT that maps every slot to black fails the contrast check.
    assert_eq!(
        post_lut_audit(|_| Ok(vec![[0, 0, 0]; 256])),
        Ok((48, false))
    );
    // A short LUT fails closed.
    assert_eq!(post_lut_audit(|_| Ok(vec![[0, 0, 0]; 4])), Ok((48, false)));
    assert!(post_lut_audit(|_| Err("readback failed".to_owned())).is_err());
}

#[test]
fn json_text_strips_pn_assure_03_invisibles_and_bounds_without_splitting_escapes() {
    use pn_ffi::sbc_evidence::{MAX_EVIDENCE_JSON_TEXT_BYTES, is_unsafe_evidence_char, json_text};

    let invis = "a\u{202E}b\u{200B}c\u{0600}d\u{1BCA0}e\u{1D173}f\u{E0041}g";
    let cleaned = json_text(invis);
    assert_eq!(cleaned, "abcdefg");
    assert!(!cleaned.chars().any(is_unsafe_evidence_char));

    let huge = "x".repeat(16 * 1024);
    assert_eq!(json_text(&huge).len(), MAX_EVIDENCE_JSON_TEXT_BYTES);

    let edge_quote = format!("{}\"", "a".repeat(MAX_EVIDENCE_JSON_TEXT_BYTES - 1));
    assert_eq!(
        json_text(&edge_quote),
        "a".repeat(MAX_EVIDENCE_JSON_TEXT_BYTES - 1)
    );
}
