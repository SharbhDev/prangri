//! CLI entry point for `cargo xtask`.

#![forbid(unsafe_code)]

use pn_xtask::{
    abi, agents, changelog, detect_repo_root, docs, flow, gates, hook, morph, plan, site,
};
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
           morph <subcmd>   Run adaptive fidelity check or headless morph-probe.\n  \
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

#[derive(Debug, PartialEq, Eq)]
enum XtaskCommand<'a> {
    Help,
    DocsSync,
    DocsCheck,
    PlanSync,
    PlanCheck,
    AgentsRender,
    AgentsCheck,
    Flow(&'a [String]),
    GatesCheck,
    Morph(&'a [String]),
    ChangelogCheck,
    ChangelogFold,
    SiteCheck,
    AbiSync,
    AbiCheck,
    Sbom(&'a [String]),
    Release(&'a [String]),
    InstallHooks,
    HookPreCommit,
    HookCommitMsg(&'a [String]),
    HookPreTool,
}

fn parse_command(args: &[String]) -> Result<XtaskCommand<'_>, String> {
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    match refs.as_slice() {
        [] | ["help"] | ["-h"] | ["--help"] => Ok(XtaskCommand::Help),
        ["docs", "sync"] => Ok(XtaskCommand::DocsSync),
        ["docs", "check"] => Ok(XtaskCommand::DocsCheck),
        ["plan", "sync"] => Ok(XtaskCommand::PlanSync),
        ["plan", "check"] => Ok(XtaskCommand::PlanCheck),
        ["agents", "render"] => Ok(XtaskCommand::AgentsRender),
        ["agents", "check"] => Ok(XtaskCommand::AgentsCheck),
        ["flow", ..] => Ok(XtaskCommand::Flow(&args[1..])),
        ["gates", "check"] => Ok(XtaskCommand::GatesCheck),
        ["morph", ..] => Ok(XtaskCommand::Morph(&args[1..])),
        ["changelog", "check"] => Ok(XtaskCommand::ChangelogCheck),
        ["changelog", "fold"] => Ok(XtaskCommand::ChangelogFold),
        ["site", "check"] => Ok(XtaskCommand::SiteCheck),
        ["abi", "sync"] => Ok(XtaskCommand::AbiSync),
        ["abi", "check"] => Ok(XtaskCommand::AbiCheck),
        ["sbom", ..] => Ok(XtaskCommand::Sbom(&args[1..])),
        ["release", ..] => Ok(XtaskCommand::Release(&args[1..])),
        ["install-hooks"] => Ok(XtaskCommand::InstallHooks),
        ["hook", "pre-commit"] => Ok(XtaskCommand::HookPreCommit),
        ["hook", "commit-msg", ..] => Ok(XtaskCommand::HookCommitMsg(&args[2..])),
        ["hook", "pre-tool"] => Ok(XtaskCommand::HookPreTool),
        _ => Err(format!(
            "Unknown xtask subcommand '{}'. Run `cargo xtask help`.",
            args.join(" ")
        )),
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let cmd = parse_command(&args)?;
    if cmd == XtaskCommand::Help {
        usage();
        return Ok(());
    }
    let root = detect_repo_root()?;
    match cmd {
        XtaskCommand::Help => Ok(()),
        XtaskCommand::DocsSync => docs::sync(&root),
        XtaskCommand::DocsCheck => docs::check(&root),
        XtaskCommand::PlanSync => plan::sync(&root),
        XtaskCommand::PlanCheck => plan::check(&root),
        XtaskCommand::AgentsRender => agents::render(&root),
        XtaskCommand::AgentsCheck => agents::check(&root),
        XtaskCommand::Flow(rest) => flow::run(&root, rest),
        XtaskCommand::GatesCheck => gates::check(&root),
        XtaskCommand::Morph(rest) => morph::run(&root, rest),
        XtaskCommand::ChangelogCheck => changelog::check(&root),
        XtaskCommand::ChangelogFold => changelog::fold(&root),
        XtaskCommand::SiteCheck => site::check(&root),
        XtaskCommand::AbiSync => abi::sync(&root),
        XtaskCommand::AbiCheck => abi::check(&root),
        XtaskCommand::Sbom(rest) => abi::sbom(&root, rest),
        XtaskCommand::Release(rest) => pn_xtask::release::run(&root, rest),
        XtaskCommand::InstallHooks => hook::install_hooks(&root),
        XtaskCommand::HookPreCommit => hook::pre_commit(&root),
        XtaskCommand::HookCommitMsg(rest) => hook::commit_msg(&root, rest),
        XtaskCommand::HookPreTool => hook::pre_tool(),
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

#[cfg(test)]
mod tests {
    use super::*;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn zero_arg_subcommands_reject_unexpected_trailing_arguments() {
        assert_eq!(
            parse_command(&args(&["docs", "check"])),
            Ok(XtaskCommand::DocsCheck)
        );
        assert_eq!(
            parse_command(&args(&["install-hooks"])),
            Ok(XtaskCommand::InstallHooks)
        );
        assert_eq!(parse_command(&args(&["help"])), Ok(XtaskCommand::Help));

        for bad in [
            &["docs", "check", "--extra"][..],
            &["abi", "sync", "unexpected"][..],
            &["gates", "check", "--bogus"][..],
            &["install-hooks", "--extra"][..],
            &["hook", "pre-commit", "extra"][..],
            &["hook", "pre-tool", "extra"][..],
            &["help", "extra"][..],
        ] {
            assert!(
                parse_command(&args(bad)).is_err(),
                "expected error for trailing args: {bad:?}"
            );
        }
    }

    #[test]
    fn variadic_subcommands_preserve_remaining_arguments() {
        let flow_args = args(&["flow", "worktree", "list"]);
        assert_eq!(
            parse_command(&flow_args),
            Ok(XtaskCommand::Flow(&flow_args[1..]))
        );

        let sbom_args = args(&["sbom", "--check"]);
        assert_eq!(
            parse_command(&sbom_args),
            Ok(XtaskCommand::Sbom(&sbom_args[1..]))
        );

        let release_args = args(&["release", "verify", "--target", "linux"]);
        assert_eq!(
            parse_command(&release_args),
            Ok(XtaskCommand::Release(&release_args[1..]))
        );

        let hook_args = args(&["hook", "commit-msg", ".git/COMMIT_EDITMSG"]);
        assert_eq!(
            parse_command(&hook_args),
            Ok(XtaskCommand::HookCommitMsg(&hook_args[2..]))
        );
    }
}
