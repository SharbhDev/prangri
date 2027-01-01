//! `miri.yml` runs one job for each crate (or crate shard) and borrow model.
//! These tests stop a crate, shard, or test from leaving the matrix silently.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

/// Targets that are not workspace members, with their Cargo arguments.
const EXTRA_TARGETS: &[(&str, &str)] = &[
    ("pn-kit", "--manifest-path crates/pn-kit/Cargo.toml --lib"),
    ("pn-ffi", "--manifest-path crates/pn-ffi/Cargo.toml --lib"),
    (
        "pn-ffi-leaves",
        "--manifest-path crates/pn-ffi/Cargo.toml --features native-fonts,surface-leaves --lib",
    ),
    (
        "pn-ffi-kit-driver",
        "--manifest-path crates/pn-ffi/Cargo.toml --features kit-driver,native-fonts \
         --test kit_driver_contract",
    ),
];

/// Directories in `crates/` that have no Miri job.
const NOT_COVERED: &[&str] = &[
    "pn-arcade",
    "pn-arcade-sys",
    "pn-backdrop-sys",
    "pn-desktop",
    "pn-flagship",
    "pn-flagship-sys",
    "pn-island",
    "pn-island-sys",
    "pn-site",
    "pn-xtask",
];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(rel: &str) -> Result<String, String> {
    fs::read_to_string(root().join(rel)).map_err(|e| format!("Failed reading {rel}: {e}"))
}

fn workflow() -> Result<String, String> {
    read(".github/workflows/miri.yml")
}

fn workspace_members() -> Result<Vec<String>, String> {
    let members: Vec<String> = read("Cargo.toml")?
        .lines()
        .map(str::trim)
        .skip_while(|l| *l != "members = [")
        .skip(1)
        .take_while(|l| *l != "]")
        .filter_map(|l| {
            l.trim_end_matches(',')
                .trim_matches('"')
                .strip_prefix("crates/")
                .map(str::to_owned)
        })
        .collect();
    if members.is_empty() {
        return Err("Cargo.toml has no workspace members".to_owned());
    }
    Ok(members)
}

/// Items of the block list `matrix.lane`.
fn lanes(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .skip_while(|l| *l != "lane:")
        .skip(1)
        .map_while(|l| l.strip_prefix("- ").map(str::to_owned))
        .collect()
}

/// Groups lanes by target. A lane is `target` or `target index/count`.
fn shards(text: &str) -> BTreeMap<String, Vec<String>> {
    let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for lane in lanes(text) {
        let (target, shard) = lane.split_once(' ').unwrap_or((&lane, ""));
        map.entry(target.to_owned())
            .or_default()
            .push(shard.to_owned());
    }
    map
}

#[test]
fn every_workspace_member_and_extra_target_has_a_lane() -> Result<(), String> {
    let mut expected: BTreeSet<String> = workspace_members()?.into_iter().collect();
    expected.extend(EXTRA_TARGETS.iter().map(|(name, _)| (*name).to_owned()));
    let actual: BTreeSet<String> = shards(&workflow()?).into_keys().collect();
    assert_eq!(expected, actual);
    Ok(())
}

#[test]
fn every_crate_directory_is_covered_or_listed_as_not_covered() -> Result<(), String> {
    let members = workspace_members()?;
    let entries = fs::read_dir(root().join("crates")).map_err(|e| e.to_string())?;
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        if !entry.path().join("Cargo.toml").is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let covered = members.contains(&name) || EXTRA_TARGETS.iter().any(|(t, _)| *t == name);
        assert_ne!(
            covered,
            NOT_COVERED.contains(&name.as_str()),
            "crates/{name}: add a Miri lane or list it in NOT_COVERED, not both"
        );
    }
    Ok(())
}

#[test]
fn shards_of_each_target_are_complete() -> Result<(), String> {
    for (target, mut found) in shards(&workflow()?) {
        let count = found.len();
        let mut expected: Vec<String> = if count == 1 {
            vec![String::new()]
        } else {
            (1..=count).map(|i| format!("{i}/{count}")).collect()
        };
        found.sort();
        expected.sort();
        assert_eq!(expected, found, "{target}");
    }
    Ok(())
}

#[test]
fn slow_targets_are_sharded() -> Result<(), String> {
    let map = shards(&workflow()?);
    for target in ["pn-shell", "pn-widgets", "pn-kit", "pn-ffi-leaves"] {
        assert!(map.get(target).is_some_and(|s| s.len() > 1), "{target}");
    }
    Ok(())
}

#[test]
fn each_lane_runs_both_borrow_models_with_its_own_time_limit() -> Result<(), String> {
    let text = workflow()?;
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    for required in [
        "model: [stacked, tree]",
        "fail-fast: false",
        "timeout-minutes: 360",
    ] {
        assert!(lines.contains(&required), "miri.yml needs `{required}`");
    }
    // `include` and `exclude` can change the matrix without a change to `lane`.
    for banned in ["include:", "exclude:"] {
        assert!(!lines.contains(&banned), "miri.yml must not use `{banned}`");
    }
    assert!(text.contains(r#"stacked) MIRIFLAGS="-Zmiri-disable-isolation" "${cmd[@]}" ;;"#));
    assert!(text.contains(
        r#"tree) MIRIFLAGS="-Zmiri-disable-isolation -Zmiri-tree-borrows" "${cmd[@]}" ||"#
    ));
    Ok(())
}

#[test]
fn lanes_run_the_same_cargo_targets_with_no_test_filter() -> Result<(), String> {
    let text = workflow()?;
    let members = workspace_members()?.join("|");
    let arm = format!(r#"{members}) args=(-p "${{target}}" --lib) ;;"#);
    assert!(text.contains(&arm), "miri.yml needs `{arm}`");
    for (name, args) in EXTRA_TARGETS {
        let arm = format!("{name}) args=({args}) ;;");
        assert!(text.contains(&arm), "miri.yml needs `{arm}`");
    }
    assert!(text.contains(r#"cargo +nightly miri test "${args[@]}")"#));
    assert!(text.contains(
        r#"cargo +nightly miri nextest run "${args[@]}" --no-fail-fast --partition "slice:${shard}")"#
    ));
    for filter in ["--skip", "--exact", "--exclude", "--filterset", " -E "] {
        assert!(!text.contains(filter), "miri.yml must not use `{filter}`");
    }
    Ok(())
}
