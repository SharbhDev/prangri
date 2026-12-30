//! CLI entry point for `cargo xtask`.

#![forbid(unsafe_code)]

use pn_xtask::{
    abi, agents, changelog, consumer, detect_repo_root, docs, flow, gates, hook, learn, lines,
    morph, plan, site, theme, toolchain, version,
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
           learn <subcmd>   Run offline onboarding katas in .srx/learn-scratch/ (not an OS sandbox).\n  \
           gates check      Verify .srx/gates.yaml counts, statuses, and evidence paths.\n  \
           lines check      Warn about new hand-written files over 800 lines.\n  \
           morph <subcmd>   Run adaptive fidelity check or headless morph-probe.\n  \
           changelog check  Validate CHANGELOG.md and CHANGELOG.d/ fragments.\n  \
           changelog fold   Fold CHANGELOG.d/ fragments into CHANGELOG.md [Unreleased].\n  \
           consumer check   Verify offline external crate builds for SBC and desktop profiles.\n  \
           site check       Run crates/pn-site check --repo .\n  \
           site sync [--check] Sync docs and plan, then build and verify website and gh-pages.\n  \
           theme <subcmd>   Compile, verify, or check parity of binary ThemePackV1 (PNT1) packs.\n  \
           toolchain check  Verify exact Rust pin, workflow pins, and C11 pin markers.\n  \
           toolchain record [--out <p>] Record actual rustc, cargo, and C11 compiler versions.\n  \
           version check    Fail on drift between VERSION, crate versions, and doc headers.\n  \
           version set <v> [--dry-run] Set VERSION, crates, locks, docs, and publish guards.\n  \
           abi sync         Regenerate .srx/abi-golden.yaml from Wave 2/3 C11 headers.\n  \
           abi check        Verify .srx/abi-golden.yaml matches tracked C11 headers.\n  \
           sbom [flags]     Verify licenses and emit deterministic SPDX 2.3 JSON SBOM.\n  \
           release <subcmd> Build, smoke-test, assemble, and verify Prangri release bundles.\n  \
           install-hooks    Set git config core.hooksPath .githooks.\n  \
           hook pre-commit  Run docs, plan, agents, gates, and rustfmt checks.\n  \
           hook commit-msg  Verify DCO 1.1 Signed-off-by trailer.\n  \
           hook pre-push    Run Clippy and tests for the workspace and every standalone manifest.\n  \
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
    Learn(&'a [String]),
    GatesCheck,
    LinesCheck,
    Morph(&'a [String]),
    ChangelogCheck,
    ChangelogFold,
    ConsumerCheck,
    SiteCheck,
    SiteSync(&'a [String]),
    Theme(&'a [String]),
    Toolchain(&'a [String]),
    Version(&'a [String]),
    AbiSync,
    AbiCheck,
    Sbom(&'a [String]),
    Release(&'a [String]),
    InstallHooks,
    HookPreCommit,
    HookCommitMsg(&'a [String]),
    HookPrePush(&'a [String]),
    HookPreTool,
}

const MAX_STDERR_SANITIZE_BYTES: usize = 8 * 1024;

fn sanitize_terminal_text(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len().min(MAX_STDERR_SANITIZE_BYTES));
    let mut chars = raw.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\x1b' => match chars.peek().copied() {
                Some('[') => {
                    let _ = chars.next();
                    for next in chars.by_ref() {
                        if ('@'..='~').contains(&next) {
                            break;
                        }
                    }
                }
                Some(']' | 'P' | 'X' | '^' | '_') => {
                    let _ = chars.next();
                    while let Some(next) = chars.next() {
                        if next == '\x07' || next == '\u{009C}' {
                            break;
                        }
                        if next == '\x1b' && chars.peek() == Some(&'\\') {
                            let _ = chars.next();
                            break;
                        }
                    }
                }
                Some(_) => {
                    let _ = chars.next();
                }
                None => {}
            },
            '\u{009B}' => {
                for next in chars.by_ref() {
                    if ('@'..='~').contains(&next) {
                        break;
                    }
                }
            }
            '\u{0090}' | '\u{0098}' | '\u{009D}' | '\u{009E}' | '\u{009F}' => {
                while let Some(next) = chars.next() {
                    if next == '\x07' || next == '\u{009C}' {
                        break;
                    }
                    if next == '\x1b' && chars.peek() == Some(&'\\') {
                        let _ = chars.next();
                        break;
                    }
                }
            }
            '\u{00AD}'
            | '\u{034F}'
            | '\u{061C}'
            | '\u{115F}'..='\u{1160}'
            | '\u{17B4}'..='\u{17B5}'
            | '\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{3164}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{FFF9}'..='\u{FFFB}'
            | '\u{E0000}'..='\u{E007F}' => {}
            _ => {
                if c.is_control() && !matches!(c, '\n' | '\t') {
                    continue;
                }
                if out.len().saturating_add(c.len_utf8()) > MAX_STDERR_SANITIZE_BYTES {
                    break;
                }
                out.push(c);
            }
        }
    }
    out
}

fn parse_command(args: &[String]) -> Result<XtaskCommand<'_>, String> {
    if args.iter().any(|arg| arg.contains('\0')) {
        return Err("CLI arguments must not contain NUL bytes.".to_owned());
    }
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
        ["learn", ..] => Ok(XtaskCommand::Learn(&args[1..])),
        ["gates", "check"] => Ok(XtaskCommand::GatesCheck),
        ["lines", "check"] => Ok(XtaskCommand::LinesCheck),
        ["morph", ..] => Ok(XtaskCommand::Morph(&args[1..])),
        ["changelog", "check"] => Ok(XtaskCommand::ChangelogCheck),
        ["changelog", "fold"] => Ok(XtaskCommand::ChangelogFold),
        ["consumer", "check"] => Ok(XtaskCommand::ConsumerCheck),
        ["site", "check"] => Ok(XtaskCommand::SiteCheck),
        ["site", "sync", ..] => Ok(XtaskCommand::SiteSync(&args[2..])),
        ["theme", ..] => Ok(XtaskCommand::Theme(&args[1..])),
        ["toolchain", ..] => Ok(XtaskCommand::Toolchain(&args[1..])),
        ["version", ..] => Ok(XtaskCommand::Version(&args[1..])),
        ["abi", "sync"] => Ok(XtaskCommand::AbiSync),
        ["abi", "check"] => Ok(XtaskCommand::AbiCheck),
        ["sbom", ..] => Ok(XtaskCommand::Sbom(&args[1..])),
        ["release", ..] => Ok(XtaskCommand::Release(&args[1..])),
        ["install-hooks"] => Ok(XtaskCommand::InstallHooks),
        ["hook", "pre-commit"] => Ok(XtaskCommand::HookPreCommit),
        ["hook", "commit-msg", ..] => Ok(XtaskCommand::HookCommitMsg(&args[2..])),
        ["hook", "pre-push", ..] => Ok(XtaskCommand::HookPrePush(&args[2..])),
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
        XtaskCommand::Learn(rest) => learn::run(&root, rest),
        XtaskCommand::GatesCheck => gates::check(&root),
        XtaskCommand::LinesCheck => lines::check(&root),
        XtaskCommand::Morph(rest) => morph::run(&root, rest),
        XtaskCommand::ChangelogCheck => changelog::check(&root),
        XtaskCommand::ChangelogFold => changelog::fold(&root),
        XtaskCommand::ConsumerCheck => consumer::check(&root),
        XtaskCommand::SiteCheck => site::check(&root),
        XtaskCommand::SiteSync(rest) => site::sync(&root, rest),
        XtaskCommand::Theme(rest) => theme::run(&root, rest),
        XtaskCommand::Toolchain(rest) => toolchain::run(&root, rest),
        XtaskCommand::Version(rest) => version::run(&root, rest),
        XtaskCommand::AbiSync => abi::sync(&root),
        XtaskCommand::AbiCheck => abi::check(&root),
        XtaskCommand::Sbom(rest) => abi::sbom(&root, rest),
        XtaskCommand::Release(rest) => pn_xtask::release::run(&root, rest),
        XtaskCommand::InstallHooks => hook::install_hooks(&root),
        XtaskCommand::HookPreCommit => hook::pre_commit(&root),
        XtaskCommand::HookCommitMsg(rest) => hook::commit_msg(&root, rest),
        XtaskCommand::HookPrePush(rest) => hook::pre_push(&root, rest),
        XtaskCommand::HookPreTool => hook::pre_tool(),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("ERROR: {}", sanitize_terminal_text(&err));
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
            parse_command(&args(&["consumer", "check"])),
            Ok(XtaskCommand::ConsumerCheck)
        );
        assert_eq!(
            parse_command(&args(&["install-hooks"])),
            Ok(XtaskCommand::InstallHooks)
        );
        assert_eq!(parse_command(&args(&["help"])), Ok(XtaskCommand::Help));

        for bad in [
            &["docs", "check", "--extra"][..],
            &["consumer", "check", "--extra"][..],
            &["abi", "sync", "unexpected"][..],
            &["gates", "check", "--bogus"][..],
            &["lines", "check", "--bogus"][..],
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

        let push_args = args(&[
            "hook",
            "pre-push",
            "origin",
            "git@github.com:Tantrh/prangri.git",
        ]);
        assert_eq!(
            parse_command(&push_args),
            Ok(XtaskCommand::HookPrePush(&push_args[2..]))
        );

        let hook_args = args(&["hook", "commit-msg", ".git/COMMIT_EDITMSG"]);
        assert_eq!(
            parse_command(&hook_args),
            Ok(XtaskCommand::HookCommitMsg(&hook_args[2..]))
        );
    }

    #[test]
    fn rejects_nul_cli_args_and_sanitizes_stderr_escapes() {
        assert!(parse_command(&args(&["docs", "check\0bad"])).is_err());
        assert_eq!(
            sanitize_terminal_text("err\x1b[31m\x1b]0;title\x07\u{202E}\u{2028}\u{E0001}ok"),
            "errok"
        );
    }
}
