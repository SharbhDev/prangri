//! CLI entry point for `cargo xtask`.

#![forbid(unsafe_code)]

use pn_xtask::{abi, agents, changelog, detect_repo_root, docs, flow, gates, hook, plan, site};
use std::env;
use std::process::ExitCode;

fn usage() {
    println!(
        "Usage: cargo xtask <command>\n\n\
         Commands:\n  \
           docs sync        Regenerate <!-- srx:sync:* --> blocks in README.md from disk.\n  \
           docs check       Validate headers, versions, links, Mermaid, arXiv, and STE prose.\n  \
           plan sync        Regenerate plan/README.md blocks from plan/epics and plan/tasks.\n  \
           plan check       Verify acyclic plan DAG and zero drift in plan/README.md.\n  \
           agents render    Delegate rule, door, and hook projection to canonical srx-flow.\n  \
           agents check     Verify zero drift across generated agent projections via srx-flow.\n  \
           flow <subcmd>    Forward worktree, issue, and PR commands to canonical srx-flow.\n  \
           gates check      Verify .srx/gates.yaml counts, statuses, and evidence paths.\n  \
           changelog check  Validate CHANGELOG.md and CHANGELOG.d/ fragments.\n  \
           changelog fold   Fold CHANGELOG.d/ fragments into CHANGELOG.md [Unreleased].\n  \
           site check       Run crates/pn-site check --repo .\n  \
           abi sync         Regenerate .srx/abi-golden.yaml from Wave 2/3 C11 headers.\n  \
           abi check        Verify .srx/abi-golden.yaml matches tracked C11 headers.\n  \
           sbom [flags]     Verify licenses and emit deterministic SPDX 2.3 JSON SBOM.\n  \
           release <subcmd> Build, smoke-test, assemble, and verify Prangri release bundles.\n  \
           install-hooks    Set git config core.hooksPath .githooks.\n  \
           hook pre-commit  Run docs, plan, agents, gates, and rustfmt checks.\n  \
           hook commit-msg  Verify DCO 1.1 Signed-off-by trailer.\n  \
           hook pre-tool    No-op pre-tool hygiene hook for agent runtimes."
    );
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || matches!(args[0].as_str(), "help" | "-h" | "--help") {
        usage();
        return Ok(());
    }
    let root = detect_repo_root()?;
    match (
        args[0].as_str(),
        args.get(1).map(String::as_str).unwrap_or(""),
    ) {
        ("docs", "sync") => docs::sync(&root),
        ("docs", "check") => docs::check(&root),
        ("plan", "sync") => plan::sync(&root),
        ("plan", "check") => plan::check(&root),
        ("agents", "render") => agents::render(&root),
        ("agents", "check") => agents::check(&root),
        ("flow", _) => flow::run(&root, &args[1..]),
        ("gates", "check") => gates::check(&root),
        ("changelog", "check") => changelog::check(&root),
        ("changelog", "fold") => changelog::fold(&root),
        ("site", "check") => site::check(&root),
        ("abi", "sync") => abi::sync(&root),
        ("abi", "check") => abi::check(&root),
        ("sbom", _) => abi::sbom(&root, &args[1..]),
        ("release", _) => pn_xtask::release::run(&root, &args[1..]),
        ("install-hooks", "") => hook::install_hooks(&root),
        ("hook", "pre-commit") => hook::pre_commit(&root),
        ("hook", "commit-msg") => hook::commit_msg(&root, &args[2..]),
        ("hook", "pre-tool") => hook::pre_tool(),
        _ => Err(format!(
            "Unknown xtask subcommand '{}'. Run `cargo xtask help`.",
            args.join(" ")
        )),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("ERROR: {err}");
            ExitCode::FAILURE
        }
    }
}
