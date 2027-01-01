//! CLI entry point for `cargo xtask`.

#![forbid(unsafe_code)]

use pn_xtask::{
    abi, agents, changelog, consumer, detect_repo_root, docs, flow, gates, hook, learn, lines,
    morph, plan, site, theme, toolchain, version,
};
use std::env;
use std::ffi::OsString;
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
const MAX_CLI_ARGS: usize = 512;
const MAX_CLI_ARG_BYTES: usize = 16 * 1024;
const REDACTED_MARKER: &str = "[REDACTED:secret]";

fn skip_csi_sequence_inner(
    chars: &mut std::iter::Peekable<std::str::Chars<'_>>,
    preserve_prefix_chars: bool,
) {
    let mut had_params_or_interm = false;
    while let Some(&c) = chars.peek() {
        let is_param = if preserve_prefix_chars {
            matches!(c, '0'..='9' | ';' | '?')
        } else {
            ('0'..='?').contains(&c)
        };
        if is_param {
            had_params_or_interm = true;
            let _ = chars.next();
        } else {
            break;
        }
    }
    if !preserve_prefix_chars {
        while let Some(&c) = chars.peek() {
            if ('!'..='/').contains(&c) {
                had_params_or_interm = true;
                let _ = chars.next();
            } else {
                break;
            }
        }
    }
    if (!preserve_prefix_chars || had_params_or_interm)
        && let Some(&c) = chars.peek()
        && ('@'..='~').contains(&c)
    {
        let _ = chars.next();
    }
}

fn skip_st_sequence(chars: &mut std::iter::Peekable<std::str::Chars<'_>>, allow_bel: bool) {
    while let Some(next) = chars.next() {
        if (allow_bel && next == '\x07') || next == '\u{009C}' {
            break;
        }
        if next == '\x1b' && chars.peek().copied() == Some('\\') {
            let _ = chars.next();
            break;
        }
    }
}

fn strip_non_escape_invisibles(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for c in raw.chars() {
        if matches!(c, '\n' | '\t' | '\x1b' | '\x07') || ('\u{0080}'..='\u{009F}').contains(&c) {
            out.push(c);
            continue;
        }
        if c.is_control() || pn_core::is_unsafe_ui_char(c) {
            continue;
        }
        out.push(c);
    }
    out
}

fn strip_terminal_escapes_inner(raw: &str, preserve_prefix_chars: bool) -> String {
    let mut out = String::with_capacity(raw.len().min(MAX_STDERR_SANITIZE_BYTES));
    let mut chars = raw.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\x1b' => match chars.peek().copied() {
                Some('[') => {
                    let _ = chars.next();
                    skip_csi_sequence_inner(&mut chars, preserve_prefix_chars);
                }
                Some(']') => {
                    let _ = chars.next();
                    skip_st_sequence(&mut chars, true);
                }
                Some('P' | 'X' | '^' | '_') => {
                    let _ = chars.next();
                    skip_st_sequence(&mut chars, false);
                }
                Some('(' | ')' | '*' | '+' | '#' | '%') => {
                    while let Some(&next) = chars.peek() {
                        if ('!'..='/').contains(&next) {
                            let _ = chars.next();
                        } else {
                            break;
                        }
                    }
                    if let Some(&next) = chars.peek()
                        && ('0'..='~').contains(&next)
                    {
                        let _ = chars.next();
                    }
                }
                Some('0'..='~') if !preserve_prefix_chars => {
                    let _ = chars.next();
                }
                _ => {}
            },
            '\u{009B}' => {
                skip_csi_sequence_inner(&mut chars, preserve_prefix_chars);
            }
            '\u{009D}' => {
                skip_st_sequence(&mut chars, true);
            }
            '\u{0090}' | '\u{0098}' | '\u{009E}' | '\u{009F}' => {
                skip_st_sequence(&mut chars, false);
            }
            '\n' | '\t' => out.push(c),
            _ if c.is_control() || pn_core::is_unsafe_ui_char(c) => {}
            _ => out.push(c),
        }
    }
    out
}

fn strip_around_redacted_markers(raw: &str, preserve_prefix_chars: bool) -> String {
    let mut out = String::with_capacity(raw.len().min(MAX_STDERR_SANITIZE_BYTES));
    for (idx, part) in raw.split(REDACTED_MARKER).enumerate() {
        if idx > 0 {
            out.push_str(REDACTED_MARKER);
        }
        out.push_str(&strip_terminal_escapes_inner(part, preserve_prefix_chars));
    }
    out
}

fn sanitize_terminal_text(raw: &str) -> String {
    let max_scan = MAX_STDERR_SANITIZE_BYTES.saturating_mul(8);
    let mut scan_end = raw.len().min(max_scan);
    while scan_end > 0 && !raw.is_char_boundary(scan_end) {
        scan_end -= 1;
    }
    let norm = strip_non_escape_invisibles(&raw[..scan_end]);
    let strict = pn_core::scrub_k_inv_12(&strip_terminal_escapes_inner(&norm, false));
    let cleaned = if norm.contains('\x1b') || norm.contains('\u{009B}') {
        let soft = pn_core::scrub_k_inv_12(&strip_terminal_escapes_inner(&norm, true));
        let pre = pn_core::scrub_k_inv_12(&norm);
        let raw_std = pn_core::scrub_k_inv_12(&strip_around_redacted_markers(&pre, false));
        let raw_soft = pn_core::scrub_k_inv_12(&strip_around_redacted_markers(&pre, true));
        let mut best = strict;
        let mut best_count = best.matches(REDACTED_MARKER).count();
        for candidate in [soft, raw_std, raw_soft] {
            let count = candidate.matches(REDACTED_MARKER).count();
            if count > best_count {
                best_count = count;
                best = candidate;
            }
        }
        best
    } else {
        strict
    };
    let mut end = cleaned.len().min(MAX_STDERR_SANITIZE_BYTES);
    while end > 0 && !cleaned.is_char_boundary(end) {
        end -= 1;
    }
    cleaned[..end].to_owned()
}

fn collect_cli_args<I>(raw: I) -> Result<Vec<String>, String>
where
    I: IntoIterator<Item = OsString>,
{
    let mut out = Vec::new();
    for item in raw {
        if out.len() >= MAX_CLI_ARGS {
            return Err(format!("CLI argument count exceeds {MAX_CLI_ARGS} limit."));
        }
        let s = item
            .into_string()
            .map_err(|_| "CLI arguments must be valid UTF-8.".to_owned())?;
        if s.len() > MAX_CLI_ARG_BYTES {
            return Err(format!(
                "CLI argument exceeds {MAX_CLI_ARG_BYTES} byte limit."
            ));
        }
        if s.contains('\0') {
            return Err("CLI arguments must not contain NUL bytes.".to_owned());
        }
        out.push(s);
    }
    Ok(out)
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
    let args = collect_cli_args(env::args_os().skip(1))?;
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
        assert_eq!(sanitize_terminal_text("err \x1b[31\nok"), "err \nok");
        assert_eq!(
            sanitize_terminal_text("err \x1b(B\u{FE0F}\u{E0100}ok"),
            "err ok"
        );
        for sample in [
            "err SRX-PQC-SK1:plain_canary",
            "err \x1bSRX-PQC-\x1b[31mSK1:esc_csi_canary",
            "err \x1b[SRX-PQC-\x1b[31mSK1:csi_split_canary",
            "err \u{009B}SRX-PQC-\x1b[31mSK1:c1_split_canary",
            "err Bea\u{200B}rer tok_inv_canary",
            "err \x1bBearer \x1b[31mtok_esc_csi_canary",
            "err \x1b]0;SRX-SECRET:osc_canary\x07",
            "err ghp_abc\x1b[31;1mdef_semi_canary",
            "err Bearer \x1b[31;1mtok_semi_canary",
            "err \x1b[31;ghp_csi_tail_canary",
        ] {
            let clean = sanitize_terminal_text(sample);
            assert!(
                !clean.contains("canary") && !clean.contains('\x1b'),
                "leaked canary or ESC for {sample:?}: {clean:?}"
            );
            assert!(
                !clean.contains("1m") && !clean.contains("PRIVATE KEY"),
                "leaked CSI tail or PEM header for {sample:?}: {clean:?}"
            );
            assert!(
                clean.contains(REDACTED_MARKER),
                "missing redaction marker for {sample:?}: {clean:?}"
            );
        }
        for (raw, leak) in [
            ("sk\x1b[-ant-secret789", "secret789"),
            ("sk\x1b[-proj-secret789", "secret789"),
            ("SRX\x1b[-SECRET:topsecret", "topsecret"),
            ("SRX-SECRET\x1b[:topsecret", "topsecret"),
            (
                "\x1b[-----BEGIN PRIVATE KEY-----\nMIIE_secret_body\n-----END PRIVATE KEY-----",
                "MIIE_secret_body",
            ),
            ("sk\u{009B}-ant-secret789", "secret789"),
        ] {
            let clean = sanitize_terminal_text(raw);
            assert!(
                !clean.contains(leak)
                    && !clean.contains("PRIVATE KEY")
                    && !clean.contains('\x1b')
                    && clean.contains(REDACTED_MARKER),
                "leaked CSI hyphen/colon/PEM canary for {raw:?}: {clean:?}"
            );
        }
        assert_eq!(
            sanitize_terminal_text("\x1b[H\x1b[2J\x1b[31mhello\x1b[0m"),
            "hello"
        );
        assert_eq!(sanitize_terminal_text("\x1b[?25lready\x1b[?25h"), "ready");
        let oversized = vec![OsString::from("x".repeat(MAX_CLI_ARG_BYTES + 1))];
        assert!(collect_cli_args(oversized).is_err());
        let too_many: Vec<OsString> = (0..=MAX_CLI_ARGS).map(|_| OsString::from("a")).collect();
        assert!(collect_cli_args(too_many).is_err());
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStringExt;
            let bad_utf8 = vec![OsString::from_vec(vec![b'a', 0xFF])];
            assert!(collect_cli_args(bad_utf8).is_err());
        }
    }
}
