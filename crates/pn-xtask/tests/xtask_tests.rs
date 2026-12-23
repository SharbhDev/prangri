use pn_xtask::{agents, changelog, docs, gates, plan};
use std::collections::BTreeMap;
use std::path::Path;

#[test]
fn detects_dependency_cycles_in_plan() {
    let mut adj: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    adj.insert("a", vec!["b"]);
    adj.insert("b", vec!["c"]);
    adj.insert("c", vec!["a"]);
    let err = plan::detect_cycles(&adj);
    assert!(err.is_err());
}

#[test]
fn accepts_acyclic_plan_dag() {
    let mut adj: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    adj.insert("a", vec![]);
    adj.insert("b", vec!["a"]);
    adj.insert("c", vec!["a", "b"]);
    assert!(plan::detect_cycles(&adj).is_ok());
}

#[test]
fn rejects_ste_filler_verbs_and_contractions() {
    let mut errors = Vec::new();
    let doc = "# Sample\n\n* **Author:** A\n* **Version:** `0.0.1`\n* **Status:** Active\n* **Standard:** ASD-STE100 Issue 9\n\nWe utilize this so it don't break.\n";
    docs::validate_markdown_doc(
        Path::new("."),
        Path::new("design/sample.md"),
        "design/sample.md",
        doc,
        "0.0.1",
        &mut errors,
    );
    assert!(errors.iter().any(|e| e.contains("utilize")));
    assert!(errors.iter().any(|e| e.contains("don't")));
}

#[test]
fn rejects_bare_arxiv_and_banned_tokens() {
    let mut errors = Vec::new();
    let doc = "# Sample\n\n* **Author:** A\n* **Version:** `0.0.1`\n* **Status:** Active\n* **Standard:** ASD-STE100 Issue 9\n\nSee arXiv:2301.00001 and avoid goldfish jargon.\n";
    docs::validate_markdown_doc(
        Path::new("."),
        Path::new("research/sample.md"),
        "research/sample.md",
        doc,
        "0.0.1",
        &mut errors,
    );
    assert!(errors.iter().any(|e| e.contains("https://arxiv.org/abs/")));
    assert!(errors.iter().any(|e| e.contains("goldfish")));
}

#[test]
fn parses_door_front_matter() {
    let raw = "---\ndescription: Run checks.\n---\n\nExecute cargo xtask.\n";
    let (desc, body) = agents::parse_front_matter(raw);
    assert_eq!(desc, "Run checks.");
    assert!(body.contains("Execute cargo xtask."));
}

#[test]
fn inspects_gates_yaml_sections() {
    let sample = "schema_version: 1\nlive_gates:\n  - id: \"W1-dormant-0hz\"\n    status: \"pass\"\n    evidence: \"Cargo.toml\"\nroadmap_gates:\n  - id: \"G14-HW-PI-ZERO\"\n    status: \"bad\"\n    evidence: \"missing/path.rs\"\n";
    let rep = gates::inspect_gates(sample, Path::new(env!("CARGO_MANIFEST_DIR")));
    assert_eq!(rep.live_ids, vec!["W1-dormant-0hz"]);
    assert_eq!(rep.roadmap_ids, vec!["G14-HW-PI-ZERO"]);
    assert_eq!(rep.bad_statuses, vec!["bad"]);
    assert_eq!(rep.missing_evidence, vec!["missing/path.rs"]);
}

#[test]
fn validates_changelog_fragments() {
    let mut ok_errs = Vec::new();
    changelog::validate_fragment(
        "20261223-add-fuzz.md",
        "### Added\n\n* Add fuzz targets.\n",
        &mut ok_errs,
    );
    assert!(ok_errs.is_empty());

    let mut bad_errs = Vec::new();
    changelog::validate_fragment("bad_name.md", "### Unknown\n<<<<<<< HEAD\n", &mut bad_errs);
    assert!(bad_errs.len() >= 2);
}

#[test]
fn folds_changelog_fragments_into_unreleased() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::env::temp_dir().join(format!("pn-xtask-fold-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let frag_dir = dir.join("CHANGELOG.d");
    std::fs::create_dir_all(&frag_dir)?;
    std::fs::write(dir.join("VERSION"), "0.0.1\n")?;
    std::fs::write(
        dir.join("CHANGELOG.md"),
        "# Changelog\n\n## [0.0.1] - 2026-12-23\n\n### Added\n\n* Init.\n",
    )?;
    std::fs::write(frag_dir.join("README.md"), "# Fragments\n")?;
    let frag = frag_dir.join("20261223-add-fold.md");
    std::fs::write(&frag, "### Added\n\n* Add changelog fold.\n")?;

    changelog::fold(&dir)?;
    assert!(!frag.exists());
    let updated = std::fs::read_to_string(dir.join("CHANGELOG.md"))?;
    assert!(updated.contains("## [Unreleased]"));
    assert!(updated.contains("* Add changelog fold."));
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn validates_wave2_abi_headers_in_repo() -> Result<(), Box<dyn std::error::Error>> {
    let root = pn_xtask::detect_repo_root()?;
    let mut errs = Vec::new();
    docs::check_wave2_abi_headers(&root, &mut errs)?;
    assert!(errs.is_empty(), "unexpected errors: {errs:?}");

    let tmp = std::env::temp_dir().join(format!("pn-xtask-abi-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let mod_dir = tmp.join("wave2/demo");
    std::fs::create_dir_all(&mod_dir)?;
    std::fs::write(mod_dir.join("demo.sn"), "// demo\n")?;
    let mut tmp_errs = Vec::new();
    docs::check_wave2_abi_headers(&tmp, &mut tmp_errs)?;
    assert!(tmp_errs.iter().any(|e| e.contains("wave2/demo/abi/demo.h")));
    let _ = std::fs::remove_dir_all(&tmp);
    Ok(())
}

#[test]
fn validates_wave3_packages_in_repo() -> Result<(), Box<dyn std::error::Error>> {
    let root = pn_xtask::detect_repo_root()?;
    let mut errs = Vec::new();
    docs::check_wave3_packages(&root, &mut errs)?;
    assert!(errs.is_empty(), "unexpected errors: {errs:?}");

    let tmp = std::env::temp_dir().join(format!("pn-xtask-w3-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let pkg_dir = tmp.join("wave3/demo/src");
    std::fs::create_dir_all(&pkg_dir)?;
    std::fs::write(
        tmp.join("wave3/demo/sn.toml"),
        "[package]\nname = \"demo\"\n",
    )?;
    std::fs::write(pkg_dir.join("lib.sn"), "// lib\n")?;
    let mut tmp_errs = Vec::new();
    docs::check_wave3_packages(&tmp, &mut tmp_errs)?;
    assert!(tmp_errs.iter().any(|e| e.contains("wave3/demo/sn.lock")));
    assert!(tmp_errs.iter().any(|e| e.contains("wave3/demo/abi/demo.h")));
    let _ = std::fs::remove_dir_all(&tmp);
    Ok(())
}

#[test]
fn checks_six_dossier_frameworks() {
    let mut errs = Vec::new();
    docs::check_dossier_frameworks("dossiers/demo/README.md", "## SWOT Analysis\n", &mut errs);
    assert!(
        errs.iter()
            .any(|e| e.contains("Go-to-Market (GTM) Strategy"))
    );
}

#[test]
fn abi_golden_sync_and_check_detect_drift() -> Result<(), Box<dyn std::error::Error>> {
    let root = pn_xtask::detect_repo_root()?;
    pn_xtask::abi::check(&root)?;

    let tmp = std::env::temp_dir().join(format!("pn-xtask-golden-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let abi_dir = tmp.join("wave2/demo/abi");
    std::fs::create_dir_all(&abi_dir)?;
    std::fs::write(tmp.join("VERSION"), "0.0.1\n")?;
    let header = abi_dir.join("demo.h");
    std::fs::write(
        &header,
        "#define SRX_ABI_VERSION 1u\n_Static_assert(sizeof(int) == 4, \"sz\");\nuint32_t sn_demo_ok(void);\n",
    )?;
    pn_xtask::abi::sync(&tmp)?;
    pn_xtask::abi::check(&tmp)?;
    std::fs::write(
        &header,
        "#define SRX_ABI_VERSION 1u\nuint32_t sn_demo_changed(void);\n",
    )?;
    assert!(pn_xtask::abi::check(&tmp).is_err());
    let _ = std::fs::remove_dir_all(&tmp);
    Ok(())
}

#[test]
fn sbom_check_and_emit_reject_excluded_license() -> Result<(), Box<dyn std::error::Error>> {
    let root = pn_xtask::detect_repo_root()?;
    let out_file = std::env::temp_dir().join(format!("pn-sbom-{}.spdx.json", std::process::id()));
    let _ = std::fs::remove_file(&out_file);
    let args = vec![
        "--check".to_owned(),
        "--out".to_owned(),
        out_file.to_string_lossy().into_owned(),
    ];
    pn_xtask::abi::sbom(&root, &args)?;
    let raw = std::fs::read_to_string(&out_file)?;
    assert!(raw.contains("\"spdxVersion\": \"SPDX-2.3\""));
    assert!(raw.contains("\"name\":\"pn-core\""));
    let _ = std::fs::remove_file(&out_file);

    let tmp = std::env::temp_dir().join(format!("pn-xtask-sbom-bad-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let bad_dir = tmp.join("crates/pn-bad");
    std::fs::create_dir_all(&bad_dir)?;
    std::fs::write(tmp.join("VERSION"), "0.0.1\n")?;
    std::fs::write(
        bad_dir.join("Cargo.toml"),
        "[package]\nname = \"pn-bad\"\nversion = \"0.0.1\"\nlicense = \"GPL-3.0\"\n",
    )?;
    assert!(pn_xtask::abi::sbom(&tmp, &["--check".to_owned()]).is_err());
    let _ = std::fs::remove_dir_all(&tmp);
    Ok(())
}
