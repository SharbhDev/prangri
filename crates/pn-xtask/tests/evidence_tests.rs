//! Contract tests for `Measured` evidence records and hardware gate promotion.
//!
//! Every record in this file is a SYNTHETIC test fixture. No value here comes from a device.
//! The fixtures use commit `aaaa...`, which only the fake lookup accepts, and they are
//! written only into temporary directories.

use pn_xtask::{evidence, gates};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const G14: &str = "G14-HW-PI-ZERO";
const G13: &str = "G13-HW-KMS-SOAK";
const SYNTHETIC_COMMIT: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
/// `2027-01-01T00:00:00Z`.
const NOW: u64 = 1_798_761_600;
/// `2026-01-01T00:00:00Z`.
const COMMIT_TIME: u64 = 1_767_225_600;

fn synthetic_commit_lookup(sha: &str) -> Result<u64, String> {
    if sha == SYNTHETIC_COMMIT {
        Ok(COMMIT_TIME)
    } else {
        Err(format!("commit {sha} not found"))
    }
}

fn synthetic_record(gate: &str, commit: &str, command: &str, results: &str) -> String {
    format!(
        r#"{{
  "schema": "pn-measured-evidence/1",
  "gate_id": "{gate}",
  "tag": "Measured",
  "captured_utc": "2026-06-01T12:00:00Z",
  "hardware": {{"model": "Raspberry Pi Zero 2 W Rev 1.0", "mem_total_bytes": 436207616}},
  "os": {{"name": "Raspberry Pi OS Lite (64-bit)", "kernel": "6.6.51+rpt-rpi-v8"}},
  "commit": "{commit}",
  "command": "{command}",
  "results": {results}
}}
"#
    )
}

const G14_RESULTS: &str = r#"{"passed": true, "idle_secs": 60, "idle_rss_bytes": 20971520, "dormant_cpu_millipct": 0, "idle_voluntary_ctxt_switches": 0, "flood_source": "uinput", "flood_hz": 30, "flood_secs": 10, "flood_cpu_millipct": 3100}"#;

const G13_RESULTS: &str = r#"{"passed": true, "kms_device": "/dev/dri/card0", "kms_has_c8": true, "kms_has_gamma_lut": true, "c8_flip_complete_events": 1000, "c8_missed_vblanks": 0, "c8_busy_write_rejects": 0, "rgb565_flip_complete_events": 1000, "rgb565_missed_vblanks": 0, "rgb565_busy_write_rejects": 0, "post_lut_states_checked": 48, "post_lut_passed": true}"#;

fn synthetic_g14(commit: &str) -> String {
    synthetic_record(G14, commit, "srx-sbc-kms run", G14_RESULTS)
}

fn synthetic_g13(commit: &str) -> String {
    synthetic_record(
        G13,
        commit,
        "srx-sbc-kms --frames 1000 --width 1280 --height 720",
        G13_RESULTS,
    )
}

fn validate(gate: &str, raw: &str) -> Result<(), String> {
    evidence::validate_record(gate, raw, NOW, &synthetic_commit_lookup)
}

/// Applies one textual mutation and requires a rejection that names `expected`.
fn assert_rejected(gate: &str, base: &str, needle: &str, replacement: &str, expected: &str) {
    assert!(base.contains(needle), "fixture lacks needle {needle}");
    let mutated = base.replacen(needle, replacement, 1);
    match validate(gate, &mutated) {
        Ok(()) => panic!("accepted {needle} -> {replacement}"),
        Err(e) => assert!(
            e.contains(expected),
            "{needle} -> {replacement}: expected '{expected}' in:\n{e}"
        ),
    }
}

fn repo_root() -> Result<PathBuf, String> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .ok_or_else(|| "missing repo root".to_owned())
}

fn temp_dir(tag: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    std::env::temp_dir().join(format!(
        "pn-evidence-{tag}-{}-{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ))
}

#[test]
fn accepts_complete_synthetic_records() {
    assert_eq!(validate(G14, &synthetic_g14(SYNTHETIC_COMMIT)), Ok(()));
    assert_eq!(validate(G13, &synthetic_g13(SYNTHETIC_COMMIT)), Ok(()));
}

#[test]
fn accepts_rgb565_fallback_only_when_no_c8_flip_is_claimed() {
    let no_c8 = synthetic_g13(SYNTHETIC_COMMIT)
        .replace("\"kms_has_c8\": true", "\"kms_has_c8\": false")
        .replace(
            "\"c8_flip_complete_events\": 1000",
            "\"c8_flip_complete_events\": 0",
        );
    assert_eq!(validate(G13, &no_c8), Ok(()));
    assert_rejected(
        G13,
        &no_c8,
        "\"c8_flip_complete_events\": 0",
        "\"c8_flip_complete_events\": 1000",
        "c8_flip_complete_events",
    );
}

#[test]
fn synthetic_fixtures_cannot_become_evidence_in_the_real_repository() -> TestResult {
    let root = repo_root()?;
    let lookup = |sha: &str| evidence::git_commit_time(&root, sha);
    for (gate, raw) in [
        (G14, synthetic_g14(SYNTHETIC_COMMIT)),
        (G13, synthetic_g13(SYNTHETIC_COMMIT)),
    ] {
        let err = evidence::validate_record(gate, &raw, NOW, &lookup)
            .err()
            .ok_or("synthetic fixture passed the real commit lookup")?;
        assert!(err.contains("commit"), "{err}");
    }
    assert!(evidence::git_commit_time(&root, "HEAD").is_err());
    let head = git(&root, &["rev-parse", "HEAD"])?;
    assert!(evidence::git_commit_time(&root, &head)? > 0);
    Ok(())
}

#[test]
fn rejects_every_missing_required_field() {
    let cases = [
        (G14, synthetic_g14(SYNTHETIC_COMMIT)),
        (G13, synthetic_g13(SYNTHETIC_COMMIT)),
    ];
    let fields = [
        "schema",
        "gate_id",
        "tag",
        "captured_utc",
        "model",
        "mem_total_bytes",
        "name",
        "kernel",
        "commit",
        "command",
        "passed",
    ];
    let g14_fields = [
        "idle_secs",
        "idle_rss_bytes",
        "dormant_cpu_millipct",
        "idle_voluntary_ctxt_switches",
        "flood_source",
        "flood_hz",
        "flood_secs",
        "flood_cpu_millipct",
    ];
    let g13_fields = [
        "kms_device",
        "kms_has_c8",
        "kms_has_gamma_lut",
        "c8_flip_complete_events",
        "c8_missed_vblanks",
        "c8_busy_write_rejects",
        "rgb565_flip_complete_events",
        "rgb565_missed_vblanks",
        "rgb565_busy_write_rejects",
        "post_lut_states_checked",
        "post_lut_passed",
    ];
    for (gate, base) in &cases {
        let own: &[&str] = if *gate == G14 {
            &g14_fields
        } else {
            &g13_fields
        };
        for field in fields.iter().chain(own) {
            let needle = format!("\"{field}\":");
            assert_rejected(gate, base, &needle, &format!("\"{field}_gone\":"), field);
        }
    }
}

#[test]
fn rejects_fabricated_or_inconsistent_provenance() {
    let base = synthetic_g14(SYNTHETIC_COMMIT);
    for (needle, replacement, expected) in [
        ("evidence/1", "evidence/2", "schema"),
        (G14, G13, "gate_id"),
        ("\"Measured\"", "\"Target\"", "tag"),
        ("2026-06-01T12:00:00Z", "2026-06-01", "captured_utc"),
        (
            "2026-06-01T12:00:00Z",
            "2026-02-30T12:00:00Z",
            "captured_utc",
        ),
        ("2026-06-01T12:00:00Z", "2099-01-01T00:00:00Z", "future"),
        ("2026-06-01T12:00:00Z", "2025-01-01T00:00:00Z", "older"),
        ("Zero 2 W Rev 1.0", "4 Model B", "model"),
        ("436207616", "8589934592", "mem_total_bytes"),
        ("436207616", "436207617", "mem_total_bytes"),
        ("6.6.51+rpt-rpi-v8", "linux", "kernel"),
        ("6.6.51+rpt-rpi-v8", "0.0.0", "kernel"),
        ("Raspberry Pi OS Lite (64-bit)", "", "name"),
        ("Raspberry Pi OS Lite (64-bit)", "TBD", "placeholder"),
        (
            "Raspberry Pi OS Lite (64-bit)",
            "Debian on QEMU",
            "placeholder",
        ),
        ("Raspberry Pi OS Lite (64-bit)", "synthetic", "placeholder"),
        ("srx-sbc-kms run", "srx-sbc-kms run <args>", "placeholder"),
        (
            "srx-sbc-kms run",
            "pn-sbc-g14-bench --frames 300",
            "command",
        ),
        (SYNTHETIC_COMMIT, "aaaaaaa", "commit"),
        (
            SYNTHETIC_COMMIT,
            "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            "commit",
        ),
        ("\"schema\"", "\"note\": \"x\", \"schema\"", "unknown"),
        (
            "\"passed\": true",
            "\"passed\": true, \"mode\": \"headless-sbc-g14\"",
            "placeholder",
        ),
        (
            "\"passed\": true",
            "\"passed\": true, \"physical_pi_zero_2w\": \"pending\"",
            "physical_pi_zero_2w",
        ),
        (
            "\"passed\": true",
            "\"passed\": true, \"hardware_model\": \"Raspberry Pi 5\"",
            "hardware_model",
        ),
        (
            "\"passed\": true",
            "\"passed\": true, \"mem_total_bytes\": 1024",
            "mem_total_bytes",
        ),
    ] {
        assert_rejected(G14, &base, needle, replacement, expected);
    }
}

#[test]
fn rejects_g14_results_outside_thresholds() {
    let base = synthetic_g14(SYNTHETIC_COMMIT);
    // `ADR-0002` Targets are inclusive.
    let at_target = base
        .replace(
            "\"dormant_cpu_millipct\": 0",
            "\"dormant_cpu_millipct\": 500",
        )
        .replace("20971520", "33554432")
        .replace("3100", "5000");
    assert_eq!(validate(G14, &at_target), Ok(()));
    for (needle, replacement, expected) in [
        ("\"passed\": true", "\"passed\": false", "passed"),
        ("\"idle_secs\": 60", "\"idle_secs\": 59", "idle_secs"),
        ("20971520", "0", "idle_rss_bytes"),
        ("20971520", "33555456", "idle_rss_bytes"),
        ("20971520", "20971521", "idle_rss_bytes"),
        (
            "\"dormant_cpu_millipct\": 0",
            "\"dormant_cpu_millipct\": 501",
            "dormant_cpu_millipct",
        ),
        (
            "\"idle_voluntary_ctxt_switches\": 0",
            "\"idle_voluntary_ctxt_switches\": 1",
            "idle_voluntary_ctxt_switches",
        ),
        (
            "\"passed\": true",
            "\"passed\": true, \"idle_timers\": 1",
            "idle_timers",
        ),
        ("\"uinput\"", "\"in-process\"", "flood_source"),
        ("\"flood_hz\": 30", "\"flood_hz\": 1", "flood_hz"),
        ("\"flood_secs\": 10", "\"flood_secs\": 0", "flood_secs"),
        ("3100", "5001", "flood_cpu_millipct"),
        ("3100", "\"3100\"", "flood_cpu_millipct"),
    ] {
        assert_rejected(G14, &base, needle, replacement, expected);
    }
}

#[test]
fn rejects_g13_results_outside_thresholds() {
    let base = synthetic_g13(SYNTHETIC_COMMIT);
    for (needle, replacement, expected) in [
        ("/dev/dri/card0", "", "kms_device"),
        (
            "\"c8_flip_complete_events\": 1000",
            "\"c8_flip_complete_events\": 999",
            "c8_flip_complete_events",
        ),
        (
            "\"rgb565_flip_complete_events\": 1000",
            "\"rgb565_flip_complete_events\": 999",
            "rgb565_flip_complete_events",
        ),
        (
            "\"c8_missed_vblanks\": 0",
            "\"c8_missed_vblanks\": 1",
            "c8_missed_vblanks",
        ),
        (
            "\"rgb565_busy_write_rejects\": 0",
            "\"rgb565_busy_write_rejects\": 1",
            "rgb565_busy_write_rejects",
        ),
        ("48", "44", "post_lut_states_checked"),
        (
            "\"post_lut_passed\": true",
            "\"post_lut_passed\": false",
            "post_lut_passed",
        ),
        (
            "srx-sbc-kms --frames 1000",
            "pn-sbc-g13-soak --frames 1000",
            "command",
        ),
        ("srx-sbc-kms --frames 1000", "echo --require-kms", "command"),
        (
            "srx-sbc-kms --frames 1000",
            "srx-sbc-kms --probe",
            "command",
        ),
        (
            "\"passed\": true",
            "\"passed\": true, \"physical_kms_drm\": \"pending\"",
            "physical_kms_drm",
        ),
    ] {
        assert_rejected(G13, &base, needle, replacement, expected);
    }
}

#[test]
fn rejects_ledger_shapes_that_could_hide_a_hardware_gate() -> TestResult {
    let dir = temp_dir("ledger");
    fs::create_dir_all(&dir)?;
    fs::write(dir.join("DEFERRED.md"), register(&[ROW_001, ROW_002]))?;
    let base = synthetic_ledger("roadmap", "harness_ready");
    assert_eq!(promotions(&dir, &base), Ok(Vec::new()));
    for (needle, replacement) in [
        // The ID is not the first key, so a line reader would not see the entry.
        (
            "roadmap_gates:\n",
            "  - wave: \"2\"\n    id: \"G14-HW-PI-ZERO\"\n    status: \"pass\"\nroadmap_gates:\n",
        ),
        // A block scalar holds text that looks like an entry.
        (
            "  - id: \"G14-HW-PI-ZERO\"\n",
            "    note: |\n  - id: \"G14-HW-PI-ZERO\"\n",
        ),
        (
            "roadmap_gates:\n",
            "  - {id: \"G14-HW-PI-ZERO\", status: \"pass\"}\nroadmap_gates:\n",
        ),
        ("status: \"harness_ready\"", "\"status\": \"pass\""),
        ("status: \"harness_ready\"", "status: |"),
        (
            "    status: \"harness_ready\"\n",
            "    status: \"harness_ready\"\n    status: \"harness_ready\"\n",
        ),
        ("roadmap_gates:\n", "roadmap_gates:\nroadmap_gates:\n"),
        ("    evidence:", "\tevidence:"),
    ] {
        assert!(base.contains(needle), "ledger lacks {needle}");
        let ledger = base.replacen(needle, replacement, 1);
        expect_err(promotions(&dir, &ledger), "gates.yaml");
    }
    fs::remove_dir_all(&dir)?;
    Ok(())
}

#[test]
fn deferred_rows_count_only_as_the_register_shows_them() -> TestResult {
    let dir = temp_dir("register");
    fs::create_dir_all(dir.join(evidence::EVIDENCE_DIR))?;
    let deferred = dir.join("DEFERRED.md");
    let both = register(&[ROW_001, ROW_002]);
    let roadmap = synthetic_ledger("roadmap", "harness_ready");
    for hidden in [
        format!("<!--\n{both}-->\n"),
        format!("```text\n{both}```\n"),
        format!("{ROW_001}{ROW_002}"),
        register(&["| ~~`PN-DEF-001`~~ | closed |\n", ROW_002]),
    ] {
        fs::write(&deferred, &hidden)?;
        expect_err(promotions(&dir, &roadmap), "PN-DEF-00");
    }

    fs::write(
        dir.join(evidence::EVIDENCE_DIR).join(format!("{G14}.json")),
        synthetic_g14(SYNTHETIC_COMMIT),
    )?;
    let live = synthetic_ledger("live", "pass");
    for visible in [
        "|`PN-DEF-001` | x |\n",
        "|   PN-DEF-001   | x |\n",
        "`PN-DEF-001` | x\n",
        "| ~~`PN-DEF-001`~~ | x |\n",
    ] {
        fs::write(&deferred, register(&[ROW_002, visible]))?;
        expect_err(promotions(&dir, &live), "PN-DEF-001");
    }
    let prose = format!("{}\nPN-DEF-001 is closed.\n", register(&[ROW_002]));
    fs::write(&deferred, prose)?;
    assert_eq!(promotions(&dir, &live), Ok(vec![G14]));
    fs::remove_dir_all(&dir)?;
    Ok(())
}

#[test]
fn rejects_malformed_json() {
    let base = synthetic_g14(SYNTHETIC_COMMIT);
    let deep = format!("{}{}", "[".repeat(64), "]".repeat(64));
    let huge = format!("{base}{}", " ".repeat(70_000));
    for raw in [
        "",
        "[]",
        "{",
        "null",
        &base[..base.len() / 2],
        &format!("{base}{{}}"),
        &base.replacen("\"tag\":", "\"tag\": \"Measured\", \"tag\":", 1),
        &base.replacen("\"idle_secs\": 60", "\"idle_secs\": 60.5", 1),
        &base.replacen("\"idle_secs\": 60", "\"idle_secs\": -60", 1),
        &base.replacen("\"idle_secs\": 60", "\"idle_secs\": 060", 1),
        &base.replacen("Measured", "Meas\\ud800ured", 1),
        &base.replacen("Measured", "Measured\\n", 1),
        &base.replacen(G14_RESULTS, &deep, 1),
        &huge,
    ] {
        assert!(validate(G14, raw).is_err(), "accepted: {raw:.200}");
    }
    assert!(validate("W1-dormant-0hz", &base).is_err());
}

fn synthetic_ledger(g14_section: &str, g14_status: &str) -> String {
    let entry = |id: &str, status: &str, evidence: &str| {
        format!("  - id: \"{id}\"\n    status: \"{status}\"\n    evidence: \"{evidence}\"\n")
    };
    let g14_evidence = if g14_section == "live" {
        ".srx/evidence/G14-HW-PI-ZERO.json"
    } else {
        "probes/sbc/src/g14.rs"
    };
    let g14 = entry(G14, g14_status, g14_evidence);
    let g13 = entry(G13, "harness_ready", "probes/sbc/src/g13.rs");
    if g14_section == "live" {
        format!("live_gates:\n{g14}roadmap_gates:\n{g13}")
    } else {
        format!("live_gates:\nroadmap_gates:\n{g14}{g13}")
    }
}

const ROW_001: &str = "| `PN-DEF-001` | Physical SBC `G14` |\n";
const ROW_002: &str = "| `PN-DEF-002` | Physical KMS/DRM `G13` |\n";

fn register(rows: &[&str]) -> String {
    format!("| ID | Surface |\n| :--- | :--- |\n{}", rows.concat())
}

fn promotions(dir: &Path, ledger: &str) -> Result<Vec<&'static str>, String> {
    evidence::check_hardware_gates(dir, ledger, NOW, &synthetic_commit_lookup)
}

fn expect_err(result: Result<Vec<&'static str>, String>, expected: &str) {
    match result {
        Ok(v) => panic!("expected '{expected}' error, got {v:?}"),
        Err(e) => assert!(e.contains(expected), "expected '{expected}' in:\n{e}"),
    }
}

#[test]
fn promotion_needs_a_valid_record_and_a_removed_deferred_row() -> TestResult {
    let dir = temp_dir("promote");
    fs::create_dir_all(&dir)?;
    let deferred = dir.join("DEFERRED.md");
    fs::write(&deferred, register(&[ROW_001, ROW_002]))?;
    let roadmap = synthetic_ledger("roadmap", "harness_ready");
    let live = synthetic_ledger("live", "pass");

    assert_eq!(promotions(&dir, &roadmap), Ok(Vec::new()));
    expect_err(
        promotions(&dir, &synthetic_ledger("roadmap", "pass")),
        "roadmap",
    );
    expect_err(promotions(&dir, &live), "record");
    fs::write(&deferred, register(&[ROW_002]))?;
    expect_err(promotions(&dir, &roadmap), "PN-DEF-001");
    expect_err(promotions(&dir, "live_gates:\nroadmap_gates:\n"), G14);

    let evidence_dir = dir.join(evidence::EVIDENCE_DIR);
    fs::create_dir_all(&evidence_dir)?;
    let record = evidence_dir.join(format!("{G14}.json"));
    fs::write(&record, synthetic_g14(SYNTHETIC_COMMIT))?;
    assert_eq!(promotions(&dir, &live), Ok(vec![G14]));
    expect_err(
        promotions(&dir, &synthetic_ledger("live", "harness_ready")),
        "status",
    );
    expect_err(
        promotions(&dir, &live.replace(".srx/evidence/", "probes/")),
        "evidence",
    );
    fs::write(&deferred, register(&[ROW_001, ROW_002]))?;
    expect_err(promotions(&dir, &live), "PN-DEF-001");
    // A landed record does not force promotion.
    assert_eq!(promotions(&dir, &roadmap), Ok(Vec::new()));

    fs::write(&record, "{}")?;
    expect_err(promotions(&dir, &roadmap), "schema");
    fs::remove_file(&record)?;
    fs::write(evidence_dir.join("g14-pi.json"), "{}")?;
    expect_err(promotions(&dir, &roadmap), "unexpected");
    fs::remove_file(evidence_dir.join("g14-pi.json"))?;

    #[cfg(unix)]
    {
        let outside = dir.join("outside.json");
        fs::write(&outside, synthetic_g14(SYNTHETIC_COMMIT))?;
        std::os::unix::fs::symlink(&outside, &record)?;
        expect_err(promotions(&dir, &roadmap), "regular");
    }

    fs::remove_dir_all(&dir)?;
    Ok(())
}

fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let mut cmd = Command::new("git");
    cmd.current_dir(dir)
        .args(args)
        .env("GIT_AUTHOR_NAME", "synthetic")
        .env("GIT_AUTHOR_EMAIL", "synthetic@invalid")
        .env("GIT_COMMITTER_NAME", "synthetic")
        .env("GIT_COMMITTER_EMAIL", "synthetic@invalid")
        .env("GIT_AUTHOR_DATE", "2026-01-01T00:00:00Z")
        .env("GIT_COMMITTER_DATE", "2026-01-01T00:00:00Z");
    for var in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"] {
        cmd.env_remove(var);
    }
    let out = cmd.output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned());
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

fn copy_tree(src: &Path, dst: &Path) -> std::io::Result<()> {
    if fs::symlink_metadata(src)?.is_dir() {
        fs::create_dir_all(dst)?;
        for entry in fs::read_dir(src)? {
            let entry = entry?;
            if entry.file_name() != "target" {
                copy_tree(&entry.path(), &dst.join(entry.file_name()))?;
            }
        }
    } else if fs::symlink_metadata(src)?.is_file() {
        fs::copy(src, dst)?;
    }
    Ok(())
}

/// Commits an unsigned empty tree with plumbing so the copy has a resolvable `HEAD`.
fn synthetic_history(dir: &Path) -> Result<String, String> {
    git(dir, &["init", "--quiet"])?;
    let tree = git(dir, &["write-tree"])?;
    let commit = git(dir, &["commit-tree", "-m", "synthetic", &tree])?;
    git(dir, &["update-ref", "HEAD", &commit])?;
    Ok(commit)
}

/// Puts a repository copy back into the unpromoted state, whatever the real repository holds.
fn reset_to_unpromoted(dir: &Path) -> std::io::Result<()> {
    let records = dir.join(evidence::EVIDENCE_DIR);
    if records.exists() {
        fs::remove_dir_all(records)?;
    }

    let ledger_path = dir.join(".srx/gates.yaml");
    let mut ledger = String::new();
    let mut hardware = false;
    for line in fs::read_to_string(&ledger_path)?.lines() {
        if line.starts_with("  - id:") {
            hardware = line.contains(G14) || line.contains(G13);
        } else if !line.starts_with("    ") {
            hardware = false;
        }
        if !hardware {
            ledger.push_str(line);
            ledger.push('\n');
        }
    }
    // `roadmap_gates` is the last section, so appended entries land in it.
    for (id, probe) in [(G14, "g14"), (G13, "g13")] {
        ledger.push_str(&format!(
            "  - id: \"{id}\"\n    status: \"harness_ready\"\n    evidence: \"probes/sbc/src/{probe}.rs\"\n"
        ));
    }
    fs::write(ledger_path, ledger)?;

    let deferred_path = dir.join("DEFERRED.md");
    let mut deferred = String::new();
    for line in fs::read_to_string(&deferred_path)?.lines() {
        if line.starts_with("| `PN-DEF-001`") || line.starts_with("| `PN-DEF-002`") {
            continue;
        }
        deferred.push_str(line);
        deferred.push('\n');
        if line.starts_with("| :---") {
            deferred.push_str(ROW_001);
            deferred.push_str(ROW_002);
        }
    }
    fs::write(deferred_path, deferred)
}

#[test]
fn gates_check_promotes_a_hardware_gate_end_to_end_on_a_repository_copy() -> TestResult {
    let root = repo_root()?;
    let dir = temp_dir("e2e");
    fs::create_dir_all(&dir)?;
    for rel in [
        "Cargo.toml",
        "VERSION",
        "DEFERRED.md",
        ".srx",
        "crates",
        "plan",
        "probes",
        ".github/workflows",
    ] {
        copy_tree(&root.join(rel), &dir.join(rel))?;
    }
    // The copy starts from the unpromoted state even after a real record lands.
    reset_to_unpromoted(&dir)?;
    let ledger_path = dir.join(".srx/gates.yaml");
    let original = fs::read_to_string(&ledger_path)?;
    let head = synthetic_history(&dir)?;
    gates::check(&dir)?;

    let block_start = original
        .find("  - id: \"G14-HW-PI-ZERO\"")
        .ok_or("G14 entry missing")?;
    let block_end = original[block_start..]
        .find("  - id: \"G13-HW-KMS-SOAK\"")
        .map(|n| block_start + n)
        .ok_or("G13 entry missing")?;
    let promoted_entry = "  - id: \"G14-HW-PI-ZERO\"\n    wave: \"2\"\n    status: \"pass\"\n    threshold: \"SYNTHETIC test entry.\"\n    evidence: \".srx/evidence/G14-HW-PI-ZERO.json\"\n";
    let without = format!("{}{}", &original[..block_start], &original[block_end..]);
    let promoted = without.replace(
        "roadmap_gates:\n",
        &format!("{promoted_entry}\nroadmap_gates:\n"),
    );
    fs::write(&ledger_path, &promoted)?;
    let err = gates::check(&dir).err().ok_or("promoted without record")?;
    assert!(err.contains("record"), "{err}");

    fs::create_dir_all(dir.join(evidence::EVIDENCE_DIR))?;
    fs::write(
        dir.join(evidence::EVIDENCE_DIR).join(format!("{G14}.json")),
        synthetic_g14(&head),
    )?;
    let deferred = fs::read_to_string(dir.join("DEFERRED.md"))?;
    let kept: String = deferred
        .lines()
        .filter(|l| !l.starts_with("| `PN-DEF-001`"))
        .map(|l| format!("{l}\n"))
        .collect();
    fs::write(dir.join("DEFERRED.md"), kept)?;
    gates::check(&dir)?;

    // A promoted repository holds records for commits that a fresh copy does not have.
    let tree = git(&dir, &["write-tree"])?;
    let other = git(&dir, &["commit-tree", "-m", "other history", &tree])?;
    git(&dir, &["update-ref", "HEAD", &other])?;
    let err = gates::check(&dir)
        .err()
        .ok_or("accepted a foreign commit")?;
    assert!(err.contains("ancestor"), "{err}");
    reset_to_unpromoted(&dir)?;
    gates::check(&dir)?;

    fs::remove_dir_all(&dir)?;
    Ok(())
}
