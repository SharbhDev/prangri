pub use crate::core::edge::SiteTarget;
use crate::core::error::SiteError;
pub use crate::core::pages_deploy::DeployOptions;
use std::path::{Path, PathBuf};

pub const DEFAULT_ORIGIN: &str = "https://prangri.dev";
pub const DEFAULT_BASE_PATH: &str = "/";

#[derive(Debug, Clone)]
pub struct BuildOptions {
    pub repo: PathBuf,
    pub out: PathBuf,
    pub origin: String,
    pub base_path: String,
    pub arcade_dir: Option<PathBuf>,
    pub island_dir: Option<PathBuf>,
    pub flagship_dir: Option<PathBuf>,
    pub fonts_dir: Option<PathBuf>,
    pub target: SiteTarget,
}

#[derive(Debug, Clone)]
pub struct CheckOptions {
    pub repo: PathBuf,
    pub out: Option<PathBuf>,
    pub origin: String,
    pub base_path: String,
    pub arcade_dir: Option<PathBuf>,
    pub island_dir: Option<PathBuf>,
    pub flagship_dir: Option<PathBuf>,
    pub fonts_dir: Option<PathBuf>,
    pub target: SiteTarget,
}

#[derive(Debug, Clone)]
pub enum Command {
    Build(BuildOptions),
    Check(CheckOptions),
    Deploy(DeployOptions),
    Help,
    Version,
}

pub fn usage_text() -> &'static str {
    "Usage:
  pn-site build --repo <dir> --out <dir> [--origin <url>] [--base-path <path>] [--arcade-dir <dir>] [--island-dir <dir>] [--flagship-dir <dir>] [--fonts-dir <dir>] [--target <website|gh-pages>]
  pn-site check --repo <dir> [--out <dir>] [--origin <url>] [--base-path <path>] [--arcade-dir <dir>] [--island-dir <dir>] [--flagship-dir <dir>] [--fonts-dir <dir>] [--target <website|gh-pages>]
  pn-site deploy --dir <dir> --project <name> [--branch <name>] [--account-id <id>] [--commit-hash <sha>] [--dry-run]
  pn-site --help | --version"
}

mod terminal;
#[cfg(test)]
mod tests;

pub use terminal::{MAX_STDERR_SANITIZE_BYTES, sanitize_terminal_text};

pub const MAX_CLI_ARGS: usize = 64;
pub const MAX_CLI_ARG_BYTES: usize = 4_096;

pub(super) fn is_invisible_or_bidi(c: char) -> bool {
    matches!(
        c,
        '\u{00AD}'
            | '\u{034F}'
            | '\u{0600}'..='\u{0605}'
            | '\u{061C}'
            | '\u{06DD}'
            | '\u{070F}'
            | '\u{0890}'..='\u{0891}'
            | '\u{08E2}'
            | '\u{115F}'..='\u{1160}'
            | '\u{17B4}'..='\u{17B5}'
            | '\u{180B}'..='\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{3164}'
            | '\u{FE00}'..='\u{FE0F}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{FFF9}'..='\u{FFFB}'
            | '\u{1BCA0}'..='\u{1BCA3}'
            | '\u{1D173}'..='\u{1D17A}'
            | '\u{E0000}'..='\u{E007F}'
            | '\u{E0100}'..='\u{E01EF}'
    )
}

fn is_windows_reserved_component(component: &str) -> bool {
    if component.starts_with(' ')
        || component.ends_with(['.', ' '])
        || component.contains(':')
        || component
            .chars()
            .any(|c| matches!(c, '<' | '>' | '|' | '?' | '*' | '"'))
    {
        return true;
    }
    let stem = component
        .split('.')
        .next()
        .unwrap_or(component)
        .trim_end_matches(' ');
    if stem.eq_ignore_ascii_case("CON")
        || stem.eq_ignore_ascii_case("PRN")
        || stem.eq_ignore_ascii_case("AUX")
        || stem.eq_ignore_ascii_case("NUL")
        || stem.eq_ignore_ascii_case("CONIN$")
        || stem.eq_ignore_ascii_case("CONOUT$")
    {
        return true;
    }
    let bytes = stem.as_bytes();
    bytes.len() == 4
        && (bytes[..3].eq_ignore_ascii_case(b"COM") || bytes[..3].eq_ignore_ascii_case(b"LPT"))
        && bytes[3].is_ascii_digit()
}

pub fn validate_cli_path(label: &str, path: &Path) -> Result<(), SiteError> {
    let Some(text) = path.to_str() else {
        return Err(SiteError::CliUsage(format!(
            "Path for '{label}' must be valid UTF-8."
        )));
    };
    if text.len() > MAX_CLI_ARG_BYTES {
        return Err(SiteError::CliUsage(format!(
            "Path for '{label}' exceeds maximum length of {MAX_CLI_ARG_BYTES} bytes."
        )));
    }
    if text.trim().is_empty()
        || text
            .chars()
            .any(|c| c == '\0' || c.is_control() || is_invisible_or_bidi(c))
    {
        return Err(SiteError::CliUsage(format!(
            "Invalid path for '{label}': must be non-empty without control or invisible/BiDi chars."
        )));
    }
    for comp in path.components() {
        if let std::path::Component::Normal(part) = comp
            && part.to_str().is_some_and(is_windows_reserved_component)
        {
            return Err(SiteError::CliUsage(format!(
                "Invalid path for '{label}': contains reserved Windows device name or trailing dot/space."
            )));
        }
    }
    Ok(())
}

fn validate_cli_token(label: &str, value: &str) -> Result<(), SiteError> {
    if value.len() > MAX_CLI_ARG_BYTES {
        return Err(SiteError::CliUsage(format!(
            "Value for '{label}' exceeds maximum length of {MAX_CLI_ARG_BYTES} bytes."
        )));
    }
    if value.is_empty()
        || value
            .chars()
            .any(|c| c == '\0' || c.is_control() || c.is_whitespace() || is_invisible_or_bidi(c))
    {
        return Err(SiteError::CliUsage(format!(
            "Invalid value for '{label}': must be non-empty without whitespace, control, or invisible/BiDi chars."
        )));
    }
    Ok(())
}

pub fn validate_origin(origin: &str) -> Result<(), SiteError> {
    if origin.is_empty()
        || origin.len() > 256
        || origin.contains('\\')
        || origin
            .chars()
            .any(|c| c == '\0' || c.is_control() || c.is_whitespace() || is_invisible_or_bidi(c))
    {
        return Err(SiteError::CliUsage(
            "Invalid origin URL: empty, oversized, or contains disallowed characters.".to_owned(),
        ));
    }
    let rest = origin
        .strip_prefix("https://")
        .or_else(|| origin.strip_prefix("http://"))
        .ok_or_else(|| {
            SiteError::CliUsage("Origin must use http:// or https:// scheme.".to_owned())
        })?;
    if rest.is_empty() || rest.contains(['/', '?', '#', '@']) {
        return Err(SiteError::CliUsage(
            "Origin must contain only scheme and host authority.".to_owned(),
        ));
    }
    let (host, port_opt) = if let Some(after_open) = rest.strip_prefix('[') {
        let Some((ipv6, tail)) = after_open.split_once(']') else {
            return Err(SiteError::CliUsage(
                "Origin has unclosed IPv6 literal.".to_owned(),
            ));
        };
        if ipv6.is_empty() || ipv6.parse::<std::net::Ipv6Addr>().is_err() {
            return Err(SiteError::CliUsage(
                "Origin has invalid IPv6 host.".to_owned(),
            ));
        }
        let port = if tail.is_empty() {
            None
        } else if let Some(p) = tail.strip_prefix(':') {
            Some(p)
        } else {
            return Err(SiteError::CliUsage(
                "Origin has invalid authority suffix.".to_owned(),
            ));
        };
        (ipv6, port)
    } else if let Some((h, p)) = rest.split_once(':') {
        (h, Some(p))
    } else {
        (rest, None)
    };
    if !rest.starts_with('[')
        && (host.is_empty()
            || !host.split('.').all(|label| {
                !label.is_empty()
                    && label.len() <= 63
                    && !label.starts_with('-')
                    && !label.ends_with('-')
                    && label
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'-')
            }))
    {
        return Err(SiteError::CliUsage(
            "Origin has invalid hostname.".to_owned(),
        ));
    }
    if let Some(port_str) = port_opt {
        if port_str.is_empty()
            || (port_str.len() > 1 && port_str.starts_with('0'))
            || !port_str.bytes().all(|b| b.is_ascii_digit())
        {
            return Err(SiteError::CliUsage("Origin has invalid port.".to_owned()));
        }
        let Ok(port) = port_str.parse::<u16>() else {
            return Err(SiteError::CliUsage("Origin has invalid port.".to_owned()));
        };
        if port == 0 {
            return Err(SiteError::CliUsage(
                "Origin port must be 1..=65535.".to_owned(),
            ));
        }
    }
    Ok(())
}

pub fn validate_base_path(base_path: &str) -> Result<(), SiteError> {
    if base_path.is_empty()
        || base_path.len() > 128
        || !base_path.starts_with('/')
        || base_path.starts_with("//")
        || base_path.contains("..")
        || base_path.contains(['\\', '?', '#'])
        || base_path
            .chars()
            .any(|c| c == '\0' || c.is_control() || c.is_whitespace() || is_invisible_or_bidi(c))
    {
        return Err(SiteError::CliUsage(
            "Invalid base path: must start with '/' without traversal or disallowed characters."
                .to_owned(),
        ));
    }
    Ok(())
}

fn next_value(args: &[String], idx: &mut usize, flag: &str) -> Result<String, SiteError> {
    *idx += 1;
    args.get(*idx)
        .cloned()
        .ok_or_else(|| SiteError::CliUsage(format!("Missing value for flag '{flag}'.")))
}

fn set_flag_once<T>(slot: &mut Option<T>, flag: &str, value: T) -> Result<(), SiteError> {
    if slot.is_some() {
        return Err(SiteError::CliUsage(format!("Duplicate flag '{flag}'.")));
    }
    *slot = Some(value);
    Ok(())
}

fn set_bool_flag_once(slot: &mut bool, flag: &str) -> Result<(), SiteError> {
    if *slot {
        return Err(SiteError::CliUsage(format!("Duplicate flag '{flag}'.")));
    }
    *slot = true;
    Ok(())
}

pub fn parse_args(args: &[String]) -> Result<Command, SiteError> {
    if args.len() > MAX_CLI_ARGS {
        return Err(SiteError::CliUsage(format!(
            "Too many CLI arguments (max {MAX_CLI_ARGS})."
        )));
    }
    if args.iter().any(|arg| arg.len() > MAX_CLI_ARG_BYTES) {
        return Err(SiteError::CliUsage(format!(
            "CLI argument exceeds maximum length of {MAX_CLI_ARG_BYTES} bytes."
        )));
    }
    let Some(first) = args.first().map(String::as_str) else {
        return Err(SiteError::CliUsage(format!(
            "Missing subcommand.\n{}",
            usage_text()
        )));
    };
    match first {
        "-h" | "--help" | "help" => {
            if args.len() > 1 {
                return Err(SiteError::CliUsage(format!(
                    "Unexpected trailing argument '{}' after '{first}'.",
                    args[1]
                )));
            }
            Ok(Command::Help)
        }
        "-V" | "--version" | "version" => {
            if args.len() > 1 {
                return Err(SiteError::CliUsage(format!(
                    "Unexpected trailing argument '{}' after '{first}'.",
                    args[1]
                )));
            }
            Ok(Command::Version)
        }
        "build" => parse_build(&args[1..]),
        "check" => parse_check(&args[1..]),
        "deploy" => parse_deploy(&args[1..]),
        other => Err(SiteError::CliUsage(format!(
            "Unknown subcommand '{other}'.\n{}",
            usage_text()
        ))),
    }
}

fn parse_build(args: &[String]) -> Result<Command, SiteError> {
    let mut repo: Option<PathBuf> = None;
    let mut out: Option<PathBuf> = None;
    let mut origin: Option<String> = None;
    let mut base_path: Option<String> = None;
    let mut arcade_dir: Option<PathBuf> = None;
    let mut island_dir: Option<PathBuf> = None;
    let mut flagship_dir: Option<PathBuf> = None;
    let mut fonts_dir: Option<PathBuf> = None;
    let mut target: Option<SiteTarget> = None;

    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        match flag {
            "-h" | "--help" => {
                if args.len() > 1 {
                    return Err(SiteError::CliUsage(format!(
                        "Unexpected arguments alongside '{flag}' for build."
                    )));
                }
                return Ok(Command::Help);
            }
            "--repo" => set_flag_once(
                &mut repo,
                flag,
                PathBuf::from(next_value(args, &mut i, flag)?),
            )?,
            "--out" => set_flag_once(
                &mut out,
                flag,
                PathBuf::from(next_value(args, &mut i, flag)?),
            )?,
            "--origin" => set_flag_once(&mut origin, flag, next_value(args, &mut i, flag)?)?,
            "--base-path" => set_flag_once(&mut base_path, flag, next_value(args, &mut i, flag)?)?,
            "--arcade-dir" => {
                set_flag_once(
                    &mut arcade_dir,
                    flag,
                    PathBuf::from(next_value(args, &mut i, flag)?),
                )?;
            }
            "--island-dir" => {
                set_flag_once(
                    &mut island_dir,
                    flag,
                    PathBuf::from(next_value(args, &mut i, flag)?),
                )?;
            }
            "--flagship-dir" => {
                set_flag_once(
                    &mut flagship_dir,
                    flag,
                    PathBuf::from(next_value(args, &mut i, flag)?),
                )?;
            }
            "--fonts-dir" => {
                set_flag_once(
                    &mut fonts_dir,
                    flag,
                    PathBuf::from(next_value(args, &mut i, flag)?),
                )?;
            }
            "--target" => {
                let parsed = SiteTarget::parse(&next_value(args, &mut i, flag)?)?;
                set_flag_once(&mut target, flag, parsed)?;
            }
            other => {
                return Err(SiteError::CliUsage(format!(
                    "Unknown flag '{other}' for build."
                )));
            }
        }
        i += 1;
    }

    let repo = repo.unwrap_or_else(|| PathBuf::from("."));
    let origin = origin.unwrap_or_else(|| DEFAULT_ORIGIN.to_owned());
    let base_path = base_path.unwrap_or_else(|| DEFAULT_BASE_PATH.to_owned());
    let target = target.unwrap_or(SiteTarget::Website);
    let resolved_out =
        out.ok_or_else(|| SiteError::CliUsage("build requires '--out <dir>'.".to_owned()))?;
    validate_origin(&origin)?;
    validate_base_path(&base_path)?;
    validate_cli_path("--repo", &repo)?;
    validate_cli_path("--out", &resolved_out)?;
    if let Some(ref p) = arcade_dir {
        validate_cli_path("--arcade-dir", p)?;
    }
    if let Some(ref p) = island_dir {
        validate_cli_path("--island-dir", p)?;
    }
    if let Some(ref p) = flagship_dir {
        validate_cli_path("--flagship-dir", p)?;
    }
    if let Some(ref p) = fonts_dir {
        validate_cli_path("--fonts-dir", p)?;
    }
    Ok(Command::Build(BuildOptions {
        repo,
        out: resolved_out,
        origin,
        base_path,
        arcade_dir,
        island_dir,
        flagship_dir,
        fonts_dir,
        target,
    }))
}

fn parse_check(args: &[String]) -> Result<Command, SiteError> {
    let mut repo: Option<PathBuf> = None;
    let mut out: Option<PathBuf> = None;
    let mut origin: Option<String> = None;
    let mut base_path: Option<String> = None;
    let mut arcade_dir: Option<PathBuf> = None;
    let mut island_dir: Option<PathBuf> = None;
    let mut flagship_dir: Option<PathBuf> = None;
    let mut fonts_dir: Option<PathBuf> = None;
    let mut target: Option<SiteTarget> = None;

    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        match flag {
            "-h" | "--help" => {
                if args.len() > 1 {
                    return Err(SiteError::CliUsage(format!(
                        "Unexpected arguments alongside '{flag}' for check."
                    )));
                }
                return Ok(Command::Help);
            }
            "--repo" => set_flag_once(
                &mut repo,
                flag,
                PathBuf::from(next_value(args, &mut i, flag)?),
            )?,
            "--out" => set_flag_once(
                &mut out,
                flag,
                PathBuf::from(next_value(args, &mut i, flag)?),
            )?,
            "--origin" => set_flag_once(&mut origin, flag, next_value(args, &mut i, flag)?)?,
            "--base-path" => set_flag_once(&mut base_path, flag, next_value(args, &mut i, flag)?)?,
            "--arcade-dir" => {
                set_flag_once(
                    &mut arcade_dir,
                    flag,
                    PathBuf::from(next_value(args, &mut i, flag)?),
                )?;
            }
            "--island-dir" => {
                set_flag_once(
                    &mut island_dir,
                    flag,
                    PathBuf::from(next_value(args, &mut i, flag)?),
                )?;
            }
            "--flagship-dir" => {
                set_flag_once(
                    &mut flagship_dir,
                    flag,
                    PathBuf::from(next_value(args, &mut i, flag)?),
                )?;
            }
            "--fonts-dir" => {
                set_flag_once(
                    &mut fonts_dir,
                    flag,
                    PathBuf::from(next_value(args, &mut i, flag)?),
                )?;
            }
            "--target" => {
                let parsed = SiteTarget::parse(&next_value(args, &mut i, flag)?)?;
                set_flag_once(&mut target, flag, parsed)?;
            }
            other => {
                return Err(SiteError::CliUsage(format!(
                    "Unknown flag '{other}' for check."
                )));
            }
        }
        i += 1;
    }

    let repo = repo.unwrap_or_else(|| PathBuf::from("."));
    let origin = origin.unwrap_or_else(|| DEFAULT_ORIGIN.to_owned());
    let base_path = base_path.unwrap_or_else(|| DEFAULT_BASE_PATH.to_owned());
    let target = target.unwrap_or(SiteTarget::Website);
    validate_origin(&origin)?;
    validate_base_path(&base_path)?;
    validate_cli_path("--repo", &repo)?;
    if let Some(ref p) = out {
        validate_cli_path("--out", p)?;
    }
    if let Some(ref p) = arcade_dir {
        validate_cli_path("--arcade-dir", p)?;
    }
    if let Some(ref p) = island_dir {
        validate_cli_path("--island-dir", p)?;
    }
    if let Some(ref p) = flagship_dir {
        validate_cli_path("--flagship-dir", p)?;
    }
    if let Some(ref p) = fonts_dir {
        validate_cli_path("--fonts-dir", p)?;
    }

    Ok(Command::Check(CheckOptions {
        repo,
        out,
        origin,
        base_path,
        arcade_dir,
        island_dir,
        flagship_dir,
        fonts_dir,
        target,
    }))
}

fn parse_deploy(args: &[String]) -> Result<Command, SiteError> {
    let mut dir: Option<PathBuf> = None;
    let mut project: Option<String> = None;
    let mut branch: Option<String> = None;
    let mut account_id: Option<String> = None;
    let mut commit_hash: Option<String> = None;
    let mut dry_run = false;

    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        match flag {
            "-h" | "--help" => {
                if args.len() > 1 {
                    return Err(SiteError::CliUsage(format!(
                        "Unexpected arguments alongside '{flag}' for deploy."
                    )));
                }
                return Ok(Command::Help);
            }
            "--dir" => set_flag_once(
                &mut dir,
                flag,
                PathBuf::from(next_value(args, &mut i, flag)?),
            )?,
            "--project" => set_flag_once(&mut project, flag, next_value(args, &mut i, flag)?)?,
            "--branch" => set_flag_once(&mut branch, flag, next_value(args, &mut i, flag)?)?,
            "--account-id" => {
                set_flag_once(&mut account_id, flag, next_value(args, &mut i, flag)?)?
            }
            "--commit-hash" => {
                set_flag_once(&mut commit_hash, flag, next_value(args, &mut i, flag)?)?
            }
            "--dry-run" => set_bool_flag_once(&mut dry_run, flag)?,
            other => {
                return Err(SiteError::CliUsage(format!(
                    "Unknown flag '{other}' for deploy."
                )));
            }
        }
        i += 1;
    }

    let branch = branch.unwrap_or_else(|| "main".to_owned());

    let resolved_dir =
        dir.ok_or_else(|| SiteError::CliUsage("deploy requires '--dir <dir>'.".to_owned()))?;
    validate_cli_path("--dir", &resolved_dir)?;
    let resolved_project = project
        .filter(|p| !p.trim().is_empty())
        .ok_or_else(|| SiteError::CliUsage("deploy requires '--project <name>'.".to_owned()))?;
    validate_cli_token("--project", &resolved_project)?;
    validate_cli_token("--branch", &branch)?;
    if let Some(ref acc) = account_id {
        validate_cli_token("--account-id", acc)?;
    }
    if let Some(ref sha) = commit_hash {
        validate_cli_token("--commit-hash", sha)?;
    }

    Ok(Command::Deploy(DeployOptions {
        dir: resolved_dir,
        project: resolved_project,
        branch,
        account_id,
        commit_hash,
        dry_run,
    }))
}
