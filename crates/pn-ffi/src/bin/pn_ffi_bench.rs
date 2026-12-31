//! Executable 120 Hz flat-slab C11 marshaling latency benchmark (`SN-PREREQ-2`).
//!
//! Runs 12,000 frames (100 s at 120 Hz) with zero heap allocation inside the frame loop
//! and fails closed when p99 frame marshaling latency exceeds the 8,333 us budget.

#![deny(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use std::process::ExitCode;
use std::time::Instant;

use pn_ffi::wave2;

#[path = "cli_guard/mod.rs"]
mod cli_guard;

const MAX_BENCH_ARGS: usize = 16;
const FRAME_COUNT: usize = 12_000;
const OPS_PER_FRAME: u32 = 64;
const SLAB_CAPACITY_BYTES: u32 = 1024 * 1024;
const BUDGET_120HZ_NS: u64 = 8_333_000;

enum ParsedCli {
    Help,
    Run,
}

fn print_help() {
    println!(
        "pn-ffi-bench: 120 Hz flat-slab C11 marshaling latency benchmark\n\
         \n\
         USAGE:\n\
         \tpn-ffi-bench [--help]"
    );
}

fn parse_args_from<I, S>(iter: I) -> Result<ParsedCli, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let raw_args: Vec<String> = iter
        .into_iter()
        .take(MAX_BENCH_ARGS + 1)
        .map(|s| s.as_ref().to_owned())
        .collect();
    if raw_args.len() > MAX_BENCH_ARGS {
        return Err(format!("too many CLI arguments (max {MAX_BENCH_ARGS})"));
    }
    let Some(first) = raw_args.first() else {
        return Ok(ParsedCli::Run);
    };
    if matches!(first.as_str(), "-h" | "--help") {
        if raw_args.len() > 1 {
            return Err("unexpected argument with '--help' (expected only --help)".to_owned());
        }
        return Ok(ParsedCli::Help);
    }
    Err(format!(
        "unknown argument '{}' (expected no arguments or --help)",
        cli_guard::sanitize_cli_token(first, 64)
    ))
}

fn parse_args() -> Result<ParsedCli, String> {
    let args = cli_guard::collect_cli_args_os(
        std::env::args_os().skip(1),
        MAX_BENCH_ARGS,
        cli_guard::MAX_CLI_ARG_BYTES,
    )?;
    parse_args_from(&args)
}

fn main() -> ExitCode {
    match parse_args() {
        Ok(ParsedCli::Help) => {
            print_help();
            return ExitCode::SUCCESS;
        }
        Ok(ParsedCli::Run) => {}
        Err(err) => {
            eprintln!(
                "pn-ffi-bench error: {}",
                cli_guard::sanitize_terminal_text(&err)
            );
            return ExitCode::FAILURE;
        }
    }

    let mut table = wave2::slab_table_init(1024);
    let mut arena = wave2::slab_arena_init(1, SLAB_CAPACITY_BYTES);
    let mut samples_ns = Vec::with_capacity(FRAME_COUNT);
    let mut checksum_sink = 0u64;

    for frame in 0..FRAME_COUNT {
        let start = Instant::now();
        let alloc_res = wave2::slab_table_alloc(table, 1, 0);
        if alloc_res.status != 0 {
            table = wave2::slab_table_reset_epoch(alloc_res.state);
        } else {
            table = alloc_res.state;
            let status = wave2::slab_table_validate_handle(
                table,
                alloc_res.handle,
                alloc_res.handle.generation,
                true,
            );
            if status != 0 {
                eprintln!("pn-ffi-bench error: handle validation failed at frame {frame}");
                return ExitCode::FAILURE;
            }
            let free_res =
                wave2::slab_table_free(table, alloc_res.handle, alloc_res.handle.generation, true);
            table = free_res.state;
        }

        let mut op = 0u32;
        while op < OPS_PER_FRAME {
            let align = match op & 3 {
                0 => 16,
                1 => 8,
                2 => 32,
                _ => 64,
            };
            let res = wave2::slab_arena_alloc_aligned(arena, 48, align);
            if res.status != 0 {
                eprintln!("pn-ffi-bench error: slab alloc failed at frame {frame}, op {op}");
                return ExitCode::FAILURE;
            }
            arena = res.cursor;
            let slice = res.region.to_slice();
            checksum_sink ^= u64::from(slice.offset);
            op += 1;
        }

        let batch = wave2::slab_marshal_frame_batch(
            frame as u64,
            OPS_PER_FRAME,
            1,
            arena.cursor_bytes,
            (table.epoch & 0xFFFF_FFFF) as u32,
        );
        checksum_sink ^= batch.fnv1a64;
        arena = wave2::slab_arena_reset(arena);

        let elapsed = start.elapsed().as_nanos();
        samples_ns.push(elapsed.min(u128::from(u64::MAX)) as u64);
    }

    samples_ns.sort_unstable();
    let total_ns: u128 = samples_ns.iter().map(|&v| u128::from(v)).sum();
    let mean_ns = (total_ns / FRAME_COUNT as u128) as u64;
    let p50_ns = samples_ns.get(FRAME_COUNT / 2).copied().unwrap_or(0);
    let p99_idx = (FRAME_COUNT * 99) / 100;
    let p99_ns = samples_ns.get(p99_idx).copied().unwrap_or(0);
    let max_ns = samples_ns.last().copied().unwrap_or(0);
    let passed = p99_ns < BUDGET_120HZ_NS;

    println!(
        "{{\"frames\":{FRAME_COUNT},\"ops_per_frame\":{OPS_PER_FRAME},\"peak_slab_bytes\":{},\"mean_ns\":{mean_ns},\"p50_ns\":{p50_ns},\"p99_ns\":{p99_ns},\"max_ns\":{max_ns},\"budget_120hz_ns\":{BUDGET_120HZ_NS},\"checksum\":\"0x{checksum_sink:016x}\",\"passed\":{passed}}}",
        arena.peak_bytes
    );

    if !passed {
        eprintln!(
            "pn-ffi-bench error: p99 ({p99_ns} ns) exceeded 120 Hz budget ({BUDGET_120HZ_NS} ns)"
        );
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_args_accepts_default_and_help_and_rejects_extras() {
        assert!(matches!(parse_args_from([""; 0]), Ok(ParsedCli::Run)));
        assert!(matches!(parse_args_from(["--help"]), Ok(ParsedCli::Help)));
        assert!(matches!(parse_args_from(["-h"]), Ok(ParsedCli::Help)));
        assert!(parse_args_from(["--help", "--extra"]).is_err());
        assert!(parse_args_from(["--bogus"]).is_err());
        let too_many: Vec<&str> = std::iter::repeat_n("--bogus", MAX_BENCH_ARGS + 1).collect();
        assert!(parse_args_from(too_many).is_err());
    }

    #[test]
    fn parse_args_strips_ansi_and_redacts_secrets_in_errors() {
        let hostile = "\x1b[31m\u{202E}Bearer secret123 ghp_abc1234567890";
        let Err(msg) = parse_args_from([hostile]) else {
            panic!("expected unknown argument error");
        };
        assert!(!msg.contains('\x1b'));
        assert!(!msg.contains("[31m"));
        assert!(!msg.contains('\u{202E}'));
        assert!(!msg.contains("secret123"));
        assert!(!msg.contains("ghp_abc1234567890"));
        assert!(msg.contains(cli_guard::REDACTED_TAG));
    }

    #[test]
    fn collect_cli_args_os_enforces_byte_cap_and_utf8() {
        let oversized = std::ffi::OsString::from("a".repeat(cli_guard::MAX_CLI_ARG_BYTES + 1));
        assert!(
            cli_guard::collect_cli_args_os(
                [oversized],
                MAX_BENCH_ARGS,
                cli_guard::MAX_CLI_ARG_BYTES
            )
            .is_err()
        );
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStringExt;
            let invalid = std::ffi::OsString::from_vec(vec![0xFF]);
            assert!(
                cli_guard::collect_cli_args_os(
                    [invalid],
                    MAX_BENCH_ARGS,
                    cli_guard::MAX_CLI_ARG_BYTES
                )
                .is_err()
            );
        }
    }
}
